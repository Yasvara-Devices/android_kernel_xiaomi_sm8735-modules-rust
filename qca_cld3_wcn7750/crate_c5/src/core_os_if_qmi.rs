// ===========================================================================
// LAYER 1: Module Core Logic — os_if_qmi
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/qmi/src/os_if_qmi.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_handle_init(mut qmi_hdl: *mut qmi_handle, mut recv_buf_size: u64, mut ops: *const qmi_ops, mut qmi_msg_handlers: *const qmi_msg_handler) -> u32 {
    let mut ret: i32 = qmi_handle_init(qmi_hdl, recv_buf_size, ops, qmi_msg_handlers);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI handle initialization failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_handle_init\0".as_ptr()) as *const u8), ret);
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_handle_release(mut qmi_hdl: *mut qmi_handle) {
    qmi_handle_release(qmi_hdl);
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_add_lookup(mut qmi_hdl: *mut qmi_handle, mut service: u32, mut version: u32, mut instance: u32) -> u32 {
    let mut ret: i32 = qmi_add_lookup(qmi_hdl, service, version, instance);
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QMI add lookup failed %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_add_lookup\0".as_ptr()) as *const u8), ret);
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 63
unsafe extern "C" fn os_if_qmi_kernel_connect(mut sock: *mut socket, mut sq: *mut sockaddr_qrtr, mut addrlen: i32, mut flags: i32) -> i32 {
    return kernel_connect(sock, ((sq) as *mut sockaddr_unsized), addrlen, flags);
}

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_connect_to_svc(mut qmi_hdl: *mut qmi_handle, mut qmi_svc: *mut qmi_service) -> u32 {
    let mut sq: sockaddr_qrtr = { let mut __init: sockaddr_qrtr = core::mem::zeroed();
__init.sq_family = (0 as u16);
__init };
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"QMI server arriving: node %u port %u\0".as_ptr()) as *const u8), (*(qmi_svc)).node, (*(qmi_svc)).port);
    (sq).sq_family = (((42 as i32)) as u16);
    (sq).sq_node = (*(qmi_svc)).node;
    (sq).sq_port = (*(qmi_svc)).port;
    ret = os_if_qmi_kernel_connect((*(qmi_hdl)).sock, (((&raw mut (sq))) as *mut sockaddr_qrtr), (((12u64)) as i32), (0 as i32));
    if ((ret) < ((0 as i32))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to connect to QMI remote service %d\0".as_ptr()) as *const u8), ((b"os_if_qmi_connect_to_svc\0".as_ptr()) as *const u8), ret);
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_txn_init(mut qmi_hdl: *mut qmi_handle, mut qmi_txn: *mut qmi_txn, mut qmi_ei: *mut qmi_elem_info, mut resp: *mut core::ffi::c_void) -> u32 {
    let mut ret: i32 = qmi_txn_init(qmi_hdl, qmi_txn, ((qmi_ei) as *const qmi_elem_info), resp);
    if ((ret) < ((0 as i32))) {
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_send_request(mut qmi_hdl: *mut qmi_handle, mut sq: *mut sockaddr_qrtr, mut qmi_txn: *mut qmi_txn, mut msg_id: i32, mut len: u32, mut ei: *mut qmi_elem_info, mut req: *const core::ffi::c_void) -> u32 {
    let mut ret: i32 = ((qmi_send_request(qmi_hdl, sq, qmi_txn, msg_id, ((len) as u64), ((ei) as *const qmi_elem_info), req)) as i32);
    if ((ret) < ((0 as i32))) {
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_txn_wait(mut qmi_txn: *mut qmi_txn, mut timeout: u64) -> u32 {
    let mut ret: i32 = qmi_txn_wait(qmi_txn, timeout);
    if ((ret) < ((0 as i32))) {
        return qdf_status_from_os_return(ret);
    }
    return (0 as u32);
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_txn_cancel(mut qmi_txn: *mut qmi_txn) {
    qmi_txn_cancel(qmi_txn);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_qmi_register_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut wlan_qmi_psoc_callbacks) {
    os_if_qmi_wfds_register_callbacks(cb_obj);
    ucfg_qmi_register_os_if_callbacks(psoc, cb_obj);
}

