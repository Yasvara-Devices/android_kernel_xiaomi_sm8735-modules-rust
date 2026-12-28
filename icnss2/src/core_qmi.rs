// ===========================================================================
// LAYER 1: Module Core Logic — qmi
// Source: qcom/opensource/wlan/platform/icnss2/qmi.c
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
    pub static mut ignore_fw_timeout: bool = false;
    pub static mut qmi_dms_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(dms_new_server);
__init.del_server = Some(dms_del_server);
__init } };
    pub static mut wlfw_msg_handlers: [qmi_msg_handler; 15] = unsafe { { let mut __init: [qmi_msg_handler; 15] = core::mem::zeroed();
__init[0].r#type = (((4 as i32)) as u32);
__init[0].msg_id = (((33 as i32)) as u32);
__init[0].ei = (((((&raw mut (wlfw_fw_ready_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (1u64);
__init[0].r#fn = Some(fw_ready_ind_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((43 as i32)) as u32);
__init[1].ei = (((((&raw mut (wlfw_msa_ready_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (12u64);
__init[1].r#fn = Some(msa_ready_ind_cb);
__init[2].r#type = (((4 as i32)) as u32);
__init[2].msg_id = (((44 as i32)) as u32);
__init[2].ei = (((((&raw mut (wlfw_pin_connect_result_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[2].decoded_size = (24u64);
__init[2].r#fn = Some(pin_connect_result_ind_cb);
__init[3].r#type = (((4 as i32)) as u32);
__init[3].msg_id = (((57 as i32)) as u32);
__init[3].ei = (((((&raw mut (wlfw_rejuvenate_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[3].decoded_size = (138u64);
__init[3].r#fn = Some(rejuvenate_ind_cb);
__init[4].r#type = (((4 as i32)) as u32);
__init[4].msg_id = (((62 as i32)) as u32);
__init[4].ei = (((((&raw mut (wlfw_cal_done_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[4].decoded_size = (16u64);
__init[4].r#fn = Some(cal_done_ind_cb);
__init[5].r#type = (((4 as i32)) as u32);
__init[5].msg_id = (((56 as i32)) as u32);
__init[5].ei = (((((&raw mut (wlfw_fw_init_done_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[5].decoded_size = (24u64);
__init[5].r#fn = Some(fw_init_done_ind_cb);
__init[6].r#type = (((4 as i32)) as u32);
__init[6].msg_id = (((63 as i32)) as u32);
__init[6].ei = (((((&raw mut (wlfw_qdss_trace_req_mem_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[6].decoded_size = (2504u64);
__init[6].r#fn = Some(wlfw_qdss_trace_req_mem_ind_cb);
__init[7].r#type = (((4 as i32)) as u32);
__init[7].msg_id = (((65 as i32)) as u32);
__init[7].ei = (((((&raw mut (wlfw_qdss_trace_save_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[7].decoded_size = (1288u64);
__init[7].r#fn = Some(wlfw_qdss_trace_save_ind_cb);
__init[8].r#type = (((4 as i32)) as u32);
__init[8].msg_id = (((70 as i32)) as u32);
__init[8].ei = (((((&raw mut (wlfw_qdss_trace_free_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[8].decoded_size = (1256u64);
__init[8].r#fn = Some(wlfw_qdss_trace_free_ind_cb);
__init[9].r#type = (((4 as i32)) as u32);
__init[9].msg_id = (((75 as i32)) as u32);
__init[9].ei = (((((&raw mut (wlfw_respond_get_info_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[9].decoded_size = (6160u64);
__init[9].r#fn = Some(icnss_wlfw_respond_get_info_ind_cb);
__init[10].r#type = (((4 as i32)) as u32);
__init[10].msg_id = (((84 as i32)) as u32);
__init[10].ei = (((((&raw mut (wlfw_m3_dump_upload_segments_req_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[10].decoded_size = (488u64);
__init[10].r#fn = Some(icnss_wlfw_m3_dump_upload_segs_req_ind_cb);
__init[11].r#type = (((4 as i32)) as u32);
__init[11].msg_id = (((81 as i32)) as u32);
__init[11].ei = (((((&raw mut (wlfw_wfc_call_twt_config_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[11].decoded_size = (40u64);
__init[11].r#fn = Some(icnss_wlfw_process_twt_cfg_ind);
__init[12].r#type = (((4 as i32)) as u32);
__init[12].msg_id = (((97 as i32)) as u32);
__init[12].ei = (((((&raw mut (wlfw_driver_async_data_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[12].decoded_size = (6152u64);
__init[12].r#fn = Some(icnss_wlfw_driver_async_data_ind_cb);
__init[13].r#type = (((4 as i32)) as u32);
__init[13].msg_id = (((100 as i32)) as u32);
__init[13].ei = (((((&raw mut (wlfw_xo_trim_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[13].decoded_size = (1u64);
__init[13].r#fn = Some(icnss_wlfw_xo_trim_ind_cb);
__init } };
    pub static mut wlfw_qmi_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(wlfw_new_server);
__init.del_server = Some(wlfw_del_server);
__init } };
    pub static mut qmi_ims_msg_handlers: [qmi_msg_handler; 3] = unsafe { { let mut __init: [qmi_msg_handler; 3] = core::mem::zeroed();
__init[0].r#type = (((2 as i32)) as u32);
__init[0].msg_id = (((62 as i32)) as u32);
__init[0].ei = (((((&raw mut (ims_private_service_subscribe_ind_rsp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[0].decoded_size = (4u64);
__init[0].r#fn = Some(ims_subscribe_for_indication_resp_cb);
__init[1].r#type = (((4 as i32)) as u32);
__init[1].msg_id = (((64 as i32)) as u32);
__init[1].ei = (((((&raw mut (ims_private_service_wfc_call_status_ind_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info);
__init[1].decoded_size = (32u64);
__init[1].r#fn = Some(icnss_ims_process_wfc_call_ind_cb);
__init } };
    pub static mut ims_qmi_ops: qmi_ops = unsafe { { let mut __init: qmi_ops = core::mem::zeroed();
__init.new_server = Some(ims_new_server);
__init.del_server = Some(ims_del_server);
__init } };
}
pub use __globals::ignore_fw_timeout;
use __globals::qmi_dms_ops;
use __globals::wlfw_msg_handlers;
use __globals::wlfw_qmi_ops;
use __globals::qmi_ims_msg_handlers;
use __globals::ims_qmi_ops;

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_ignore_fw_timeout(mut ignore: bool) {
    ignore_fw_timeout = ignore;
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_msa_mem_info_send_sync_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut req: *mut wlfw_msa_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_msa_info_req_msg_v01);
    let mut resp: *mut wlfw_msa_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_msa_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut max_mapped_addr: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        '__lbl_fail_unwind: {
            if (!(!(r#priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending MSA mem info, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_msa_info_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_msa_info_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            (*(req)).msa_addr = (*(r#priv)).msa_pa;
            (*(req)).size = (*(r#priv)).msa_mem_size;
            { let __lp = ((&raw mut ((*(r#priv)).stats).msa_info_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_msa_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
            if ((ret) < ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for MSA Mem info resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for MSA Mem info resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (129 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (129 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_13();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
            ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (45 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_msa_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
            if ((ret) < ((0 as i32))) {
                qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send MSA Mem info req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send MSA Mem info req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (139 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (139 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_14();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
            ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
            if ((ret) < ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: MSA Mem info resp wait failed ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: MSA Mem info resp wait failed ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (146 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (146 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_15();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            } else {
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI MSA Mem info request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI MSA Mem info request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                        }
                        {
                            if (!(ignore_fw_timeout)) {
                                {
                                    { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (151 as i32)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (151 as i32));
                                }
                                {
                                    __kabi_asm_icnss2_qmi_16();
                                    {
                                        {
                                        }
                                        core::hint::unreachable_unchecked();
                                    }
                                }
                            }
                        }
                    }
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Receive mem_region_info_len: %d\n\0".as_ptr()) as *const u8), (*(resp)).mem_region_info_len);
            }
            if (((*(resp)).mem_region_info_len) > ((((2 as i32)) as u32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Invalid memory region length received: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(resp)).mem_region_info_len) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Invalid memory region length received: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(resp)).mem_region_info_len);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (162 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (162 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_17();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            max_mapped_addr = (((*(r#priv)).msa_pa).wrapping_add((((*(r#priv)).msa_mem_size) as u64)));
            { let __lp = ((&raw mut ((*(r#priv)).stats).msa_info_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(r#priv)).nr_mem_region = (*(resp)).mem_region_info_len;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(resp)).mem_region_info_len))) { break '__kf_loop_1; }
                    if ((((((((((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).size) > ((*(r#priv)).msa_mem_size))) || (((((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).region_addr) >= (max_mapped_addr))))) || (((((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).region_addr) < ((*(r#priv)).msa_pa))))) || (((((((((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).size) as u64)).wrapping_add(((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).region_addr))) > (max_mapped_addr)))) {
                        {
                            (0 as i32);
                            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received out of range Addr: 0x%llx Size: 0x%x\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).region_addr, ((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).size);
                        }
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_fail_unwind;
                    }
                    ((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).reg_addr = ((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).region_addr;
                    ((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).size;
                    ((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).secure_flag = ((*((((&raw mut (*(resp)).mem_region_info)) as *mut wlfw_memory_region_info_s_v01)).wrapping_offset((i) as isize))).secure_flag;
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Memory Region: %d Addr: 0x%llx Size: 0x%x Flag: 0x%08x\n\0".as_ptr()) as *const u8), i, ((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).reg_addr, ((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).size, ((((*((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset((i) as isize))).secure_flag) as i32));
                    }
                }
            }
            kfree(((resp) as *const core::ffi::c_void));
            kfree(((req) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: fail_unwind
        memset((((((((((&raw mut (*(r#priv)).mem_region)) as *mut icnss_mem_region_info)).wrapping_offset(((0 as i32)) as isize))) as *mut icnss_mem_region_info)) as *mut core::ffi::c_void), (0 as i32), (((16u64)).wrapping_mul(((i) as u64))));
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).msa_info_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_msa_ready_send_sync_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_msa_ready_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_msa_ready_req_msg_v01);
    let mut resp: *mut wlfw_msa_ready_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_msa_ready_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending MSA ready request message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_msa_ready_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_msa_ready_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).msa_ready_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_msa_ready_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for MSA Mem Ready resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for MSA Mem Ready resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (239 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (239 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_18();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (46 as i32), (0 as u64), (((((&raw mut (wlfw_msa_ready_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send MSA Mem Ready req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send MSA Mem Ready req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (249 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (249 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_19();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: MSA Mem Ready resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: MSA Mem Ready resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (257 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (257 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_20();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI MSA Mem Ready request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI MSA Mem Ready request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (262 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (262 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_21();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).msa_ready_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).msa_ready_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_device_info_send_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_device_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_device_info_req_msg_v01);
    let mut resp: *mut wlfw_device_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_device_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        i = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending Device Info request message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_device_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((136u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_device_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).device_info_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_device_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Device Info resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Device Info resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (311 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (311 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_22();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (76 as i32), (0 as u64), (((((&raw mut (wlfw_device_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send device info req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send device info req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (321 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (321 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_23();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Device Info resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Device Info resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (329 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (329 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_24();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Device info request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Device info request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (334 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (334 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_25();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).device_info_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((*(resp)).bar_addr_valid) != 0 {
            (*(r#priv)).mem_base_pa = (*(resp)).bar_addr;
        }
        if ((*(resp)).bar_size_valid) != 0 {
            (*(r#priv)).mem_base_size = (*(resp)).bar_size;
        }
        if (!(((*(r#priv)).mem_base_pa) != 0)) {
            ret = ((22 as i32)).wrapping_neg();
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to get bar address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to get bar address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (349 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (349 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_26();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        if (((*(r#priv)).mem_base_size) < ((((2097152 as i32)) as u32))) {
            ret = ((22 as i32)).wrapping_neg();
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Bar size is not proper 0x%x\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).mem_base_size) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Bar size is not proper 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).mem_base_size);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (356 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (356 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_27();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        if ((*(resp)).mhi_state_info_addr_valid) != 0 {
            (*(r#priv)).mhi_state_info_pa = (*(resp)).mhi_state_info_addr;
        }
        if ((*(resp)).mhi_state_info_size_valid) != 0 {
            (*(r#priv)).mhi_state_info_size = (*(resp)).mhi_state_info_size;
        }
        if (!(((*(r#priv)).mhi_state_info_pa) != 0)) {
            { {
}
_printk(((b"%sicnss2_qmi: Fail to get MHI info address\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to get MHI info address\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        if ((*(resp)).shared_mem_valid) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(resp)).shared_mem_len))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).pa_addr = ((*((((&raw mut (*(resp)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).pa_addr;
                    ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).mem_client_id = ((*((((&raw mut (*(resp)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).mem_client_id;
                    ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(resp)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).size;
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: wlan fw shared mem info: pa_addr:0x%llx, mem_client_id:%d, size:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).pa_addr, ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).mem_client_id, ((*((((&raw mut (*(r#priv)).shared_mem)) as *mut wlfw_shared_mem_client_info_v01)).wrapping_offset((i) as isize))).size);
                    }
                }
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).device_info_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_power_save_send_msg(mut r#priv: *mut icnss_priv, mut mode: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_power_save_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_power_save_req_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return (0 as i32);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending power save mode: %d, state: 0x%lx\n\0".as_ptr()) as *const u8), mode, (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_power_save_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).power_save_mode_valid = (((1 as i32)) as u8);
        (*(req)).power_save_mode = mode;
        if ((mode) == ((1 as i32))) {
            { let __lp = ((&raw mut ((*(r#priv)).stats).exit_power_save_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut ((*(r#priv)).stats).enter_power_save_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for exit power save%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for exit power save%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (429 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (429 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_28();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (80 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_power_save_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send exit power save req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send exit power save req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (440 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (440 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_29();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
        if ((mode) == ((1 as i32))) {
            { let __lp = ((&raw mut ((*(r#priv)).stats).exit_power_save_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut ((*(r#priv)).stats).enter_power_save_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    if ((mode) == ((1 as i32))) {
        { let __lp = ((&raw mut ((*(r#priv)).stats).exit_power_save_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut ((*(r#priv)).stats).enter_power_save_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return ret;
    0 as i32
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_send_soc_wake_msg(mut r#priv: *mut icnss_priv, mut r#type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_soc_wake_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_soc_wake_req_msg_v01);
    let mut resp: *mut wlfw_soc_wake_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_soc_wake_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_soc_wake_context, ((b"icnss2_qmi: Sending soc wake msg, type: 0x%x\n\0".as_ptr()) as *const u8), r#type);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_soc_wake_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_soc_wake_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wake_valid = (((1 as i32)) as u8);
        (*(req)).wake = r#type;
        { let __lp = ((&raw mut ((*(r#priv)).stats).soc_wake_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_soc_wake_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for wake msg resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for wake msg resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (79 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_soc_wake_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send soc wake msg %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send soc wake msg %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: SOC wake timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: SOC wake timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (517 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (517 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_30();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: SOC wake request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: SOC wake request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (522 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (522 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_31();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).soc_wake_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).soc_wake_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 540
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_ind_register_send_sync_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_ind_register_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ind_register_req_msg_v01);
    let mut resp: *mut wlfw_ind_register_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ind_register_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_qmi_registered: {
        '__lbl_out: {
            if (!(!(r#priv).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending indication register message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((60u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((60u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_ind_register_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_ind_register_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            (*(req)).client_id_valid = (((1 as i32)) as u8);
            (*(req)).client_id = (((1263420748 as i32)) as u32);
            (*(req)).fw_ready_enable_valid = (((1 as i32)) as u8);
            (*(req)).fw_ready_enable = (((1 as i32)) as u8);
            (*(req)).pin_connect_result_enable_valid = (((1 as i32)) as u8);
            (*(req)).pin_connect_result_enable = (((1 as i32)) as u8);
            if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                (*(req)).msa_ready_enable_valid = (((1 as i32)) as u8);
                (*(req)).msa_ready_enable = (((1 as i32)) as u8);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    (*(req)).rejuvenate_enable_valid = (((1 as i32)) as u8);
                    (*(req)).rejuvenate_enable = (((1 as i32)) as u32);
                }
            } else {
                if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                    (*(req)).fw_init_done_enable_valid = (((1 as i32)) as u8);
                    (*(req)).fw_init_done_enable = (((1 as i32)) as u8);
                    (*(req)).cal_done_enable_valid = (((1 as i32)) as u8);
                    (*(req)).cal_done_enable = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_req_mem_enable_valid = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_req_mem_enable = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_save_enable_valid = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_save_enable = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_free_enable_valid = (((1 as i32)) as u8);
                    (*(req)).qdss_trace_free_enable = (((1 as i32)) as u8);
                    (*(req)).respond_get_info_enable_valid = (((1 as i32)) as u8);
                    (*(req)).respond_get_info_enable = (((1 as i32)) as u8);
                    (*(req)).m3_dump_upload_segments_req_enable_valid = (((1 as i32)) as u8);
                    (*(req)).m3_dump_upload_segments_req_enable = (((1 as i32)) as u8);
                    (*(req)).wfc_call_twt_config_enable_valid = (((1 as i32)) as u8);
                    (*(req)).wfc_call_twt_config_enable = (((1 as i32)) as u8);
                }
            }
            (*(req)).async_data_enable_valid = (((1 as i32)) as u8);
            (*(req)).async_data_enable = (((1 as i32)) as u8);
            { let __lp = ((&raw mut ((*(r#priv)).stats).ind_register_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((!(IS_ERR_OR_NULL(((((*(r#priv)).xo_trim_conf).xo_calib_reg) as *const core::ffi::c_void))))) && ((!(IS_ERR_OR_NULL(((((*(r#priv)).xo_trim_conf).wcal_pbs) as *const core::ffi::c_void)))))) {
                (*(req)).xo_trim_enable_valid = (((1 as i32)) as u8);
                (*(req)).xo_trim_enable = (((1 as i32)) as u8);
            }
            ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_ind_register_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
            if ((ret) < ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Ind Register resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Ind Register resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (617 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (617 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_32();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
            ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (32 as i32), (((106 as i32)) as u64), (((((&raw mut (wlfw_ind_register_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
            if ((ret) < ((0 as i32))) {
                qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send Ind Register req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send Ind Register req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (627 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (627 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_33();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
            ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
            if ((ret) < ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: Ind Register resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Ind Register resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (635 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (635 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_34();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            } else {
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Ind Register request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Ind Register request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                        }
                        {
                            if (!(ignore_fw_timeout)) {
                                {
                                    { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (640 as i32)) };
                                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (640 as i32));
                                }
                                {
                                    __kabi_asm_icnss2_qmi_35();
                                    {
                                        {
                                        }
                                        core::hint::unreachable_unchecked();
                                    }
                                }
                            }
                        }
                    }
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
            { let __lp = ((&raw mut ((*(r#priv)).stats).ind_register_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((((*(resp)).fw_status_valid) as i32)) != 0) && (((((*(resp)).fw_status) & ((1 as u64)))) != 0)) {
                ret = ((114 as i32)).wrapping_neg();
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: WLFW already registered\n\0".as_ptr()) as *const u8));
                }
                break '__lbl_qmi_registered;
            }
            kfree(((resp) as *const core::ffi::c_void));
            kfree(((req) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: out
        { let __lp = ((&raw mut ((*(r#priv)).stats).ind_register_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: qmi_registered
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_cal_report_req(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_cal_report_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cal_report_req_msg_v01);
    let mut resp: *mut wlfw_cal_report_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cal_report_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            { {
}
_printk(((b"%sicnss2_qmi: Sending cal report request, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Sending cal report request, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_cal_report_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_cal_report_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).meta_data_len = (0 as u32);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_cal_report_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for cal report req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for cal report req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (698 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (698 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_36();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (38 as i32), (((43 as i32)) as u64), (((((&raw mut (wlfw_cal_report_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send cal report req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send cal report req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (708 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (708 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_37();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Cal report wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Cal report wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (717 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (717 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_38();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI cal report request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI cal report request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (721 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (721 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_39();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_cap_send_sync_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut req: *mut wlfw_cap_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cap_req_msg_v01);
    let mut resp: *mut wlfw_cap_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_cap_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        i = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending target capability message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_cap_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((2352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((2352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_cap_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).cap_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_cap_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Capability resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Capability resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (763 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (763 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_40();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (36 as i32), (0 as u64), (((((&raw mut (wlfw_cap_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send Capability req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send Capability req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (773 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (773 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_41();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((((*(r#priv)).ctrl_params).qmi_timeout) as u64)).wrapping_add(msecs_to_jiffies((*(r#priv)).wlan_en_delay_ms))));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Capability resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Capability resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (782 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (782 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_42();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                if ((((((*(resp)).resp).error) as i32)) == ((119 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: RF card not present\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: RF card not present\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    break '__lbl_out;
                }
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Capability request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Capability request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (792 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (792 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_43();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).cap_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((*(resp)).chip_info_valid) != 0 {
            ((*(r#priv)).chip_info).chip_id = ((*(resp)).chip_info).chip_id;
            ((*(r#priv)).chip_info).chip_family = ((*(resp)).chip_info).chip_family;
        }
        if ((*(resp)).board_info_valid) != 0 {
            (*(r#priv)).board_id = ((*(resp)).board_info).board_id;
        } else {
            (*(r#priv)).board_id = (((255 as i32)) as u32);
        }
        if ((*(resp)).soc_info_valid) != 0 {
            (*(r#priv)).soc_id = ((*(resp)).soc_info).soc_id;
        }
        if ((*(resp)).fw_version_info_valid) != 0 {
            ((*(r#priv)).fw_version_info).fw_version = ((*(resp)).fw_version_info).fw_version;
            sized_strscpy((((&raw mut ((*(r#priv)).fw_version_info).fw_build_timestamp)) as *mut u8), (((((&raw mut ((*(resp)).fw_version_info).fw_build_timestamp)) as *mut u8)) as *const u8), (((33 as i32)) as u64));
        }
        if ((*(resp)).dev_mem_info_valid) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).start = ((*((((&raw mut (*(resp)).dev_mem_info)) as *mut wlfw_dev_mem_info_s_v01)).wrapping_offset((i) as isize))).start;
                    ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).size = ((*((((&raw mut (*(resp)).dev_mem_info)) as *mut wlfw_dev_mem_info_s_v01)).wrapping_offset((i) as isize))).size;
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Device memory info[%d]: start = 0x%llx, size = 0x%llx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), i, ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).start, ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).size) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Device memory info[%d]: start = 0x%llx, size = 0x%llx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i, ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).start, ((*((((&raw mut (*(r#priv)).dev_mem_info)) as *mut icnss_dev_mem_info)).wrapping_offset((i) as isize))).size);
                    }
                }
            }
        }
        if ((*(resp)).voltage_mv_valid) != 0 {
            ((*(r#priv)).cpr_info).voltage = (*(resp)).voltage_mv;
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Voltage for CPR: %dmV\n\0".as_ptr()) as *const u8), ((*(r#priv)).cpr_info).voltage);
            }
            icnss_update_cpr_info(r#priv);
        }
        if ((*(resp)).fw_build_id_valid) != 0 {
            sized_strscpy((((&raw mut (*(r#priv)).fw_build_id)) as *mut u8), (((((&raw mut (*(resp)).fw_build_id)) as *mut u8)) as *const u8), (((129 as i32)) as u64));
        }
        if ((*(resp)).rd_card_chain_cap_valid) != 0 {
            (*(r#priv)).rd_card_chain_cap = (((*(resp)).rd_card_chain_cap) as u32);
            if (((*(resp)).rd_card_chain_cap) == ((1 as i32))) {
                (*(r#priv)).is_chain1_supported = ((0 as i32)) != 0;
            }
        }
        if ((*(resp)).foundry_name_valid) != 0 {
            (*(r#priv)).foundry_name = (*((((&raw mut (*(resp)).foundry_name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        } else {
            if ((((((*(resp)).chip_info_valid) as i32)) != 0) && (((((*(r#priv)).chip_info).chip_id) == ((((17184 as i32)) as u32))))) {
                (*(r#priv)).foundry_name = (((117 as i32)) as u8);
            }
        }
        if ((*(resp)).he_channel_width_cap_valid) != 0 {
            (*(r#priv)).phy_he_channel_width_cap = (((*(resp)).he_channel_width_cap) as u32);
        }
        if ((*(resp)).phy_qam_cap_valid) != 0 {
            (*(r#priv)).phy_qam_cap = (((*(resp)).phy_qam_cap) as u32);
        }
        if ((*(resp)).fw_caps_valid) != 0 {
            (*(r#priv)).fw_aux_uc_support = (!((!(((((*(resp)).fw_caps) & ((4 as u64)))) != 0))));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: FW supports aux uc support capability\0".as_ptr()) as *const u8));
            }
            (*(r#priv)).fw_direct_link_support = (!((!(((((*(resp)).fw_caps) & ((2 as u64)))) != 0))));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: FW %s direct link\0".as_ptr()) as *const u8), (if ((((*(r#priv)).fw_direct_link_support) as i32)) != 0 { ((b"supports\0".as_ptr()) as *mut u8) } else { ((b"does not support\0".as_ptr()) as *mut u8) }));
            }
        }
        if ((*(resp)).serial_id_valid) != 0 {
            (*(r#priv)).serial_id = (*(resp)).serial_id;
            {
                { {
}
_printk(((b"%sicnss2_qmi: serial id  0x%x 0x%x\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), ((*(resp)).serial_id).serial_id_msb, ((*(resp)).serial_id).serial_id_lsb) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: serial id  0x%x 0x%x\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(resp)).serial_id).serial_id_msb, ((*(resp)).serial_id).serial_id_lsb);
            }
        }
        if ((*(resp)).fw_caps_valid) != 0 {
            (*(r#priv)).fw_caps = (*(resp)).fw_caps;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Capability, chip_id: 0x%x, chip_family: 0x%x, board_id: 0x%x, soc_id: 0x%x\0".as_ptr()) as *const u8), ((*(r#priv)).chip_info).chip_id, ((*(r#priv)).chip_info).chip_family, (*(r#priv)).board_id, (*(r#priv)).soc_id);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: fw_version: 0x%x, fw_build_timestamp: %s,\t\t     fw_build_id: %s, fw_caps: 0x%llx\0".as_ptr()) as *const u8), ((*(r#priv)).fw_version_info).fw_version, (((&raw mut ((*(r#priv)).fw_version_info).fw_build_timestamp)) as *mut u8), (((&raw mut (*(r#priv)).fw_build_id)) as *mut u8), (*(r#priv)).fw_caps);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: RD card chain cap: %d, PHY HE channel width cap: %d, PHY QAM cap: %d\0".as_ptr()) as *const u8), (*(r#priv)).rd_card_chain_cap, (*(r#priv)).phy_he_channel_width_cap, (*(r#priv)).phy_qam_cap);
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).cap_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_qmi_get_dms_mac(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: dms_get_mac_address_req_msg_v01 = core::mem::zeroed::<dms_get_mac_address_req_msg_v01>();
    let mut resp: dms_get_mac_address_resp_msg_v01 = core::mem::zeroed::<dms_get_mac_address_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: DMS QMI connection not established\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: DMS QMI connection not established\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((11 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Requesting DMS MAC address\0".as_ptr()) as *const u8));
        }
        memset((((((&raw mut (resp))) as *mut dms_get_mac_address_resp_msg_v01)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (dms_get_mac_address_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut dms_get_mac_address_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for dms, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for dms, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        (req).device = (0 as i32);
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (92 as i32), (((7 as i32)) as u64), (((((&raw mut (dms_get_mac_address_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut dms_get_mac_address_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send QMI_DMS_GET_MAC_ADDRESS_REQ_V01, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send QMI_DMS_GET_MAC_ADDRESS_REQ_V01, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for QMI_DMS_GET_MAC_ADDRESS_RESP_V01, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for QMI_DMS_GET_MAC_ADDRESS_RESP_V01, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            if ((((((resp).resp).error) as i32)) == ((16 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: NV MAC address is not provisioned\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: NV MAC address is not provisioned\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ((*(r#priv)).dms).nv_mac_not_prov = (((1 as i32)) as u8);
            } else {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI_DMS_GET_MAC_ADDRESS_REQ_V01 failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI_DMS_GET_MAC_ADDRESS_REQ_V01 failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32), ((((resp).resp).error) as i32));
                }
            }
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (((!(((resp).mac_address_valid) != 0))) || ((((resp).mac_address_len) != ((((6 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid MAC address received from DMS\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid MAC address received from DMS\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ((*(r#priv)).dms).mac_valid = (0 as u8);
            break '__lbl_out;
        }
        ((*(r#priv)).dms).mac_valid = (((1 as i32)) as u8);
        memcpy((((((&raw mut ((*(r#priv)).dms).mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (resp).mac_address)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
        {
            { {
}
_printk(((b"%sicnss2_qmi: Received DMS MAC: [%pM]\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (((&raw mut ((*(r#priv)).dms).mac)) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Received DMS MAC: [%pM]\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut ((*(r#priv)).dms).mac)) as *mut u8));
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_wlan_mac_req_send_sync(mut r#priv: *mut icnss_priv, mut mac: *mut u8, mut mac_len: u32) -> i32 {
    let mut req: wlfw_mac_addr_req_msg_v01 = core::mem::zeroed::<wlfw_mac_addr_req_msg_v01>();
    let mut resp: wlfw_mac_addr_resp_msg_v01 = core::mem::zeroed::<wlfw_mac_addr_resp_msg_v01>();
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        resp = { let mut __init: wlfw_mac_addr_resp_msg_v01 = core::mem::zeroed();
__init };
        if (((((!(!(r#priv).is_null()))) || ((!(!(mac).is_null()))))) || (((mac_len) != ((((6 as i32)) as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_mac_addr_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (resp))) as *mut wlfw_mac_addr_resp_msg_v01)) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending WLAN mac req [%pM], state: 0x%lx\n\0".as_ptr()) as *const u8), mac, (*(r#priv)).state);
        }
        memcpy((((((&raw mut (req).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), ((mac_len) as u64));
        (req).mac_addr_valid = (((1 as i32)) as u8);
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (51 as i32), (((9 as i32)) as u64), (((((&raw mut (wlfw_mac_addr_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), (((((&raw mut (req))) as *mut wlfw_mac_addr_req_msg_v01)) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for resp of mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for resp of mac req, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            ret = ((5 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((((resp).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: WLAN mac req failed, result: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: WLAN mac req failed, result: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((resp).resp).result) as i32));
            }
            ret = (((((resp).resp).result) as i32)).wrapping_neg();
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 1020
unsafe extern "C" fn cnss_kernel_connect(mut sock: *mut socket, mut sq: *mut sockaddr_qrtr, mut addrlen: i32, mut flags: i32) -> i32 {
    return kernel_connect(sock, ((sq) as *mut sockaddr_unsized), addrlen, flags);
}

// source line 1037
unsafe extern "C" fn icnss_dms_connect_to_server(mut r#priv: *mut icnss_priv, mut node: u32, mut port: u32) -> i32 {
    let mut qmi_dms: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    let mut sq: sockaddr_qrtr = core::mem::zeroed::<sockaddr_qrtr>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        qmi_dms = (((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle);
        sq = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
        ret = (0 as i32);
        (sq).sq_family = (((42 as i32)) as u16);
        (sq).sq_node = node;
        (sq).sq_port = port;
        ret = cnss_kernel_connect((*(qmi_dms)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to connect to QMI DMS remote service Node: %d Port: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), node, port) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to connect to QMI DMS remote service Node: %d Port: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), node, port);
            }
            break '__lbl_out;
        }
        set_bit((((22 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        {
            { {
}
_printk(((b"%sicnss2_qmi: QMI DMS service connected, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI DMS service connected, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 1062
unsafe extern "C" fn dms_new_server(mut qmi_dms: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi_dms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((896 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    if (!(!(service).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return icnss_dms_connect_to_server(r#priv, (*(service)).node, (*(service)).port);
}

// source line 1075
unsafe extern "C" fn dms_del_server(mut qmi_dms: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi_dms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((896 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    clear_bit((((22 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    {
        { {
}
_printk(((b"%sicnss2_qmi: QMI DMS service disconnected, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI DMS service disconnected, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_dms_init(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        ret = (0 as i32);
        ret = qmi_handle_init((((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle), (((256 as i32)) as u64), (((((&raw mut (qmi_dms_ops))) as *mut qmi_ops)) as *const qmi_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_msg_handler));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize DMS handle, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize DMS handle, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_add_lookup((((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle), (((2 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"%sicnss2_qmi: Failed to add DMS lookup, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to add DMS lookup, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 1110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_dms_deinit(mut r#priv: *mut icnss_priv) {
    qmi_handle_release((((&raw mut (*(r#priv)).qmi_dms)) as *mut qmi_handle));
}

// source line 1115
unsafe extern "C" fn icnss_get_bdf_file_name(mut r#priv: *mut icnss_priv, mut bdf_type: u32, mut filename: *mut u8, mut filename_len: u32) -> i32 {
    let mut filename_tmp: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut foundry_specific_filename: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut ret: i32 = (0 as i32);
    match ((bdf_type) as i128) {
        1 => '__kf_sw_1: {
            if (((*(r#priv)).board_id) == ((((255 as i32)) as u32))) {
                snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.elf\0".as_ptr()) as *const u8));
            } else {
                if (((*(r#priv)).board_id) < ((((255 as i32)) as u32))) {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.e%02x\0".as_ptr()) as *const u8), (*(r#priv)).board_id);
                } else {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan%02x.e%02x\0".as_ptr()) as *const u8), (((((*(r#priv)).board_id) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32))), (((*(r#priv)).board_id) & ((((255 as i32)) as u32))));
                }
            }
            if ((*(r#priv)).foundry_name) != 0 {
                sized_strscpy((((&raw mut (foundry_specific_filename))) as *mut u8), (((((&raw mut (filename_tmp))) as *mut u8)) as *const u8), (((45 as i32)) as u64));
                memmove((((((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), ((((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) as *const core::ffi::c_void), (((5 as i32)) as u64));
                (*((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (*(r#priv)).foundry_name;
                (*((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((44 as i32)) as isize)) = (0 as u8);
                sized_strscpy((((&raw mut (filename_tmp))) as *mut u8), (((((&raw mut (foundry_specific_filename))) as *mut u8)) as *const u8), (((45 as i32)) as u64));
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if (((*(r#priv)).board_id) == ((((255 as i32)) as u32))) {
                snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.bin\0".as_ptr()) as *const u8));
            } else {
                if (((*(r#priv)).board_id) >= ((((256 as i32)) as u32))) {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.%03x\0".as_ptr()) as *const u8), (*(r#priv)).board_id);
                } else {
                    snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"bdwlan.b%02x\0".as_ptr()) as *const u8), (*(r#priv)).board_id);
                }
            }
            if ((*(r#priv)).foundry_name) != 0 {
                sized_strscpy((((&raw mut (foundry_specific_filename))) as *mut u8), (((((&raw mut (filename_tmp))) as *mut u8)) as *const u8), (((45 as i32)) as u64));
                memmove((((((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), ((((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) as *const core::ffi::c_void), (((5 as i32)) as u64));
                (*((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (*(r#priv)).foundry_name;
                (*((((&raw mut (foundry_specific_filename))) as *mut u8)).wrapping_offset(((44 as i32)) as isize)) = (0 as u8);
                sized_strscpy((((&raw mut (filename_tmp))) as *mut u8), (((((&raw mut (foundry_specific_filename))) as *mut u8)) as *const u8), (((45 as i32)) as u64));
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"regdb.bin\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid BDF type: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((*(r#priv)).ctrl_params).bdf_type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid BDF type: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((*(r#priv)).ctrl_params).bdf_type);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (!((ret) != 0)) {
        icnss_add_fw_prefix_name(r#priv, filename, (((&raw mut (filename_tmp))) as *mut u8));
    }
    return ret;
}

// source line 1183
unsafe extern "C" fn icnss_bdf_type_to_str(mut bdf_type: u32) -> *mut u8 {
    match ((bdf_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"BDF\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"BDF\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"REGDB\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 1197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_bdf_dnld_send_sync(mut r#priv: *mut icnss_priv, mut bdf_type: u32) -> i32 {
    let mut req: *mut wlfw_bdf_download_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bdf_download_req_msg_v01);
    let mut resp: *mut wlfw_bdf_download_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_bdf_download_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut filename: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut temp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut remaining: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_req_fw: {
        '__lbl_err_send: {
            fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            ret = (0 as i32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending %s download message, state: 0x%lx, type: %d\n\0".as_ptr()) as *const u8), icnss_bdf_type_to_str(bdf_type), (*(r#priv)).state, bdf_type);
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((6180u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((6180u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_bdf_download_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_bdf_download_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            ret = icnss_get_bdf_file_name(r#priv, bdf_type, (((&raw mut (filename))) as *mut u8), (((45u64)) as u32));
            if (ret) != 0 {
                break '__lbl_err_req_fw;
            }
            ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8), (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: Failed to load %s: %s ret:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), (((&raw mut (filename))) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to load %s: %s ret:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), (((&raw mut (filename))) as *mut u8), ret);
                }
                break '__lbl_err_req_fw;
            }
            temp = (*(fw_entry)).data;
            remaining = (((*(fw_entry)).size) as u32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Downloading %s: %s, size: %u\n\0".as_ptr()) as *const u8), icnss_bdf_type_to_str(bdf_type), (((&raw mut (filename))) as *mut u8), remaining);
            }
            '__kf_loop_1: while (remaining) != 0 {
                (*(req)).valid = (((1 as i32)) as u8);
                (*(req)).file_id_valid = (((1 as i32)) as u8);
                (*(req)).file_id = (((*(r#priv)).board_id) as i32);
                (*(req)).total_size_valid = (((1 as i32)) as u8);
                (*(req)).total_size = (((*(fw_entry)).size) as u32);
                (*(req)).seg_id_valid = (((1 as i32)) as u8);
                (*(req)).data_valid = (((1 as i32)) as u8);
                (*(req)).end_valid = (((1 as i32)) as u8);
                (*(req)).bdf_type_valid = (((1 as i32)) as u8);
                (*(req)).bdf_type = ((bdf_type) as u8);
                if ((remaining) > ((((6144 as i32)) as u32))) {
                    (*(req)).data_len = (((6144 as i32)) as u32);
                } else {
                    (*(req)).data_len = remaining;
                    (*(req)).end = (((1 as i32)) as u8);
                }
                memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((temp) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
                ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_bdf_download_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret);
                    }
                    break '__lbl_err_send;
                }
                ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (37 as i32), (((6182 as i32)) as u64), (((((&raw mut (wlfw_bdf_download_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to send respond %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send respond %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret);
                    }
                    break '__lbl_err_send;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for response of %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for response of %s download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ret);
                    }
                    break '__lbl_err_send;
                }
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: %s download request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: %s download request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), icnss_bdf_type_to_str(bdf_type), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    break '__lbl_err_send;
                }
                { let __old = remaining; let __nv = __old.wrapping_sub((*(req)).data_len); remaining = __nv; __nv };
                { let __old = temp; let __nv = __old.wrapping_offset(((*(req)).data_len) as isize); temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            release_firmware(fw_entry);
            kfree(((req) as *const core::ffi::c_void));
            kfree(((resp) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: err_send
        release_firmware(fw_entry);
    } // label: err_req_fw
    if ((bdf_type) != ((((4 as i32)) as u32))) {
        if (!(ignore_fw_timeout)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1310 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1310 as i32));
            }
            {
                __kabi_asm_icnss2_qmi_44();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_qdss_data_send_sync(mut r#priv: *mut icnss_priv, mut file_name: *mut u8, mut total_size: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_qdss_trace_data_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_data_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_data_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_data_resp_msg_v01);
    let mut p_qdss_trace_data_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p_qdss_trace_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remaining: u32 = 0 as u32;
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_fail: {
            ret = (0 as i32);
            p_qdss_trace_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: %s\0".as_ptr()) as *const u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8));
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_data_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((6176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((6176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_data_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            p_qdss_trace_data = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof(((total_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof(((total_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
            if (!(!(p_qdss_trace_data).is_null())) {
                ret = (12 as i32);
                break '__lbl_end;
            }
            remaining = total_size;
            p_qdss_trace_data_temp = p_qdss_trace_data;
            '__kf_loop_1: while (((remaining) != 0) && ((((((*(resp)).end) as i32)) == ((0 as i32))))) {
                ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_data_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for QDSS trace resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for QDSS trace resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_fail;
                }
                ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (66 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_data_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Fail to send QDSS trace data req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send QDSS trace data req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_fail;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: QDSS trace resp wait failed with rc %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QDSS trace resp wait failed with rc %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_fail;
                } else {
                    if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: QMI QDSS trace request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI QDSS trace request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                        }
                        ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                        break '__lbl_fail;
                    } else {
                        ret = (0 as i32);
                    }
                }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: %s: response total size  %d data len %d\0".as_ptr()) as *const u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), (*(resp)).total_size, (*(resp)).data_len);
                }
                if (((((((((((((*(resp)).total_size_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).total_size) == (total_size))))) && ((((((((*(resp)).seg_id_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).seg_id) == ((*(req)).seg_id))))))) && ((((((((*(resp)).data_valid) as i32)) == ((1 as i32)))) && ((((*(resp)).data_len) <= ((((6144 as i32)) as u32)))))))) && ((((*(resp)).data_len) <= (remaining)))) {
                    memcpy(((p_qdss_trace_data_temp) as *mut core::ffi::c_void), (((((&raw mut (*(resp)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(resp)).data_len) as u64));
                } else {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: %s: Unmatched qdss trace data, Expect total_size %u, seg_id %u, Recv total_size_valid %u, total_size %u, seg_id_valid %u, seg_id %u, data_len_valid %u, data_len %u\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), total_size, (*(req)).seg_id, (((*(resp)).total_size_valid) as i32), (*(resp)).total_size, (((*(resp)).seg_id_valid) as i32), (*(resp)).seg_id, (((*(resp)).data_valid) as i32), (*(resp)).data_len) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: %s: Unmatched qdss trace data, Expect total_size %u, seg_id %u, Recv total_size_valid %u, total_size %u, seg_id_valid %u, seg_id %u, data_len_valid %u, data_len %u\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), total_size, (*(req)).seg_id, (((*(resp)).total_size_valid) as i32), (*(resp)).total_size, (((*(resp)).seg_id_valid) as i32), (*(resp)).seg_id, (((*(resp)).data_valid) as i32), (*(resp)).data_len);
                    }
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                { let __old = remaining; let __nv = __old.wrapping_sub((*(resp)).data_len); remaining = __nv; __nv };
                { let __old = p_qdss_trace_data_temp; let __nv = __old.wrapping_offset(((*(resp)).data_len) as isize); p_qdss_trace_data_temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if ((((remaining) == ((0 as u32)))) && (((((((*(resp)).end_valid) as i32)) != 0) && (((((*(resp)).end) as i32)) != 0)))) {
                ret = icnss_genl_send_msg(((p_qdss_trace_data) as *mut core::ffi::c_void), (((1 as i32)) as u8), file_name, total_size);
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Fail to save QDSS trace data: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to save QDSS trace data: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    ret = ((22 as i32)).wrapping_neg();
                }
            } else {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: %s: QDSS trace file corrupted: remaining %u, end_valid %u, end %u\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), remaining, (((*(resp)).end_valid) as i32), (((*(resp)).end) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: %s: QDSS trace file corrupted: remaining %u, end_valid %u, end %u\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((b"icnss_wlfw_qdss_data_send_sync\0".as_ptr()) as *const u8), remaining, (((*(resp)).end_valid) as i32), (((*(resp)).end) as i32));
                }
                ret = ((22 as i32)).wrapping_neg();
            }
        } // label: fail
        kfree(((p_qdss_trace_data) as *const core::ffi::c_void));
    } // label: end
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1439
unsafe extern "C" fn icnss_get_qdss_cfg_filename(mut r#priv: *mut icnss_priv, mut filename: *mut u8, mut filename_len: u32) {
    let mut filename_tmp: [u8; 50] = core::mem::zeroed::<[u8; 50]>();
    let mut build_str: *mut u8 = ((b"debug_\0".as_ptr()) as *mut u8);
    if (((((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"qdss_trace_config_%s%s.cfg\0".as_ptr()) as *const u8), build_str, ((b"v1\0".as_ptr()) as *mut u8));
    } else {
        snprintf((((&raw mut (filename_tmp))) as *mut u8), ((filename_len) as u64), ((b"qdss_trace_config.cfg\0".as_ptr()) as *const u8));
    }
    icnss_add_fw_prefix_name(r#priv, filename, (((&raw mut (filename_tmp))) as *mut u8));
}

// source line 1457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_qdss_dnld_send_sync(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: *mut wlfw_qdss_trace_config_download_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_config_download_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_config_download_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_config_download_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut filename: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut temp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut remaining: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_req_fw: {
        '__lbl_err_send: {
            fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            ret = (0 as i32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending QDSS config download message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((6172u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((6172u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_config_download_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_config_download_resp_msg_v01);
            if (!(!(resp).is_null())) {
                kfree(((req) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            icnss_get_qdss_cfg_filename(r#priv, (((&raw mut (filename))) as *mut u8), (((45u64)) as u32));
            ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8), (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: Failed to load QDSS: %s ret:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to load QDSS: %s ret:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8), ret);
                }
                break '__lbl_err_req_fw;
            }
            temp = (*(fw_entry)).data;
            remaining = (((*(fw_entry)).size) as u32);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Downloading QDSS: %s, size: %u\n\0".as_ptr()) as *const u8), (((&raw mut (filename))) as *mut u8), remaining);
            }
            '__kf_loop_1: while (remaining) != 0 {
                (*(req)).total_size_valid = (((1 as i32)) as u8);
                (*(req)).total_size = remaining;
                (*(req)).seg_id_valid = (((1 as i32)) as u8);
                (*(req)).data_valid = (((1 as i32)) as u8);
                (*(req)).end_valid = (((1 as i32)) as u8);
                if ((remaining) > ((((6144 as i32)) as u32))) {
                    (*(req)).data_len = (((6144 as i32)) as u32);
                } else {
                    (*(req)).data_len = remaining;
                    (*(req)).end = (((1 as i32)) as u8);
                }
                memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((temp) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
                ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_config_download_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_err_send;
                }
                ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (68 as i32), (((6167 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_config_download_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
                if ((ret) < ((0 as i32))) {
                    qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to send respond QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send respond QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_err_send;
                }
                ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for response of QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for response of QDSS download request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_err_send;
                }
                if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: QDSS download request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QDSS download request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                    break '__lbl_err_send;
                }
                { let __old = remaining; let __nv = __old.wrapping_sub((*(req)).data_len); remaining = __nv; __nv };
                { let __old = temp; let __nv = __old.wrapping_offset(((*(req)).data_len) as isize); temp = __nv; __nv };
                { let __lp = ((&raw mut (*(req)).seg_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            release_firmware(fw_entry);
            kfree(((req) as *const core::ffi::c_void));
            kfree(((resp) as *const core::ffi::c_void));
            return (0 as i32);
        } // label: err_send
        release_firmware(fw_entry);
    } // label: err_req_fw
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_wlan_mode_send_sync_msg(mut r#priv: *mut icnss_priv, mut mode: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_wlan_mode_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_mode_req_msg_v01);
    let mut resp: *mut wlfw_wlan_mode_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_mode_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((mode) == ((4 as i32))))) {
            return (0 as i32);
        }
        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((mode) == ((4 as i32))))) {
            return (0 as i32);
        }
        {
            { {
}
_printk(((b"%sicnss2_qmi: Sending Mode request, state: 0x%lx, mode: %d\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state, mode) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Sending Mode request, state: 0x%lx, mode: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state, mode);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_mode_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wlan_mode_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mode = mode;
        (*(req)).hw_debug_valid = (((1 as i32)) as u8);
        (*(req)).hw_debug = (((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0))))) as u8);
        if (((*(r#priv)).wlan_en_delay_ms) >= ((((100 as i32)) as u32))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Setting WLAN_EN delay: %d ms\n\0".as_ptr()) as *const u8), (*(r#priv)).wlan_en_delay_ms);
            }
            (*(req)).wlan_en_delay_valid = (((1 as i32)) as u8);
            (*(req)).wlan_en_delay = (*(r#priv)).wlan_en_delay_ms;
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).mode_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wlan_mode_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Mode resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Mode resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1620 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1620 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_45();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (34 as i32), (((48 as i32)) as u64), (((((&raw mut (wlfw_wlan_mode_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send Mode req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send Mode req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1630 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1630 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_46();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((((*(r#priv)).ctrl_params).qmi_timeout) as u64)).wrapping_add(msecs_to_jiffies((*(r#priv)).wlan_en_delay_ms))));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Mode resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Mode resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1638 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1638 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_47();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Mode request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Mode request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1643 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1643 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_48();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).mode_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((mode) == ((4 as i32))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Clear mode on 0x%lx, mode: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, mode);
            }
            clear_bit((((16 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        } else {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Set mode on 0x%lx, mode: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, mode);
            }
            set_bit((((16 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).mode_req_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 1671
unsafe extern "C" fn wlfw_send_qdss_trace_mode_req(mut r#priv: *mut icnss_priv, mut mode: i32, mut option: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut req: *mut wlfw_qdss_trace_mode_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mode_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_mode_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mode_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        rc = (0 as i32);
        tmp = (0 as i32);
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_mode_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_mode_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mode_valid = (((1 as i32)) as u8);
        (*(req)).mode = mode;
        (*(req)).option_valid = (((1 as i32)) as u8);
        (*(req)).option = option;
        tmp = (((*(r#priv)).hw_trc_override) as i32);
        (*(req)).hw_trc_disable_override_valid = (((1 as i32)) as u8);
        (*(req)).hw_trc_disable_override = (if ((tmp) > ((2 as i32))) { (2 as i32) } else { (if ((tmp) < ((0 as i32))) { (0 as i32) } else { tmp }) });
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: %s: mode %u, option %llu, hw_trc_disable_override: %u\0".as_ptr()) as *const u8), ((b"wlfw_send_qdss_trace_mode_req\0".as_ptr()) as *const u8), mode, option, (*(req)).hw_trc_disable_override);
        }
        rc = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_mode_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((rc) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for QDSS Mode resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), rc) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for QDSS Mode resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), rc);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1714 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1714 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_49();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        rc = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (69 as i32), (((25 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_mode_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((rc) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send QDSS Mode req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), rc) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send QDSS Mode req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), rc);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1724 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1724 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_50();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        rc = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((rc) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: QDSS Mode resp wait failed with rc %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), rc) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QDSS Mode resp wait failed with rc %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), rc);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1731 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1731 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_51();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI QDSS Mode request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI QDSS Mode request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1736 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1736 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_52();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                rc = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_qdss_trace_start(mut r#priv: *mut icnss_priv) -> i32 {
    return wlfw_send_qdss_trace_mode_req(r#priv, (1 as i32), (0 as u64));
}

// source line 1753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_qdss_trace_stop(mut r#priv: *mut icnss_priv, mut option: u64) -> i32 {
    return wlfw_send_qdss_trace_mode_req(r#priv, (0 as i32), option);
}

// source line 1766
unsafe extern "C" fn icnss_wlfw_misc_req_send_sync(mut r#priv: *mut icnss_priv, mut r#type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_misc_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_misc_req_msg_v01);
    let mut resp: *mut wlfw_misc_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_misc_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        ret = (0 as i32);
        if ((((r#type) <= (((-2147483648i128) as i32)))) || (((r#type) >= ((2147483647 as i32))))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid type[%d] for MISC_REQ\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid type[%d] for MISC_REQ\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type);
            }
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_misc_req_msg_v01);
        if (!(!(req).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to allocate req for MISC_REQ[%d]\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to allocate req for MISC_REQ[%d]\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type);
            }
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_misc_resp_msg_v01);
        if (!(!(resp).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to allocate resp for MISC_REQ[%d]\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to allocate resp for MISC_REQ[%d]\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type);
            }
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_misc_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type, ret);
            }
            break '__lbl_end;
        }
        (*(req)).r#type = r#type;
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (99 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_misc_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type, ret);
            }
            break '__lbl_end;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for resp of MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type, ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for resp of MISC_REQ[%d]: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type, ret);
            }
            break '__lbl_end;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: MISC_REQ[%d] failed, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), r#type, ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: MISC_REQ[%d] failed, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), r#type, ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_end;
            } else {
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sent MISC_REQ[%d] successfully\n\0".as_ptr()) as *const u8), r#type);
                }
                ret = (0 as i32);
            }
        }
    } // label: end
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1834
unsafe extern "C" fn wlfw_wlan_cfg_send_sync_msg(mut r#priv: *mut icnss_priv, mut req: *mut wlfw_wlan_cfg_req_msg_v01) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut resp: *mut wlfw_wlan_cfg_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_cfg_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending config request, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        resp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_cfg_resp_msg_v01);
        if (!(!(resp).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).cfg_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wlan_cfg_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Config resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Config resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1857 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1857 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_53();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (35 as i32), (((3365 as i32)) as u64), (((((&raw mut (wlfw_wlan_cfg_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send Config req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send Config req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1867 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1867 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_54();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Config resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Config resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1874 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1874 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_55();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Config request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Config request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1879 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1879 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_56();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).cfg_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).cfg_req_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 1895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_send_fw_shutdown_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_shutdown_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_shutdown_req_msg_v01);
    let mut resp: *mut wlfw_shutdown_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_shutdown_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            { {
}
_printk(((b"%sicnss2_qmi: Sending FW shutdown request, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Sending FW shutdown request, state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_shutdown_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_shutdown_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).shutdown_valid = (((1 as i32)) as u8);
        (*(req)).shutdown = (((1 as i32)) as u8);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_shutdown_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for shutdown resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for shutdown resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (67 as i32), (((4 as i32)) as u64), (((((&raw mut (wlfw_shutdown_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send Shutdown req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send Shutdown req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Shutdown resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Shutdown resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI FW shutdown request rejected result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI FW shutdown request rejected result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1961
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_ini_send_sync_msg(mut r#priv: *mut icnss_priv, mut fw_log_mode: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_ini_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ini_req_msg_v01);
    let mut resp: *mut wlfw_ini_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_ini_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending ini sync request, state: 0x%lx, fw_log_mode: %d\n\0".as_ptr()) as *const u8), (*(r#priv)).state, ((fw_log_mode) as i32));
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_ini_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_ini_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).enablefwlog_valid = (((1 as i32)) as u8);
        (*(req)).enablefwlog = fw_log_mode;
        { let __lp = ((&raw mut ((*(r#priv)).stats).ini_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_ini_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for INI resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for INI resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (1991 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (1991 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_57();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (47 as i32), (((4 as i32)) as u64), (((((&raw mut (wlfw_ini_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send INI req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send INI req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2001 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2001 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_58();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: INI resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: INI resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2007 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2007 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_59();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI INI request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI INI request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2012 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2012 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_60();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).ini_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).ini_req_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 2030
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_athdiag_read_send_sync_msg(mut r#priv: *mut icnss_priv, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut data: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_athdiag_read_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_read_req_msg_v01);
    let mut resp: *mut wlfw_athdiag_read_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_read_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Diag read: state 0x%lx, offset %x, mem_type %x, data_len %u\n\0".as_ptr()) as *const u8), (*(r#priv)).state, offset, mem_type, data_len);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((12u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_athdiag_read_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((6156u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((6156u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_athdiag_read_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).offset = offset;
        (*(req)).mem_type = mem_type;
        (*(req)).data_len = data_len;
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_athdiag_read_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for Athdiag Read resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for Athdiag Read resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (48 as i32), (((21 as i32)) as u64), (((((&raw mut (wlfw_athdiag_read_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send Athdiag Read req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send Athdiag Read req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Athdaig Read resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Athdaig Read resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI Athdiag Read request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Athdiag Read request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            } else {
                ret = (0 as i32);
            }
        }
        if (((!(((*(resp)).data_valid) != 0))) || ((((*(resp)).data_len) < (data_len)))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Athdiag read data is invalid, data_valid = %u, data_len = %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((*(resp)).data_valid) as i32), (*(resp)).data_len) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Athdiag read data is invalid, data_valid = %u, data_len = %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(resp)).data_valid) as i32), (*(resp)).data_len);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        memcpy(((data) as *mut core::ffi::c_void), (((((&raw mut (*(resp)).data)) as *mut u8)) as *const core::ffi::c_void), (((*(resp)).data_len) as u64));
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_athdiag_write_send_sync_msg(mut r#priv: *mut icnss_priv, mut offset: u32, mut mem_type: u32, mut data_len: u32, mut data: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_athdiag_write_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_write_req_msg_v01);
    let mut resp: *mut wlfw_athdiag_write_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_athdiag_write_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Diag write: state 0x%lx, offset %x, mem_type %x, data_len %u, data %pK\n\0".as_ptr()) as *const u8), (*(r#priv)).state, offset, mem_type, data_len, data);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((6156u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((6156u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_athdiag_write_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_athdiag_write_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).offset = offset;
        (*(req)).mem_type = mem_type;
        (*(req)).data_len = data_len;
        memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((data_len) as u64));
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_athdiag_write_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for Athdiag Write resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for Athdiag Write resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (49 as i32), (((6163 as i32)) as u64), (((((&raw mut (wlfw_athdiag_write_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send Athdiag Write req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send Athdiag Write req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Athdiag Write resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Athdiag Write resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI Athdiag Write request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Athdiag Write request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            } else {
                ret = (0 as i32);
            }
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_rejuvenate_ack_send_sync_msg(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_rejuvenate_ack_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_rejuvenate_ack_req_msg_v01);
    let mut resp: *mut wlfw_rejuvenate_ack_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_rejuvenate_ack_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending rejuvenate ack request, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_rejuvenate_ack_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_rejuvenate_ack_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).rejuvenate_ack_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_rejuvenate_ack_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to init txn for Rejuvenate Ack resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to init txn for Rejuvenate Ack resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2204 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2204 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_61();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (58 as i32), (0 as u64), (((((&raw mut (wlfw_rejuvenate_ack_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Fail to send Rejuvenate Ack req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Fail to send Rejuvenate Ack req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2215 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2215 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_62();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: fatal: Rejuvenate Ack resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: Rejuvenate Ack resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                {
                    if (!(ignore_fw_timeout)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2223 as i32)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2223 as i32));
                        }
                        {
                            __kabi_asm_icnss2_qmi_63();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: fatal: QMI Rejuvenate Ack request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: fatal: QMI Rejuvenate Ack request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                    }
                    {
                        if (!(ignore_fw_timeout)) {
                            {
                                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (2228 as i32)) };
                                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (2228 as i32));
                            }
                            {
                                __kabi_asm_icnss2_qmi_64();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(r#priv)).stats).rejuvenate_ack_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(r#priv)).stats).rejuvenate_ack_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 2246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_dynamic_feature_mask_send_sync_msg(mut r#priv: *mut icnss_priv, mut __loc_dynamic_feature_mask: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_dynamic_feature_mask_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_dynamic_feature_mask_req_msg_v01);
    let mut resp: *mut wlfw_dynamic_feature_mask_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_dynamic_feature_mask_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid state for dynamic feature: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid state for dynamic feature: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: FW rejuvenate is disabled from quirks\n\0".as_ptr()) as *const u8));
            }
            return (0 as i32);
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending dynamic feature mask request, val 0x%llx, state: 0x%lx\n\0".as_ptr()) as *const u8), __loc_dynamic_feature_mask, (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_dynamic_feature_mask_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_dynamic_feature_mask_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mask_valid = (((1 as i32)) as u8);
        (*(req)).mask = __loc_dynamic_feature_mask;
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_dynamic_feature_mask_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for Dynamic Feature Mask resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for Dynamic Feature Mask resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (59 as i32), (((11 as i32)) as u64), (((((&raw mut (wlfw_dynamic_feature_mask_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send Dynamic Feature Mask req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send Dynamic Feature Mask req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Dynamic Feature Mask resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Dynamic Feature Mask resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI Dynamic Feature Mask request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Dynamic Feature Mask request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: prev_mask_valid %u, prev_mask 0x%llx, curr_maks_valid %u, curr_mask 0x%llx\n\0".as_ptr()) as *const u8), (((*(resp)).prev_mask_valid) as i32), (*(resp)).prev_mask, (((*(resp)).curr_mask_valid) as i32), (*(resp)).curr_mask);
        }
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2324
unsafe extern "C" fn icnss_handle_rejuvenate(mut r#priv: *mut icnss_priv) {
    let mut event_data: *mut icnss_event_pd_service_down_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data);
    let mut fw_down_data: icnss_uevent_fw_down_data = { let mut __init: icnss_uevent_fw_down_data = core::mem::zeroed();
__init.crashed = ((0 as i32)) != 0;
__init };
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_event_pd_service_down_data);
    if ((event_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_pd_service_down_data))) {
        return;
    }
    (*(event_data)).crashed = ((1 as i32)) != 0;
    (*(event_data)).fw_rejuvenate = ((1 as i32)) != 0;
    (fw_down_data).crashed = ((1 as i32)) != 0;
    set_bit((((15 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    icnss_call_driver_uevent(r#priv, (((1 as i32)) as u32), (((((&raw mut (fw_down_data))) as *mut icnss_uevent_fw_down_data)) as *mut core::ffi::c_void));
    icnss_driver_event_post(r#priv, (((5 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
}

// source line 2344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_qdss_trace_mem_info_send_sync(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: *mut wlfw_qdss_trace_mem_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mem_info_req_msg_v01);
    let mut resp: *mut wlfw_qdss_trace_mem_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_qdss_trace_mem_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut qdss_mem: *mut icnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        qdss_mem = (((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem);
        ret = (0 as i32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending QDSS trace mem info, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_qdss_trace_mem_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_qdss_trace_mem_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).mem_seg_len = (*(r#priv)).qdss_mem_seg_len;
        if (((*(r#priv)).qdss_mem_seg_len) > ((((52 as i32)) as u32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).mem_seg_len))) { break '__kf_loop_1; }
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Memory for FW, va: 0x%pK, pa: %pa, size: 0x%zx, type: %u\n\0".as_ptr()) as *const u8), ((*(qdss_mem).wrapping_offset((i) as isize))).va, (((&raw mut ((*(qdss_mem).wrapping_offset((i) as isize))).pa)) as *mut u64), ((*(qdss_mem).wrapping_offset((i) as isize))).size, ((*(qdss_mem).wrapping_offset((i) as isize))).r#type);
                }
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr = ((*(qdss_mem).wrapping_offset((i) as isize))).pa;
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size = ((((*(qdss_mem).wrapping_offset((i) as isize))).size) as u32);
                ((*((((&raw mut (*(req)).mem_seg)) as *mut wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).r#type = ((((*(qdss_mem).wrapping_offset((i) as isize))).r#type) as i32);
            }
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_qdss_trace_mem_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to initialize txn for QDSS trace mem request: err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to initialize txn for QDSS trace mem request: err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (64 as i32), (((892 as i32)) as u64), (((((&raw mut (wlfw_qdss_trace_mem_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send QDSS trace mem info request: err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send QDSS trace mem info request: err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to wait for response of QDSS trace mem info request, err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to wait for response of QDSS trace mem info request, err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: QDSS trace mem info request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QDSS trace mem info request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_m3_dump_upload_done_send_sync(mut r#priv: *mut icnss_priv, mut pdev_id: u32, mut status: i32) -> i32 {
    let mut req: *mut wlfw_m3_dump_upload_done_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_dump_upload_done_req_msg_v01);
    let mut resp: *mut wlfw_m3_dump_upload_done_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_dump_upload_done_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_m3_dump_upload_done_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_m3_dump_upload_done_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending M3 Upload done req, pdev %d, status %d\n\0".as_ptr()) as *const u8), pdev_id, status);
        }
        (*(req)).pdev_id = pdev_id;
        (*(req)).status = ((status) as u32);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_m3_dump_upload_done_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to initialize txn for M3 dump upload done req: err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to initialize txn for M3 dump upload done req: err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (78 as i32), (((14 as i32)) as u64), (((((&raw mut (wlfw_m3_dump_upload_done_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send M3 dump upload done request: err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send M3 dump upload done request: err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to wait for response of M3 dump upload done request, err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to wait for response of M3 dump upload done request, err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: M3 Dump Upload Done Req failed, result: %d, err: 0x%X\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: M3 Dump Upload Done Req failed, result: %d, err: 0x%X\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2492
unsafe extern "C" fn fw_ready_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received FW Ready Indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        { {
}
_printk(((b"\x013icnss2_qmi: spurious indication\n\0".as_ptr()) as *const u8)) };
        return;
    }
    icnss_driver_event_post(r#priv, (((2 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2509
unsafe extern "C" fn msa_ready_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ind_msg: *const wlfw_msa_ready_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_msa_ready_ind_msg_v01);
    let mut msa_base_addr: u64 = 0 as u64;
    let mut hang_data_phy_addr: u64 = 0 as u64;
    '__lbl_fail: {
        '__lbl_out: {
            '__lbl_exit: {
                r#priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
                dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
                ind_msg = ((data) as *const wlfw_msa_ready_ind_msg_v01);
                msa_base_addr = (*(r#priv)).msa_pa;
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received MSA Ready Indication\n\0".as_ptr()) as *const u8));
                }
                if (!(!(txn).is_null())) {
                    { {
}
_printk(((b"\x013icnss2_qmi: spurious indication\n\0".as_ptr()) as *const u8)) };
                    return;
                }
                { let __lp = ((&raw mut ((*(r#priv)).stats).msa_ready_ind)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if ((((((((*(ind_msg)).hang_data_length_valid) as i32)) != 0) && (((((*(ind_msg)).hang_data_length) as i32)) != 0))) && ((((((*(ind_msg)).hang_data_length) as i32)) <= ((400 as i32))))) {
                    (*(r#priv)).hang_event_data_len = (*(ind_msg)).hang_data_length;
                } else {
                    break '__lbl_out;
                }
                if ((((((*(ind_msg)).hang_data_addr_offset_valid) as i32)) != 0) && ((((*(ind_msg)).hang_data_addr_offset) <= ((((*(r#priv)).msa_mem_size).wrapping_sub((((*(ind_msg)).hang_data_length) as u32))))))) {
                    hang_data_phy_addr = ((msa_base_addr).wrapping_add((((*(ind_msg)).hang_data_addr_offset) as u64)));
                } else {
                    break '__lbl_out;
                }
                if (((*(r#priv)).hang_event_data_pa) == (hang_data_phy_addr)) {
                    break '__lbl_exit;
                }
                (*(r#priv)).hang_event_data_pa = hang_data_phy_addr;
                (*(r#priv)).hang_event_data_va = devm_ioremap(dev, (*(r#priv)).hang_event_data_pa, (((*(ind_msg)).hang_data_length) as u64));
                if (!(!((*(r#priv)).hang_event_data_va).is_null())) {
                    {
                        { {
}
_printk(((b"%sicnss2_qmi: Hang Data ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).hang_event_data_pa)) as *mut u64)) };
                        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Hang Data ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).hang_event_data_pa)) as *mut u64));
                    }
                    break '__lbl_fail;
                }
            } // label: exit
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Hang Event Data details,Offset:0x%x, Length:0x%x,va_addr: 0x%pK\n\0".as_ptr()) as *const u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32), (*(r#priv)).hang_event_data_va);
            }
            return;
        } // label: out
        {
            { {
}
_printk(((b"%sicnss2_qmi: Invalid Hang Data details, Offset:0x%x, Length:0x%x\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid Hang Data details, Offset:0x%x, Length:0x%x\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32));
        }
    } // label: fail
    (*(r#priv)).hang_event_data_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(r#priv)).hang_event_data_pa = (0 as u64);
    (*(r#priv)).hang_event_data_len = (0 as u16);
}

// source line 2581
unsafe extern "C" fn pin_connect_result_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_pin_connect_result_ind_msg_v01 = ((data) as *const wlfw_pin_connect_result_ind_msg_v01);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received Pin Connect Result Indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        { {
}
_printk(((b"\x013icnss2_qmi: spurious indication\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((*(ind_msg)).pwr_pin_result_valid) != 0 {
        (*(r#priv)).pwr_pin_result = (*(ind_msg)).pwr_pin_result;
    }
    if ((*(ind_msg)).phy_io_pin_result_valid) != 0 {
        (*(r#priv)).phy_io_pin_result = (*(ind_msg)).phy_io_pin_result;
    }
    if ((*(ind_msg)).rf_pin_result_valid) != 0 {
        (*(r#priv)).rf_pin_result = (*(ind_msg)).rf_pin_result;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Pin connect Result: pwr_pin: 0x%x phy_io_pin: 0x%x rf_io_pin: 0x%x\n\0".as_ptr()) as *const u8), (*(ind_msg)).pwr_pin_result, (*(ind_msg)).phy_io_pin_result, (*(ind_msg)).rf_pin_result);
    }
    { let __lp = ((&raw mut ((*(r#priv)).stats).pin_connect_result)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 2608
unsafe extern "C" fn rejuvenate_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_rejuvenate_ind_msg_v01 = ((data) as *const wlfw_rejuvenate_ind_msg_v01);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received Rejuvenate Indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        { {
}
_printk(((b"\x013icnss2_qmi: spurious indication\n\0".as_ptr()) as *const u8)) };
        return;
    }
    icnss_ignore_fw_timeout(((1 as i32)) != 0);
    if ((*(ind_msg)).cause_for_rejuvenation_valid) != 0 {
        (*(r#priv)).cause_for_rejuvenation = (*(ind_msg)).cause_for_rejuvenation;
    } else {
        (*(r#priv)).cause_for_rejuvenation = (0 as u8);
    }
    if ((*(ind_msg)).requesting_sub_system_valid) != 0 {
        (*(r#priv)).requesting_sub_system = (*(ind_msg)).requesting_sub_system;
    } else {
        (*(r#priv)).requesting_sub_system = (0 as u8);
    }
    if ((*(ind_msg)).line_number_valid) != 0 {
        (*(r#priv)).line_number = (*(ind_msg)).line_number;
    } else {
        (*(r#priv)).line_number = (0 as u16);
    }
    if ((*(ind_msg)).function_name_valid) != 0 {
        memcpy((((((&raw mut (*(r#priv)).function_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (*(ind_msg)).function_name)) as *const u8)) as *const core::ffi::c_void), (((129 as i32)) as u64));
    } else {
        memset((((((&raw mut (*(r#priv)).function_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((129 as i32)) as u64));
    }
    {
        { {
}
_printk(((b"%sicnss2_qmi: Cause for rejuvenation: 0x%x, requesting sub-system: 0x%x, line number: %u, function name: %s\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (((*(r#priv)).cause_for_rejuvenation) as i32), (((*(r#priv)).requesting_sub_system) as i32), (((*(r#priv)).line_number) as i32), (((&raw mut (*(r#priv)).function_name)) as *mut u8)) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Cause for rejuvenation: 0x%x, requesting sub-system: 0x%x, line number: %u, function name: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(r#priv)).cause_for_rejuvenation) as i32), (((*(r#priv)).requesting_sub_system) as i32), (((*(r#priv)).line_number) as i32), (((&raw mut (*(r#priv)).function_name)) as *mut u8));
    }
    { let __lp = ((&raw mut ((*(r#priv)).stats).rejuvenate_ind)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    icnss_handle_rejuvenate(r#priv);
}

// source line 2653
unsafe extern "C" fn cal_done_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received QMI WLFW calibration done indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    (*(r#priv)).cal_done = (((1 as i32)) as u8);
    clear_bit((((21 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
}

// source line 2669
unsafe extern "C" fn fw_init_done_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ind_msg: *const wlfw_fw_init_done_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_fw_init_done_ind_msg_v01);
    let mut msa_base_addr: u64 = 0 as u64;
    let mut hang_data_phy_addr: u64 = 0 as u64;
    '__lbl_post: {
        '__lbl_fail: {
            '__lbl_out: {
                '__lbl_exit: {
                    r#priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
                    dev = (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device);
                    ind_msg = ((data) as *const wlfw_fw_init_done_ind_msg_v01);
                    msa_base_addr = (*(r#priv)).msa_pa;
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received QMI WLFW FW initialization done indication\n\0".as_ptr()) as *const u8));
                    }
                    if (!(!(txn).is_null())) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        return;
                    }
                    if ((((((((*(ind_msg)).hang_data_length_valid) as i32)) != 0) && (((((*(ind_msg)).hang_data_length) as i32)) != 0))) && ((((((*(ind_msg)).hang_data_length) as i32)) <= ((400 as i32))))) {
                        (*(r#priv)).hang_event_data_len = (*(ind_msg)).hang_data_length;
                    } else {
                        break '__lbl_out;
                    }
                    if ((((((*(ind_msg)).hang_data_addr_offset_valid) as i32)) != 0) && ((((*(ind_msg)).hang_data_addr_offset) <= ((((*(r#priv)).msa_mem_size).wrapping_sub((((*(ind_msg)).hang_data_length) as u32))))))) {
                        hang_data_phy_addr = ((msa_base_addr).wrapping_add((((*(ind_msg)).hang_data_addr_offset) as u64)));
                    } else {
                        break '__lbl_out;
                    }
                    if (((*(r#priv)).hang_event_data_pa) == (hang_data_phy_addr)) {
                        break '__lbl_exit;
                    }
                    (*(r#priv)).hang_event_data_pa = hang_data_phy_addr;
                    (*(r#priv)).hang_event_data_va = devm_ioremap(dev, (*(r#priv)).hang_event_data_pa, (((*(ind_msg)).hang_data_length) as u64));
                    if (!(!((*(r#priv)).hang_event_data_va).is_null())) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: Hang Data ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).hang_event_data_pa)) as *mut u64)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Hang Data ioremap failed: phy addr: %pa\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(r#priv)).hang_event_data_pa)) as *mut u64));
                        }
                        break '__lbl_fail;
                    }
                } // label: exit
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Hang Event Data details,Offset:0x%x, Length:0x%x,va_addr: 0x%pK\n\0".as_ptr()) as *const u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32), (*(r#priv)).hang_event_data_va);
                }
                break '__lbl_post;
            } // label: out
            {
                { {
}
_printk(((b"%sicnss2_qmi: Invalid Hang Data details, Offset:0x%x, Length:0x%x\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid Hang Data details, Offset:0x%x, Length:0x%x\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ind_msg)).hang_data_addr_offset, (((*(ind_msg)).hang_data_length) as i32));
            }
        } // label: fail
        (*(r#priv)).hang_event_data_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(r#priv)).hang_event_data_pa = (0 as u64);
        (*(r#priv)).hang_event_data_len = (0 as u16);
    } // label: post
    icnss_driver_event_post(r#priv, (((9 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2745
unsafe extern "C" fn wlfw_qdss_trace_req_mem_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_qdss_trace_req_mem_ind_msg_v01 = ((data) as *const wlfw_qdss_trace_req_mem_ind_msg_v01);
    let mut i: i32 = 0 as i32;
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received QMI WLFW QDSS trace request mem indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    if (((((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        icnss_free_qdss_mem(r#priv);
    }
    if ((*(r#priv)).qdss_mem_seg_len) != 0 {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Ignore double allocation for QDSS trace, current len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Ignore double allocation for QDSS trace, current len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len);
        }
        return;
    }
    (*(r#priv)).qdss_mem_seg_len = (*(ind_msg)).mem_seg_len;
    if (((*(r#priv)).qdss_mem_seg_len) > ((((52 as i32)) as u32))) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).qdss_mem_seg_len);
        }
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).qdss_mem_seg_len))) { break '__kf_loop_1; }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: QDSS requests for memory, size: 0x%x, type: %u\n\0".as_ptr()) as *const u8), ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type);
            }
            ((*((((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem)).wrapping_offset((i) as isize))).r#type = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).r#type) as u32);
            ((*((((&raw mut (*(r#priv)).qdss_mem)) as *mut icnss_fw_mem)).wrapping_offset((i) as isize))).size = ((((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_s_v01)).wrapping_offset((i) as isize))).size) as u64);
        }
    }
    icnss_driver_event_post(r#priv, (((10 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2793
unsafe extern "C" fn wlfw_qdss_trace_save_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ind_msg: *const wlfw_qdss_trace_save_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_qdss_trace_save_ind_msg_v01);
    let mut event_data: *mut icnss_qmi_event_qdss_trace_save_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_qmi_event_qdss_trace_save_data);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_event_data: {
        r#priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
        ind_msg = ((data) as *const wlfw_qdss_trace_save_ind_msg_v01);
        i = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received QMI WLFW QDSS trace save indication\n\0".as_ptr()) as *const u8));
        }
        if (!(!(txn).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: QDSS_trace_save info: source %u, total_size %u, file_name_valid %u, file_name %s\n\0".as_ptr()) as *const u8), (*(ind_msg)).source, (*(ind_msg)).total_size, (((*(ind_msg)).file_name_valid) as i32), (((&raw const (*(ind_msg)).file_name)) as *const u8));
        }
        event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((552u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((552u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_qmi_event_qdss_trace_save_data);
        if (!(!(event_data).is_null())) {
            return;
        }
        (*(event_data)).mem_type = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset(((0 as i32)) as isize))).r#type;
        (*(event_data)).total_size = (*(ind_msg)).total_size;
        (*(event_data)).mem_seg_len = (*(ind_msg)).mem_seg_len;
        if ((*(ind_msg)).mem_seg_valid) != 0 {
            if (((*(ind_msg)).mem_seg_len) > ((((32 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(ind_msg)).mem_seg_len) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid seg len %u\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ind_msg)).mem_seg_len);
                }
                break '__lbl_free_event_data;
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: QDSS_trace_save seg len %u\n\0".as_ptr()) as *const u8), (*(ind_msg)).mem_seg_len);
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(ind_msg)).mem_seg_len))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(event_data)).mem_seg)) as *mut icnss_mem_seg)).wrapping_offset((i) as isize))).addr = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr;
                    ((*((((&raw mut (*(event_data)).mem_seg)) as *mut icnss_mem_seg)).wrapping_offset((i) as isize))).size = ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size;
                    if (((*(event_data)).mem_type) != (((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).r#type)) {
                        {
                            { {
}
_printk(((b"%sicnss2_qmi: FW Mem file save ind cannot have multiple mem types\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: FW Mem file save ind cannot have multiple mem types\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        break '__lbl_free_event_data;
                    }
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: seg-%d: addr 0x%llx size 0x%x\n\0".as_ptr()) as *const u8), i, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).addr, ((*((((&raw const (*(ind_msg)).mem_seg)) as *const wlfw_mem_seg_resp_s_v01)).wrapping_offset((i) as isize))).size);
                    }
                }
            }
        }
        if ((*(ind_msg)).file_name_valid) != 0 {
            sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), (((&raw const (*(ind_msg)).file_name)) as *const u8), (((17 as i32)) as u64));
        }
        if (((*(ind_msg)).source) == ((((1 as i32)) as u32))) {
            if (!(((*(ind_msg)).file_name_valid) != 0)) {
                sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), ((b"qdss_trace_wcss_etb\0".as_ptr()) as *const u8), (((17 as i32)) as u64));
            }
            icnss_driver_event_post(r#priv, (((16 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
        } else {
            if (!(((*(ind_msg)).file_name_valid) != 0)) {
                sized_strscpy((((&raw mut (*(event_data)).file_name)) as *mut u8), ((b"qdss_trace_ddr\0".as_ptr()) as *const u8), (((17 as i32)) as u64));
            }
            icnss_driver_event_post(r#priv, (((11 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
        }
        return;
    } // label: free_event_data
    kfree(((event_data) as *const core::ffi::c_void));
}

// source line 2868
unsafe extern "C" fn wlfw_qdss_trace_free_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    icnss_driver_event_post(r#priv, (((12 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2880
unsafe extern "C" fn icnss_wlfw_respond_get_info_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_respond_get_info_ind_msg_v01 = ((data) as *const wlfw_respond_get_info_ind_msg_v01);
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2_qmi: Extract message with event length: %d, type: %d, is last: %d, seq no: %d\n\0".as_ptr()) as *const u8), (*(ind_msg)).data_len, (((*(ind_msg)).r#type) as i32), (((*(ind_msg)).is_last) as i32), (*(ind_msg)).seq_no);
    }
    if ((!((*(r#priv)).get_info_cb_ctx).is_null()) && (((*(r#priv)).get_info_cb).is_some())) {
        (((*(r#priv)).get_info_cb).unwrap_unchecked())((*(r#priv)).get_info_cb_ctx, (((((&raw const (*(ind_msg)).data)) as *const u8)) as *mut core::ffi::c_void), (((*(ind_msg)).data_len) as i32));
    }
}

// source line 2903
unsafe extern "C" fn icnss_wlfw_driver_async_data_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut plat_priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_driver_async_data_ind_msg_v01 = ((data) as *const wlfw_driver_async_data_ind_msg_v01);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2_qmi: Received QMI WLFW driver async data indication\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_long_context, ((b"icnss2_qmi: Extract message with event length: %d, type: %d\n\0".as_ptr()) as *const u8), (*(ind_msg)).data_len, (((*(ind_msg)).r#type) as i32));
    }
    if ((!((*(plat_priv)).get_driver_async_data_ctx).is_null()) && (((*(plat_priv)).get_driver_async_data_cb).is_some())) {
        (((*(plat_priv)).get_driver_async_data_cb).unwrap_unchecked())((*(plat_priv)).get_driver_async_data_ctx, (*(ind_msg)).r#type, (((((&raw const (*(ind_msg)).data)) as *const u8)) as *mut core::ffi::c_void), (((*(ind_msg)).data_len) as i32));
    }
}

// source line 2929
unsafe extern "C" fn icnss_wlfw_m3_dump_upload_segs_req_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut d: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ind_msg: *const wlfw_m3_dump_upload_segments_req_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_m3_dump_upload_segments_req_ind_msg_v01);
    let mut event_data: *mut icnss_m3_upload_segments_req_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_m3_upload_segments_req_data);
    let mut max_mapped_addr: u64 = 0 as u64;
    let mut segment_addr: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        r#priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
        ind_msg = ((d) as *const wlfw_m3_dump_upload_segments_req_ind_msg_v01);
        event_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_m3_upload_segments_req_data);
        max_mapped_addr = (0 as u64);
        segment_addr = (0 as u64);
        i = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received QMI WLFW M3 dump upload sigments indication\n\0".as_ptr()) as *const u8));
        }
        if (!(!(txn).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: M3 Dump upload info: pdev_id: %d no_of_segments: %d\n\0".as_ptr()) as *const u8), (*(ind_msg)).pdev_id, (*(ind_msg)).no_of_valid_segments);
        }
        if (((*(ind_msg)).no_of_valid_segments) > ((((10 as i32)) as u32))) {
            return;
        }
        event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((488u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((488u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_m3_upload_segments_req_data);
        if (!(!(event_data).is_null())) {
            return;
        }
        (*(event_data)).pdev_id = (*(ind_msg)).pdev_id;
        (*(event_data)).no_of_valid_segments = (*(ind_msg)).no_of_valid_segments;
        max_mapped_addr = (((*(r#priv)).msa_pa).wrapping_add((((*(r#priv)).msa_mem_size) as u64)));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ind_msg)).no_of_valid_segments))) { break '__kf_loop_1; }
                segment_addr = ((((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).addr) & ((((4294967295 as u32)) as u64)));
                if ((((((((((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).size) > ((((*(r#priv)).msa_mem_size) as u64)))) || (((segment_addr) >= (max_mapped_addr))))) || (((segment_addr) < ((*(r#priv)).msa_pa))))) || (((((((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).size).wrapping_add(segment_addr))) > (max_mapped_addr)))) {
                    {
                        (0 as i32);
                        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received out of range Segment %d Addr: 0x%llx Size: 0x%llx, Name: %s, type: %d\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), segment_addr, ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).size, (((&raw const ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).name)) as *const u8), ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).r#type);
                    }
                    break '__lbl_out;
                }
                ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).addr = segment_addr;
                ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).size = ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).size;
                ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).r#type = ((((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).r#type) as u32);
                sized_strscpy((((&raw mut ((*((((&raw mut (*(event_data)).m3_segment)) as *mut icnss_m3_segment)).wrapping_offset((i) as isize))).name)) as *mut u8), (((&raw const ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).name)) as *const u8), (((17 as i32)) as u64));
                {
                    (0 as i32);
                    ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received Segment %d Addr: 0x%llx Size: 0x%llx, Name: %s, type: %d\n\0".as_ptr()) as *const u8), ((i).wrapping_add((1 as i32))), segment_addr, ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).size, (((&raw const ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).name)) as *const u8), ((*((((&raw const (*(ind_msg)).m3_segment)) as *const wlfw_m3_segment_info_s_v01)).wrapping_offset((i) as isize))).r#type);
                }
            }
        }
        icnss_driver_event_post(r#priv, (((13 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
        return;
    } // label: out
    kfree(((event_data) as *const core::ffi::c_void));
}

// source line 3001
unsafe extern "C" fn icnss_wlfw_wfc_call_status_send_sync(mut r#priv: *mut icnss_priv, mut ind_msg: *const ims_private_service_wfc_call_status_ind_msg_v01) -> i32 {
    let mut req: *mut wlfw_wfc_call_status_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_req_msg_v01);
    let mut resp: *mut wlfw_wfc_call_status_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_status_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Drop IMS WFC indication as FW not initialized\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Drop IMS WFC indication as FW not initialized\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((296u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wfc_call_status_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wfc_call_status_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wfc_call_status_len = (((1u64)) as u32);
        (*((((&raw mut (*(req)).wfc_call_status)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(ind_msg)).wfc_call_active;
        (*(req)).wfc_call_active_valid = (((1 as i32)) as u8);
        (*(req)).wfc_call_active = (*(ind_msg)).wfc_call_active;
        (*(req)).all_wfc_calls_held_valid = (*(ind_msg)).all_wfc_calls_held_valid;
        (*(req)).all_wfc_calls_held = (*(ind_msg)).all_wfc_calls_held;
        (*(req)).is_wfc_emergency_valid = (*(ind_msg)).is_wfc_emergency_valid;
        (*(req)).is_wfc_emergency = (*(ind_msg)).is_wfc_emergency;
        (*(req)).twt_ims_start_valid = (*(ind_msg)).twt_ims_start_valid;
        (*(req)).twt_ims_start = (*(ind_msg)).twt_ims_start;
        (*(req)).twt_ims_int_valid = (*(ind_msg)).twt_ims_int_valid;
        (*(req)).twt_ims_int = (*(ind_msg)).twt_ims_int;
        (*(req)).media_quality_valid = (*(ind_msg)).media_quality_valid;
        (*(req)).media_quality = (*(ind_msg)).media_quality;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: CNSS->FW: WFC_CALL_REQ: state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wfc_call_status_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: CNSS->FW: WFC_CALL_REQ: QMI Txn Init: Err %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: CNSS->FW: WFC_CALL_REQ: QMI Txn Init: Err %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (73 as i32), (((296 as i32)) as u64), (((((&raw mut (wlfw_wfc_call_status_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: CNSS->FW: WFC_CALL_REQ: QMI Send Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: CNSS->FW: WFC_CALL_REQ: QMI Send Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: FW->CNSS: WFC_CALL_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: FW->CNSS: WFC_CALL_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: FW->CNSS: WFC_CALL_RSP: Result: %d Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: FW->CNSS: WFC_CALL_RSP: Result: %d Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3092
unsafe extern "C" fn icnss_wlfw_xo_trim_ind_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_priv);
    let mut ind_msg: *const wlfw_xo_trim_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlfw_xo_trim_ind_msg_v01);
    let mut trim_value: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        r#priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
        ind_msg = ((data) as *const wlfw_xo_trim_ind_msg_v01);
        if (!(!(txn).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Spurious XO_TRIM indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Spurious XO_TRIM indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received XO_TRIM with trim val: %d\n\0".as_ptr()) as *const u8), (((*(ind_msg)).trim_val) as i32));
        }
        trim_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(trim_value).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            break '__lbl_out;
        }
        (*(trim_value)) = (*(ind_msg)).trim_val;
    } // label: out
    icnss_driver_event_post(r#priv, (((18 as i32)) as u32), (0 as u32), ((trim_value) as *mut core::ffi::c_void));
}

// source line 3121
unsafe extern "C" fn icnss_ims_wfc_call_twt_cfg_send_sync(mut r#priv: *mut icnss_priv, mut ind_msg: *const wlfw_wfc_call_twt_config_ind_msg_v01) -> i32 {
    let mut req: *mut ims_private_service_wfc_call_twt_config_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_twt_config_req_msg_v01);
    let mut resp: *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Drop FW WFC indication as IMS QMI not connected\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Drop FW WFC indication as IMS QMI not connected\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ims_private_service_wfc_call_twt_config_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ims_private_service_wfc_call_twt_config_rsp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).twt_sta_start_valid = (*(ind_msg)).twt_sta_start_valid;
        (*(req)).twt_sta_start = (*(ind_msg)).twt_sta_start;
        (*(req)).twt_sta_int_valid = (*(ind_msg)).twt_sta_int_valid;
        (*(req)).twt_sta_int = (*(ind_msg)).twt_sta_int;
        (*(req)).twt_sta_upo_valid = (*(ind_msg)).twt_sta_upo_valid;
        (*(req)).twt_sta_upo = (*(ind_msg)).twt_sta_upo;
        (*(req)).twt_sta_sp_valid = (*(ind_msg)).twt_sta_sp_valid;
        (*(req)).twt_sta_sp = (*(ind_msg)).twt_sta_sp;
        (*(req)).twt_sta_dl_valid = (*(req)).twt_sta_dl_valid;
        (*(req)).twt_sta_dl = (*(req)).twt_sta_dl;
        (*(req)).twt_sta_config_changed_valid = (*(ind_msg)).twt_sta_config_changed_valid;
        (*(req)).twt_sta_config_changed = (*(ind_msg)).twt_sta_config_changed;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: CNSS->IMS: TWT_CFG_REQ: state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        ret = qmi_txn_init((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (ims_private_service_wfc_call_twt_config_rsp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: CNSS->IMS: TWT_CFG_REQ: QMI Txn Init Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: CNSS->IMS: TWT_CFG_REQ: QMI Txn Init Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (65 as i32), (((35 as i32)) as u64), (((((&raw mut (ims_private_service_wfc_call_twt_config_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: CNSS->IMS: TWT_CFG_REQ: QMI Send Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: CNSS->IMS: TWT_CFG_REQ: QMI Send Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: IMS->CNSS: TWT_CFG_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: IMS->CNSS: TWT_CFG_RSP: QMI Wait Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: IMS->CNSS: TWT_CFG_RSP: Result: %d Err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: IMS->CNSS: TWT_CFG_RSP: Result: %d Err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_process_twt_cfg_ind_event(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ind_msg: *mut wlfw_wfc_call_twt_config_ind_msg_v01 = ((data) as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    ret = icnss_ims_wfc_call_twt_cfg_send_sync(r#priv, ((ind_msg) as *const wlfw_wfc_call_twt_config_ind_msg_v01));
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 3213
unsafe extern "C" fn icnss_wlfw_process_twt_cfg_ind(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const wlfw_wfc_call_twt_config_ind_msg_v01 = ((data) as *const wlfw_wfc_call_twt_config_ind_msg_v01);
    let mut event_data: *mut wlfw_wfc_call_twt_config_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: FW->CNSS: TWT_CFG_IND: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: FW->CNSS: TWT_CFG_IND: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    if (!(!(ind_msg).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: FW->CNSS: TWT_CFG_IND: Invalid indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: FW->CNSS: TWT_CFG_IND: Invalid indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: FW->CNSS: TWT_CFG_IND: %x %llx, %x %x, %x %x, %x %x, %x %x, %x %x\n\0".as_ptr()) as *const u8), (((*(ind_msg)).twt_sta_start_valid) as i32), (*(ind_msg)).twt_sta_start, (((*(ind_msg)).twt_sta_int_valid) as i32), (((*(ind_msg)).twt_sta_int) as i32), (((*(ind_msg)).twt_sta_upo_valid) as i32), (((*(ind_msg)).twt_sta_upo) as i32), (((*(ind_msg)).twt_sta_sp_valid) as i32), (((*(ind_msg)).twt_sta_sp) as i32), (((*(ind_msg)).twt_sta_dl_valid) as i32), (((*(ind_msg)).twt_sta_dl) as i32), (((*(ind_msg)).twt_sta_config_changed_valid) as i32), (((*(ind_msg)).twt_sta_config_changed) as i32));
    }
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (40u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (40u64), (3264 as u32));
}
_res } }) as *mut wlfw_wfc_call_twt_config_ind_msg_v01);
    if (!(!(event_data).is_null())) {
        return;
    }
    icnss_driver_event_post(r#priv, (((15 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
}

// source line 3359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_connect_to_fw_server(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut event_data: *mut icnss_event_server_arrive_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_server_arrive_data);
    let mut qmi: *mut qmi_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_handle);
    let mut sq: sockaddr_qrtr = core::mem::zeroed::<sockaddr_qrtr>();
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        event_data = ((data) as *mut icnss_event_server_arrive_data);
        qmi = (((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle);
        sq = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
        ret = (0 as i32);
        if (!(!(r#priv).is_null())) {
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        (sq).sq_family = (((42 as i32)) as u16);
        (sq).sq_node = (*(event_data)).node;
        (sq).sq_port = (*(event_data)).port;
        ret = cnss_kernel_connect((*(qmi)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to connect to remote service port\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to connect to remote service port\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            break '__lbl_out;
        }
        {
            { {
}
_printk(((b"%sicnss2_qmi: QMI Server Connected: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Server Connected: state: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        kfree(((data) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((data) as *const core::ffi::c_void));
    {
        {
            {
                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (3387 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (3387 as i32));
            }
            {
                __kabi_asm_icnss2_qmi_65();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    return ret;
    0 as i32
}

// source line 3391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_clear_server(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(r#priv).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"%sicnss2_qmi: QMI Service Disconnected: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
        ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Service Disconnected: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
    }
    clear_bit((0 as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    icnss_unregister_fw_service(r#priv);
    clear_bit((((20 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    ret = icnss_register_fw_service(r#priv);
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: WLFW server registration failed\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: WLFW server registration failed\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        {
            {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (3408 as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (3408 as i32));
                }
                {
                    __kabi_asm_icnss2_qmi_66();
                    {
                        {
                        }
                        core::hint::unreachable_unchecked();
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3414
unsafe extern "C" fn wlfw_new_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut event_data: *mut icnss_event_server_arrive_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_server_arrive_data);
    if ((!(r#priv).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: WLFW server delete in progress, Ignore server arrive: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: WLFW server delete in progress, Ignore server arrive: 0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: WLFW server arrive: node %u port %u\n\0".as_ptr()) as *const u8), (*(service)).node, (*(service)).port);
    }
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut icnss_event_server_arrive_data);
    if ((event_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_event_server_arrive_data))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(event_data)).node = (*(service)).node;
    (*(event_data)).port = (*(service)).port;
    icnss_driver_event_post(r#priv, (0 as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 3443
unsafe extern "C" fn wlfw_del_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((632 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    if ((!(r#priv).is_null()) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: WLFW server delete / icnss remove in progress, Ignore server delete:  0x%lx\n\0".as_ptr()) as *const u8), ((b"\x016\0".as_ptr()) as *mut u8), (*(r#priv)).state) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: WLFW server delete / icnss remove in progress, Ignore server delete:  0x%lx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(r#priv)).state);
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: WLFW server delete\n\0".as_ptr()) as *const u8));
    }
    if !(r#priv).is_null() {
        set_bit((((20 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        set_bit((((13 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
        icnss_ignore_fw_timeout(((1 as i32)) != 0);
    }
    icnss_driver_event_post(r#priv, (((1 as i32)) as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 3471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_register_fw_service(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = qmi_handle_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((6182 as i32)) as u64), (((((&raw mut (wlfw_qmi_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (wlfw_msg_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    if (((((((((*(r#priv)).device_id) == ((((26448 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((25680 as i32)) as u64))))) {
        ret = qmi_add_lookup((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((69 as i32)) as u32), (((1 as i32)) as u32), (((3 as i32)) as u32));
    } else {
        ret = qmi_add_lookup((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((69 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    }
    return ret;
}

// source line 3495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_unregister_fw_service(mut r#priv: *mut icnss_priv) {
    set_bit((((20 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    qmi_handle_release((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle));
}

// source line 3501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_send_wlan_enable_to_fw(mut r#priv: *mut icnss_priv, mut config: *mut icnss_wlan_enable_cfg, mut mode: u32, mut host_version: *const u8) -> i32 {
    let mut req: *mut wlfw_wlan_cfg_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_cfg_req_msg_v01);
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        '__lbl_skip: {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Mode: %d, config: %pK, host_version: %s\n\0".as_ptr()) as *const u8), mode, config, host_version);
            }
            if ((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((5 as i32)) as u32))))) {
                break '__lbl_skip;
            }
            if (((!(!(config).is_null()))) || ((!(!(host_version).is_null())))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: Invalid cfg pointer, config: %pK, host_version: %pK\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), config, host_version) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Invalid cfg pointer, config: %pK, host_version: %pK\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), config, host_version);
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((3396u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((3396u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_cfg_req_msg_v01);
            if (!(!(req).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(req)).host_version_valid = (((1 as i32)) as u8);
            sized_strscpy((((&raw mut (*(req)).host_version)) as *mut u8), host_version, (((17 as i32)) as u64));
            (*(req)).tgt_cfg_valid = (((1 as i32)) as u8);
            if (((*(config)).num_ce_tgt_cfg) > ((((12 as i32)) as u32))) {
                (*(req)).tgt_cfg_len = (((12 as i32)) as u32);
            } else {
                (*(req)).tgt_cfg_len = (*(config)).num_ce_tgt_cfg;
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).tgt_cfg_len))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_num = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).pipe_num;
                    ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_dir = ((((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).pipe_dir) as i32);
                    ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).nentries = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).nentries;
                    ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).nbytes_max = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).nbytes_max;
                    ((*((((&raw mut (*(req)).tgt_cfg)) as *mut wlfw_ce_tgt_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).flags = ((*((*(config)).ce_tgt_cfg).wrapping_offset((i) as isize))).flags;
                }
            }
            (*(req)).svc_cfg_valid = (((1 as i32)) as u8);
            if (((*(config)).num_ce_svc_pipe_cfg) > ((((24 as i32)) as u32))) {
                (*(req)).svc_cfg_len = (((24 as i32)) as u32);
            } else {
                (*(req)).svc_cfg_len = (*(config)).num_ce_svc_pipe_cfg;
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(req)).svc_cfg_len))) { break '__kf_loop_2; }
                    ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).service_id = ((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).service_id;
                    ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_dir = ((((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).pipe_dir) as i32);
                    ((*((((&raw mut (*(req)).svc_cfg)) as *mut wlfw_ce_svc_pipe_cfg_s_v01)).wrapping_offset((i) as isize))).pipe_num = ((*((*(config)).ce_svc_cfg).wrapping_offset((i) as isize))).pipe_num;
                }
            }
            if (((*(r#priv)).device_id) == ((((26448 as i32)) as u64))) {
                (*(req)).shadow_reg_v2_valid = (((1 as i32)) as u8);
                if (((*(config)).num_shadow_reg_v2_cfg) > ((((36 as i32)) as u32))) {
                    (*(req)).shadow_reg_v2_len = (((36 as i32)) as u32);
                } else {
                    (*(req)).shadow_reg_v2_len = (*(config)).num_shadow_reg_v2_cfg;
                }
                memcpy((((((&raw mut (*(req)).shadow_reg_v2)) as *mut wlfw_shadow_reg_v2_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_v2_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_v2_len) as u64))));
            } else {
                if (((*(r#priv)).device_id) == ((((43981 as i32)) as u64))) {
                    (*(req)).shadow_reg_valid = (((1 as i32)) as u8);
                    if (((*(config)).num_shadow_reg_cfg) > ((((24 as i32)) as u32))) {
                        (*(req)).shadow_reg_len = (((24 as i32)) as u32);
                    } else {
                        (*(req)).shadow_reg_len = (*(config)).num_shadow_reg_cfg;
                    }
                    memcpy((((((&raw mut (*(req)).shadow_reg)) as *mut wlfw_shadow_reg_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_len) as u64))));
                } else {
                    if (((((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
                        (*(req)).shadow_reg_v3_valid = (((1 as i32)) as u8);
                        if (((*(config)).num_shadow_reg_v3_cfg) > ((((38 as i32)) as u32))) {
                            (*(req)).shadow_reg_v3_len = (((38 as i32)) as u32);
                        } else {
                            (*(req)).shadow_reg_v3_len = (*(config)).num_shadow_reg_v3_cfg;
                        }
                        memcpy((((((&raw mut (*(req)).shadow_reg_v3)) as *mut wlfw_shadow_reg_v3_cfg_s_v01)) as *mut core::ffi::c_void), (((*(config)).shadow_reg_v3_cfg) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((*(req)).shadow_reg_v3_len) as u64))));
                    }
                }
            }
            if (((((*(r#priv)).device_id) == ((((25680 as i32)) as u64)))) && (((((*(r#priv)).fw_caps) & ((16 as u64)))) != 0)) {
                (*(req)).ce_cmn_reg_valid = (((1 as i32)) as u8);
                if (((*(config)).num_ce_cmn_reg_config) > ((((100 as i32)) as u32))) {
                    (*(req)).ce_cmn_reg_len = (((100 as i32)) as u32);
                } else {
                    (*(req)).ce_cmn_reg_len = (*(config)).num_ce_cmn_reg_config;
                }
                memcpy((((((&raw mut (*(req)).ce_cmn_reg)) as *mut wlfw_ce_cmn_register_config_v01)) as *mut core::ffi::c_void), (((*(config)).ce_cmn_reg_cfg) as *const core::ffi::c_void), (((12u64)).wrapping_mul((((*(req)).ce_cmn_reg_len) as u64))));
            }
            ret = wlfw_wlan_cfg_send_sync_msg(r#priv, req);
            kfree(((req) as *const core::ffi::c_void));
            if (ret) != 0 {
                break '__lbl_out;
            }
        } // label: skip
        ret = wlfw_wlan_mode_send_sync_msg(r#priv, ((mode) as i32));
    } // label: out
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*(r#priv)).ctrl_params).quirks)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ret = (0 as i32);
    }
    return ret;
    0 as i32
}

// source line 3623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_send_wlan_disable_to_fw(mut r#priv: *mut icnss_priv) -> i32 {
    let mut mode: i32 = (4 as i32);
    return wlfw_wlan_mode_send_sync_msg(r#priv, mode);
}

// source line 3631
#[inline(always)]
unsafe extern "C" fn icnss_get_host_build_type() -> u32 {
    return (((1 as i32)) as u32);
}

// source line 3642
unsafe extern "C" fn icnss_wlfw_host_cap_parse_mlo(mut r#priv: *mut icnss_priv, mut req: *mut wlfw_host_cap_req_msg_v01) {
    if (((((*(r#priv)).device_id) == ((((30544 as i32)) as u64)))) || ((((*(r#priv)).device_id) == ((((34640 as i32)) as u64))))) {
        (*(req)).mlo_capable_valid = (((1 as i32)) as u8);
        (*(req)).mlo_capable = (((1 as i32)) as u8);
        (*(req)).mlo_chip_id_valid = (((1 as i32)) as u8);
        (*(req)).mlo_chip_id = (0 as u16);
        (*(req)).mlo_group_id_valid = (((1 as i32)) as u8);
        (*(req)).mlo_group_id = (0 as u8);
        (*(req)).max_mlo_peer_valid = (((1 as i32)) as u8);
        (*(req)).max_mlo_peer = (((32 as i32)) as u16);
        (*(req)).mlo_num_chips_valid = (((1 as i32)) as u8);
        (*(req)).mlo_num_chips = (((1 as i32)) as u8);
        (*(req)).mlo_chip_info_valid = (((1 as i32)) as u8);
        ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).chip_id = (0 as u8);
        ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).num_local_links = (((1 as i32)) as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).hw_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
        (*((((&raw mut ((*((((&raw mut (*(req)).mlo_chip_info)) as *mut mlo_chip_info_s_v01)).wrapping_offset(((0 as i32)) as isize))).valid_mlo_link_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
    }
}

// source line 3668
unsafe extern "C" fn icnss_populate_gpio_config(mut r#priv: *mut icnss_priv, mut req: *mut wlfw_host_cap_req_msg_v01, mut gpio_info_type: i32, mut cfg_arr: *mut u32) {
    if ((*(cfg_arr).wrapping_offset(((14 as i32)) as isize))) != 0 {
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_num = (*(cfg_arr).wrapping_offset(((0 as i32)) as isize));
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_name = (*(cfg_arr).wrapping_offset(((1 as i32)) as isize));
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).pmic_index = (*(cfg_arr).wrapping_offset(((2 as i32)) as isize));
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_type = (((*(cfg_arr).wrapping_offset(((3 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).output_value = (((*(cfg_arr).wrapping_offset(((4 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).func = (((*(cfg_arr).wrapping_offset(((5 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).direction = (((*(cfg_arr).wrapping_offset(((6 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).drive_strength = (((*(cfg_arr).wrapping_offset(((7 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).bias = (((*(cfg_arr).wrapping_offset(((8 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).is_clk = (((*(cfg_arr).wrapping_offset(((9 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).is_wake = (((*(cfg_arr).wrapping_offset(((10 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).intrpt_trigger_type = (((*(cfg_arr).wrapping_offset(((11 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).priority = (((*(cfg_arr).wrapping_offset(((12 as i32)) as isize))) as u8);
        ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_bitreserved = (*(cfg_arr).wrapping_offset(((13 as i32)) as isize));
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: GPIO_NUM: %d, GPIO_NAME: %s, PMIC_INDEX: %d, GPIO_TYPE: %s\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_num, icnss_gpio_name_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_name) as i32)), ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).pmic_index, icnss_gpio_type_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_type) as i32)));
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: OUTPUT_VALUE: %s, FUNC_SELECT: %d, GPIO_DIRECTION: %s, DRIVE_STRENGTH: %d\n\0".as_ptr()) as *const u8), icnss_gpio_output_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).output_value) as i32)), ((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).func) as i32), icnss_gpio_direction_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).direction) as i32)), ((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).drive_strength) as i32));
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: BIAS_TYPE: %s, IS_CLK: %d, IS_WAKE: %d, INTRPT_TRIGGER_TYPE: %s\n\0".as_ptr()) as *const u8), icnss_gpio_bias_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).bias) as i32)), ((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).is_clk) as i32), ((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).is_wake) as i32), icnss_gpio_intr_trigger_str(((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).intrpt_trigger_type) as i32)));
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: PRIORITY: %d, GPIO_BITRESERVED: %d, GPIO_ARRAY_VALID: %d, GPIO_OWNER: %d\n\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).priority) as i32), ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_bitreserved, (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((gpio_info_type) as isize))) as *mut u32)).wrapping_offset(((14 as i32)) as isize)), (*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((gpio_info_type) as isize))) as *mut u32)).wrapping_offset(((15 as i32)) as isize)));
        }
        if ((*(cfg_arr).wrapping_offset(((0 as i32)) as isize))) != 0 {
            (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)) = (*(cfg_arr).wrapping_offset(((0 as i32)) as isize));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: GPIO_NUM: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)));
            }
        } else {
            (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)) = (((65535 as i32)) as u32);
        }
    } else {
        if ((*(cfg_arr).wrapping_offset(((0 as i32)) as isize))) != 0 {
            (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)) = (*(cfg_arr).wrapping_offset(((0 as i32)) as isize));
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: GPIO_NUM: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)));
            }
        } else {
            (*((((&raw mut (*(req)).gpio_info)) as *mut u32)).wrapping_offset((gpio_info_type) as isize)) = (((65535 as i32)) as u32);
            ((*((((&raw mut (*(req)).gpio_config)) as *mut wlfw_gpio_config_v01)).wrapping_offset((gpio_info_type) as isize))).gpio_num = (((65535 as i32)) as u32);
        }
    }
}

// source line 3728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_host_cap_send_sync(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: *mut wlfw_host_cap_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_host_cap_req_msg_v01);
    let mut resp: *mut wlfw_host_cap_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_host_cap_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ddr_type: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut iova_start: u64 = 0 as u64;
    let mut iova_size: u64 = 0 as u64;
    let mut iova_ipa_start: u64 = 0 as u64;
    let mut iova_ipa_size: u64 = 0 as u64;
    let mut feature_list: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        i = (0 as i32);
        iova_start = (0 as u64);
        iova_size = (0 as u64);
        iova_ipa_start = (0 as u64);
        iova_ipa_size = (0 as u64);
        feature_list = (0 as u64);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending host capability message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((1040u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((1040u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_host_cap_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_host_cap_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).num_clients_valid = (((1 as i32)) as u8);
        (*(req)).num_clients = (((1 as i32)) as u32);
        (*(req)).bdf_support_valid = (((1 as i32)) as u8);
        (*(req)).bdf_support = (((1 as i32)) as u8);
        (*(req)).cal_done_valid = (((1 as i32)) as u8);
        (*(req)).cal_done = (*(r#priv)).cal_done;
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Calibration done is %d\n\0".as_ptr()) as *const u8), (((*(r#priv)).cal_done) as i32));
        }
        if ((((((((*(r#priv)).smmu_s1_enable) as i32)) != 0) && ((!((icnss_get_iova(r#priv, (((&raw mut (iova_start))) as *mut u64), (((&raw mut (iova_size))) as *mut u64))) != 0))))) && ((!((icnss_get_iova_ipa(r#priv, (((&raw mut (iova_ipa_start))) as *mut u64), (((&raw mut (iova_ipa_size))) as *mut u64))) != 0)))) {
            (*(req)).ddr_range_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((0 as i32)) as isize))).start = iova_start;
            ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((0 as i32)) as isize))).size = ((iova_size).wrapping_add(iova_ipa_size));
            ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((1 as i32)) as isize))).start = (*(r#priv)).msa_pa;
            ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((1 as i32)) as isize))).size = (((*(r#priv)).msa_mem_size) as u64);
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending iova starting 0x%llx with size 0x%llx\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((0 as i32)) as isize))).start, ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((0 as i32)) as isize))).size);
            }
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending msa starting 0x%llx with size 0x%llx\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((1 as i32)) as isize))).start, ((*((((&raw mut (*(req)).ddr_range)) as *mut wlfw_host_ddr_range_s_v01)).wrapping_offset(((1 as i32)) as isize))).size);
            }
        }
        (*(req)).host_build_type_valid = (((1 as i32)) as u8);
        (*(req)).host_build_type = ((icnss_get_host_build_type()) as i32);
        icnss_wlfw_host_cap_parse_mlo(r#priv, req);
        ret = icnss_get_feature_list(r#priv, (((&raw mut (feature_list))) as *mut u64));
        if (!((ret) != 0)) {
            (*(req)).feature_list_valid = (((1 as i32)) as u8);
            (*(req)).feature_list = feature_list;
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending feature list 0x%llx\n\0".as_ptr()) as *const u8), (*(req)).feature_list);
            }
        }
        if (((*(r#priv)).wlan_en_delay_ms) >= ((((100 as i32)) as u32))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Setting WLAN_EN delay: %d ms\n\0".as_ptr()) as *const u8), (*(r#priv)).wlan_en_delay_ms);
            }
            (*(req)).wlan_enable_delay_valid = (((1 as i32)) as u8);
            (*(req)).wlan_enable_delay = (*(r#priv)).wlan_en_delay_ms;
        }
        ddr_type = (((*(r#priv)).ddr_type) as i32);
        if ((ddr_type) > ((0 as i32))) {
            {
                (0 as i32);
                ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: DDR Type: %d\n\0".as_ptr()) as *const u8), ddr_type);
            }
            (*(req)).ddr_type_valid = (((1 as i32)) as u8);
            (*(req)).ddr_type = ((ddr_type) as u32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                if ((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((14 as i32)) as isize))) != 0 {
                    if ((*((((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32)).wrapping_offset(((15 as i32)) as isize))) != 0 {
                        icnss_populate_gpio_config(r#priv, req, i, (((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32));
                    }
                    (*(req)).gpio_config_valid = (((1 as i32)) as u8);
                    (*(req)).gpio_config_len = (((6 as i32)) as u32);
                } else {
                    icnss_populate_gpio_config(r#priv, req, i, (((((((&raw mut (*(r#priv)).gpio_config_arr)) as *mut [u32; 16])).wrapping_offset((i) as isize))) as *mut u32));
                }
            }
        }
        (*(req)).gpio_info_valid = (((1 as i32)) as u8);
        (*(req)).gpio_info_len = (((6 as i32)) as u32);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_host_cap_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (52 as i32), (((1017 as i32)) as u64), (((((&raw mut (wlfw_host_cap_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for response of host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for response of host capability request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Host capability request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Host capability request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
        if (!(ignore_fw_timeout)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (3857 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (3857 as i32));
            }
            {
                __kabi_asm_icnss2_qmi_67();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_get_info_send_sync(mut plat_priv: *mut icnss_priv, mut r#type: i32, mut cmd: *mut core::ffi::c_void, mut cmd_len: i32) -> i32 {
    let mut req: *mut wlfw_get_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_get_info_req_msg_v01);
    let mut resp: *mut wlfw_get_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_get_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        ret = (0 as i32);
        if ((cmd_len) > ((6144 as i32))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(plat_priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(plat_priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((6152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((6152u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_get_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_get_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).r#type = ((r#type) as u8);
        (*(req)).data_len = ((cmd_len) as u32);
        memcpy((((((&raw mut (*(req)).data)) as *mut u8)) as *mut core::ffi::c_void), ((cmd) as *const core::ffi::c_void), (((*(req)).data_len) as u64));
        ret = qmi_txn_init((((&raw mut (*(plat_priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_get_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for get info request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for get info request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(plat_priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (74 as i32), (((6153 as i32)) as u64), (((((&raw mut (wlfw_get_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send get info request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send get info request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3922
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_subsys_restart_level_msg(mut penv: *mut icnss_priv, mut restart_level: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_subsys_restart_level_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_subsys_restart_level_req_msg_v01);
    let mut resp: *mut wlfw_subsys_restart_level_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_subsys_restart_level_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(penv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(penv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(penv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending subsystem restart level: 0x%x\n\0".as_ptr()) as *const u8), ((restart_level) as i32));
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_subsys_restart_level_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_subsys_restart_level_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).restart_level_type_valid = (((1 as i32)) as u8);
        (*(req)).restart_level_type = restart_level;
        { let __lp = ((&raw mut ((*(penv)).stats).restart_level_req)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        ret = qmi_txn_init((((&raw mut (*(penv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_subsys_restart_level_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for subsystem restart level, resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for subsystem restart level, resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(penv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (85 as i32), (((4 as i32)) as u64), (((((&raw mut (wlfw_subsys_restart_level_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send subsystem restart level %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send subsystem restart level %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(penv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Subsystem restart level timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Subsystem restart level timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: Subsystem restart level request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Subsystem restart level request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        { let __lp = ((&raw mut ((*(penv)).stats).restart_level_resp)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    { let __lp = ((&raw mut ((*(penv)).stats).restart_level_err)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ret;
    0 as i32
}

// source line 3996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_send_vbatt_update(mut r#priv: *mut icnss_priv, mut voltage_uv: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_vbatt_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_vbatt_req_msg_v01);
    let mut resp: *mut wlfw_vbatt_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_vbatt_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(r#priv)).state)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending Vbatt message, state: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_vbatt_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_vbatt_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).voltage_uv = voltage_uv;
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_vbatt_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for Vbatt message resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for Vbatt message resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (50 as i32), (((11 as i32)) as u64), (((((&raw mut (wlfw_vbatt_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send Vbatt message req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send Vbatt message req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: VBATT message resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: VBATT message resp wait failed with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: QMI Vbatt message request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI Vbatt message request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((resp) as *const core::ffi::c_void));
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlfw_wlan_hw_init_cfg_msg(mut penv: *mut icnss_priv, mut r#type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut wlfw_wlan_hw_init_cfg_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_hw_init_cfg_req_msg_v01);
    let mut resp: *mut wlfw_wlan_hw_init_cfg_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_wlan_hw_init_cfg_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(penv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending hw init cfg, rf_subtype: 0x%x\n\0".as_ptr()) as *const u8), r#type);
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_wlan_hw_init_cfg_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_wlan_hw_init_cfg_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).rf_subtype_valid = (((1 as i32)) as u8);
        (*(req)).rf_subtype = r#type;
        ret = qmi_txn_init((((&raw mut (*(penv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_wlan_hw_init_cfg_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for hw init cfg, resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for hw init cfg, resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(penv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (88 as i32), (((7 as i32)) as u64), (((((&raw mut (wlfw_wlan_hw_init_cfg_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send hw init cfg %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send hw init cfg %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(penv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: HW init cfg timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: HW init cfg timed out with ret %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        } else {
            if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
                {
                    { {
}
_printk(((b"%sicnss2_qmi: HW init cfg request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                    ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: HW init cfg request rejected,result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
                }
                ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
                break '__lbl_out;
            }
        }
        kfree(((resp) as *const core::ffi::c_void));
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_xo_trim_result_send_sync(mut r#priv: *mut icnss_priv, mut result: i32) -> i32 {
    let mut r#type: i32 = (if (result) != 0 { (2 as i32) } else { (1 as i32) });
    return icnss_wlfw_misc_req_send_sync(r#priv, r#type);
}

// source line 4147
unsafe extern "C" fn ims_subscribe_for_indication_send_async(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut req: *mut ims_private_service_subscribe_for_indications_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_subscribe_for_indications_req_msg_v01);
    let mut txn: *mut qmi_txn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmi_txn);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        if (!(!(r#priv).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending ASYNC ims subscribe for indication\n\0".as_ptr()) as *const u8));
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ims_private_service_subscribe_for_indications_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(req)).wfc_call_status_valid = (((1 as i32)) as u8);
        (*(req)).wfc_call_status = (((1 as i32)) as u8);
        txn = (((&raw mut (*(r#priv)).ims_async_txn)) as *mut qmi_txn);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), txn, (core::ptr::null_mut::<core::ffi::c_void>() as *const qmi_elem_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to init txn for ims subscribe for indication resp %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to init txn for ims subscribe for indication resp %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), txn, (62 as i32), (((8 as i32)) as u64), (((((&raw mut (ims_private_service_subscribe_ind_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel(txn);
            {
                { {
}
_printk(((b"%sicnss2_qmi: Fail to send ims subscribe for indication req %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to send ims subscribe for indication req %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    kfree(((req) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4193
unsafe extern "C" fn ims_subscribe_for_indication_resp_cb(mut qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut resp: *const ims_private_service_subscribe_for_indications_rsp_msg_v01 = ((data) as *const ims_private_service_subscribe_for_indications_rsp_msg_v01);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Received IMS subscribe indication response\n\0".as_ptr()) as *const u8));
    }
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: spurious response\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: spurious response\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: IMS subscribe for indication request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: IMS subscribe for indication request rejected, result:%d error:%d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
        }
        (*(txn)).result = (((((*(resp)).resp).result) as i32)).wrapping_neg();
    }
}

// source line 4216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_process_wfc_call_ind_event(mut r#priv: *mut icnss_priv, mut data: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ind_msg: *mut ims_private_service_wfc_call_status_ind_msg_v01 = ((data) as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    ret = icnss_wlfw_wfc_call_status_send_sync(r#priv, ((ind_msg) as *const ims_private_service_wfc_call_status_ind_msg_v01));
    kfree(((data) as *const core::ffi::c_void));
    return ret;
}

// source line 4228
unsafe extern "C" fn icnss_ims_process_wfc_call_ind_cb(mut ims_qmi: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut txn: *mut qmi_txn, mut data: *const core::ffi::c_void) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((ims_qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut ind_msg: *const ims_private_service_wfc_call_status_ind_msg_v01 = ((data) as *const ims_private_service_wfc_call_status_ind_msg_v01);
    let mut event_data: *mut ims_private_service_wfc_call_status_ind_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    if (!(!(txn).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: IMS->CNSS: WFC_CALL_IND: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: IMS->CNSS: WFC_CALL_IND: Spurious indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    if (!(!(ind_msg).is_null())) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: IMS->CNSS: WFC_CALL_IND: Invalid indication\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: IMS->CNSS: WFC_CALL_IND: Invalid indication\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: IMS->CNSS: WFC_CALL_IND: %x, %x %x, %x %x, %x %llx, %x %x, %x %x\n\0".as_ptr()) as *const u8), (((*(ind_msg)).wfc_call_active) as i32), (((*(ind_msg)).all_wfc_calls_held_valid) as i32), (((*(ind_msg)).all_wfc_calls_held) as i32), (((*(ind_msg)).is_wfc_emergency_valid) as i32), (((*(ind_msg)).is_wfc_emergency) as i32), (((*(ind_msg)).twt_ims_start_valid) as i32), (*(ind_msg)).twt_ims_start, (((*(ind_msg)).twt_ims_int_valid) as i32), (((*(ind_msg)).twt_ims_int) as i32), (((*(ind_msg)).media_quality_valid) as i32), (*(ind_msg)).media_quality);
    }
    event_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (32u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((ind_msg) as *const core::ffi::c_void), (32u64), (3264 as u32));
}
_res } }) as *mut ims_private_service_wfc_call_status_ind_msg_v01);
    if (!(!(event_data).is_null())) {
        return;
    }
    icnss_driver_event_post(r#priv, (((14 as i32)) as u32), (0 as u32), ((event_data) as *mut core::ffi::c_void));
}

// source line 4284
unsafe extern "C" fn ims_new_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) -> i32 {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    let mut sq: sockaddr_qrtr = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
    let mut ret: i32 = (0 as i32);
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: IMS server arrive: node %u port %u\n\0".as_ptr()) as *const u8), (*(service)).node, (*(service)).port);
    }
    (sq).sq_family = (((42 as i32)) as u16);
    (sq).sq_node = (*(service)).node;
    (sq).sq_port = (*(service)).port;
    ret = cnss_kernel_connect((*(qmi)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
    if ((ret) < ((0 as i32))) {
        {
            { {
}
_printk(((b"%sicnss2_qmi: Fail to connect to remote service port\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
            ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Fail to connect to remote service port\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ret;
    }
    set_bit((((19 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: IMS Server Connected: 0x%lx\n\0".as_ptr()) as *const u8), (*(r#priv)).state);
    }
    ret = ims_subscribe_for_indication_send_async(r#priv);
    return ret;
}

// source line 4312
unsafe extern "C" fn ims_del_server(mut qmi: *mut qmi_handle, mut service: *mut qmi_service) {
    let mut r#priv: *mut icnss_priv = { {
}
(((((((qmi) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut icnss_priv) };
    {
        (0 as i32);
        ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: IMS server exit\n\0".as_ptr()) as *const u8));
    }
    clear_bit((((19 as i32)) as i64), (((((&raw mut (*(r#priv)).state)) as *mut u64)) as *mut u64));
}

// source line 4328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_register_ims_service(mut r#priv: *mut icnss_priv) -> i32 {
    let mut ret: i32 = qmi_handle_init((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), (((8192 as i32)) as u64), (((((&raw mut (ims_qmi_ops))) as *mut qmi_ops)) as *const qmi_ops), (((((&raw mut (qmi_ims_msg_handlers))) as *mut qmi_msg_handler)) as *const qmi_msg_handler));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ret = qmi_add_lookup((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle), (((77 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
    return ret;
}

// source line 4343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_unregister_ims_service(mut r#priv: *mut icnss_priv) {
    qmi_handle_release((((&raw mut (*(r#priv)).ims_qmi)) as *mut qmi_handle));
}

// source line 4348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_set_feature_list(mut r#priv: *mut icnss_priv, mut feature: i32) -> i32 {
    if core::hint::unlikely((((!(!(r#priv).is_null()))) || (((feature) >= ((64 as i32)))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(r#priv)).feature_list)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << ((feature) as u32))) as u64))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 4358
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_get_feature_list(mut r#priv: *mut icnss_priv, mut feature_list: *mut u64) -> i32 {
    if core::hint::unlikely((!(!(r#priv).is_null()))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(feature_list)) = (*(r#priv)).feature_list;
    return (0 as i32);
}

// source line 4368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_load_phy_ucode(mut r#priv: *mut icnss_priv) -> i32 {
    let mut phy_ucode_mem: *mut icnss_fw_mem = (((&raw mut (*(r#priv)).phy_ucode_mem)) as *mut icnss_fw_mem);
    let mut filename: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(phy_ucode_mem)).va).is_null()))) && ((!(((*(phy_ucode_mem)).size) != 0)))) {
        icnss_add_fw_prefix_name(r#priv, (((&raw mut (filename))) as *mut u8), ((b"phy_ucode.elf\0".as_ptr()) as *mut u8));
        ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8), (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to load M3 image: %s\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to load M3 image: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
            }
            return ret;
        }
        (*(phy_ucode_mem)).va = dma_alloc_coherent((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(phy_ucode_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(phy_ucode_mem)).va).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to allocate memory for M3, size: 0x%zx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(fw_entry)).size) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to allocate memory for M3, size: 0x%zx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            }
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(phy_ucode_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(phy_ucode_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 4402
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_phy_ucode_dnld_send_sync(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: *mut wlfw_m3_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_info_req_msg_v01);
    let mut resp: *mut wlfw_m3_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_m3_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut phy_ucode_mem: *mut icnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        phy_ucode_mem = (((&raw mut (*(r#priv)).phy_ucode_mem)) as *mut icnss_fw_mem);
        ret = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending Phy ucode information message, state\0".as_ptr()) as *const u8));
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_m3_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_m3_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(phy_ucode_mem)).pa) != 0))) || ((!(((*(phy_ucode_mem)).size) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Memory for Phy ucode is not available\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Memory for Phy ucode is not available\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Phy ucode memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *const u8), (*(phy_ucode_mem)).va, (((&raw mut (*(phy_ucode_mem)).pa)) as *mut u64), (*(phy_ucode_mem)).size);
        }
        (*(req)).addr = ((*(r#priv)).phy_ucode_mem).pa;
        (*(req)).size = ((((*(r#priv)).phy_ucode_mem).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_m3_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (60 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_m3_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for response of Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for response of Phy ucode information request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Phy ucode information request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Phy ucode information request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
        if (!(ignore_fw_timeout)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (4472 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (4472 as i32));
            }
            {
                __kabi_asm_icnss2_qmi_68();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 4478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_load_aux(mut r#priv: *mut icnss_priv) -> i32 {
    let mut aux_mem: *mut icnss_fw_mem = (((&raw mut (*(r#priv)).aux_mem)) as *mut icnss_fw_mem);
    let mut filename: [u8; 45] = core::mem::zeroed::<[u8; 45]>();
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut ret: i32 = (0 as i32);
    if (((!(!((*(aux_mem)).va).is_null()))) && ((!(((*(aux_mem)).size) != 0)))) {
        icnss_add_fw_prefix_name(r#priv, (((&raw mut (filename))) as *mut u8), ((b"aux_ucode.elf\0".as_ptr()) as *mut u8));
        ret = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (filename))) as *mut u8)) as *const u8), (((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to load AUX image: %s\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to load AUX image: %s\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (filename))) as *mut u8));
            }
            return ret;
        }
        (*(aux_mem)).va = dma_alloc_coherent((((&raw mut (*((*(r#priv)).pdev)).dev)) as *mut device), (*(fw_entry)).size, (((&raw mut (*(aux_mem)).pa)) as *mut u64), (3264 as u32));
        if (!(!((*(aux_mem)).va).is_null())) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to allocate memory for AUX, size: 0x%zx\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (*(fw_entry)).size) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to allocate memory for AUX, size: 0x%zx\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(fw_entry)).size);
            }
            release_firmware(fw_entry);
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((*(aux_mem)).va, (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
        (*(aux_mem)).size = (*(fw_entry)).size;
        release_firmware(fw_entry);
    }
    return (0 as i32);
}

// source line 4512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn icnss_wlfw_aux_dnld_send_sync(mut r#priv: *mut icnss_priv) -> i32 {
    let mut req: *mut wlfw_aux_uc_info_req_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_aux_uc_info_req_msg_v01);
    let mut resp: *mut wlfw_aux_uc_info_resp_msg_v01 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlfw_aux_uc_info_resp_msg_v01);
    let mut txn: qmi_txn = core::mem::zeroed::<qmi_txn>();
    let mut aux_mem: *mut icnss_fw_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icnss_fw_mem);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_out: {
        aux_mem = (((&raw mut (*(r#priv)).aux_mem)) as *mut icnss_fw_mem);
        ret = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: Sending Aux file download message\0".as_ptr()) as *const u8));
        }
        req = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut wlfw_aux_uc_info_req_msg_v01);
        if (!(!(req).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        resp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut wlfw_aux_uc_info_resp_msg_v01);
        if (!(!(resp).is_null())) {
            kfree(((req) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        if (((!(((*(aux_mem)).pa) != 0))) || ((!(((*(aux_mem)).size) != 0)))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Memory for AUX is not available\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Memory for AUX is not available\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        {
            (0 as i32);
            ipc_log_string(icnss_ipc_log_context, ((b"icnss2_qmi: AUX memory, va: 0x%pK, pa: %pa, size: 0x%zx\n\0".as_ptr()) as *const u8), (*(aux_mem)).va, (((&raw mut (*(aux_mem)).pa)) as *mut u64), (*(aux_mem)).size);
        }
        (*(req)).addr = ((*(r#priv)).aux_mem).pa;
        (*(req)).size = ((((*(r#priv)).aux_mem).size) as u32);
        ret = qmi_txn_init((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (((&raw mut (txn))) as *mut qmi_txn), (((((&raw mut (wlfw_aux_uc_info_resp_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((resp) as *mut core::ffi::c_void));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to initialize txn for QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to initialize txn for QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = ((qmi_send_request((((&raw mut (*(r#priv)).qmi)) as *mut qmi_handle), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sockaddr_qrtr), (((&raw mut (txn))) as *mut qmi_txn), (90 as i32), (((18 as i32)) as u64), (((((&raw mut (wlfw_aux_uc_info_req_msg_v01_ei))) as *mut qmi_elem_info)) as *const qmi_elem_info), ((req) as *const core::ffi::c_void))) as i32);
        if ((ret) < ((0 as i32))) {
            qmi_txn_cancel((((&raw mut (txn))) as *mut qmi_txn));
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to send QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to send QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        ret = qmi_txn_wait((((&raw mut (txn))) as *mut qmi_txn), ((((*(r#priv)).ctrl_params).qmi_timeout) as u64));
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: Failed to wait for response of QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ret) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: Failed to wait for response of QMI_WLFW_AUX_UC_INFO_REQ_V01 request, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_out;
        }
        if ((((((*(resp)).resp).result) as i32)) != ((0 as i32))) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: QMI_WLFW_AUX_UC_INFO_REQ_V01 request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: QMI_WLFW_AUX_UC_INFO_REQ_V01 request failed, result: %d, err: %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((((*(resp)).resp).result) as i32), ((((*(resp)).resp).error) as i32));
            }
            ret = (((((*(resp)).resp).result) as i32)).wrapping_neg();
            break '__lbl_out;
        }
        kfree(((req) as *const core::ffi::c_void));
        kfree(((resp) as *const core::ffi::c_void));
        return (0 as i32);
    } // label: out
    {
        if (!(ignore_fw_timeout)) {
            {
                { {
}
_printk(((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\x013\0".as_ptr()) as *mut u8), (4582 as i32)) };
                ipc_log_string(icnss_ipc_log_context, ((b"%sicnss2_qmi: ASSERT at line %d\n\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (4582 as i32));
            }
            {
                __kabi_asm_icnss2_qmi_69();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
    kfree(((req) as *const core::ffi::c_void));
    kfree(((resp) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

