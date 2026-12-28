// ===========================================================================
// LAYER 1: Module Core Logic — sys_entry_func
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/sys/legacy/src/system/src/sys_entry_func.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_init_globals(mut mac: *mut mac_context) -> u32 {
    qdf_mem_zero((((((((&raw mut (*(mac)).sys)) as *mut sAniSirSys)) as *mut u8)) as *mut core::ffi::c_void), (((296u64)) as u32));
    ((*(mac)).sys).gSysEnableLinkMonitorMode = (0 as u32);
    return (0 as u32);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sys_bbt_process_message_core(mut mac_ctx: *mut mac_context, mut msg: *mut scheduler_msg, mut r#type: u32, mut subtype: u32) -> u32 {
    let mut framecount: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut bd_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut dropreason: u32 = 0 as u32;
    let mut vos_pkt: *mut cds_pkt_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cds_pkt_t);
    let mut qdf_status: u32 = 0 as u32;
    let mut mac_hdr: *mut sSirMacMgmtHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacMgmtHdr);
    '__lbl_fail: {
        vos_pkt = (((*(msg)).bodyptr) as *mut cds_pkt_t);
        qdf_status = wma_ds_peek_rx_packet_info(vos_pkt, (((&raw mut (bd_ptr))) as *mut *mut core::ffi::c_void));
        { let __lp = ((&raw mut ((*(mac_ctx)).sys).gSysBbtReceived)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (!((((0 as u32)) == (qdf_status)))) {
            break '__lbl_fail;
        }
        { let __lp = ((((((((((&raw mut ((*(mac_ctx)).sys).gSysFrameCount)) as *mut [u32; 16])).wrapping_offset((r#type) as isize))) as *mut u32)).wrapping_offset((subtype) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        framecount = (*((((((((&raw mut ((*(mac_ctx)).sys).gSysFrameCount)) as *mut [u32; 16])).wrapping_offset((r#type) as isize))) as *mut u32)).wrapping_offset((subtype) as isize));
        if ((r#type) == ((0 as u32))) {
            if ((((subtype) == ((((8 as i32)) as u32)))) && ((!((((*(mac_ctx)).lim).gLimProcessDefdMsgs) != 0)))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"dropping received beacon in deferred state\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            dropreason = lim_is_pkt_candidate_for_drop(mac_ctx, ((bd_ptr) as *mut u8), subtype);
            if (((0 as u32)) != (dropreason)) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"Mgmt Frame %d being dropped, reason: %d\n\0".as_ptr()) as *const u8), subtype, dropreason);
                {
                }
                break '__lbl_fail;
            }
            mac_hdr = (((*(((bd_ptr) as *mut packetmeta))).mpdu_hdr_ptr) as *mut sSirMacMgmtHdr);
            if ((subtype) == ((0 as u32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"ASSOC REQ frame allowed: da: %pM, sa: %pM, bssid: %pM, Assoc Req count so far: %d\0".as_ptr()) as *const u8), (((&raw mut (*(mac_hdr)).da)) as *mut u8), (((&raw mut (*(mac_hdr)).sa)) as *mut u8), (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (*((((((((&raw mut ((*(mac_ctx)).sys).gSysFrameCount)) as *mut [u32; 16])).wrapping_offset((r#type) as isize))) as *mut u32)).wrapping_offset((subtype) as isize)));
            }
            if ((subtype) == ((((12 as i32)) as u32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"DEAUTH frame allowed: da: %pM, sa: %pM, bssid: %pM, DEAUTH count so far: %d\0".as_ptr()) as *const u8), (((&raw mut (*(mac_hdr)).da)) as *mut u8), (((&raw mut (*(mac_hdr)).sa)) as *mut u8), (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (*((((((((&raw mut ((*(mac_ctx)).sys).gSysFrameCount)) as *mut [u32; 16])).wrapping_offset((r#type) as isize))) as *mut u32)).wrapping_offset((subtype) as isize)));
            }
            if ((subtype) == ((((10 as i32)) as u32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"DISASSOC frame allowed: da: %pM, sa: %pM, bssid: %pM, DISASSOC count so far: %d\0".as_ptr()) as *const u8), (((&raw mut (*(mac_hdr)).da)) as *mut u8), (((&raw mut (*(mac_hdr)).sa)) as *mut u8), (((&raw mut (*(mac_hdr)).bssId)) as *mut u8), (*((((((((&raw mut ((*(mac_ctx)).sys).gSysFrameCount)) as *mut [u32; 16])).wrapping_offset((r#type) as isize))) as *mut u32)).wrapping_offset((subtype) as isize)));
            }
            ret = lim_post_msg_api(mac_ctx, msg);
            if ((ret) != ((0 as u32))) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: posting to LIM2 failed, ret %d\n\0".as_ptr()) as *const u8), ((b"sys_bbt_process_message_core\0".as_ptr()) as *const u8), ret);
                break '__lbl_fail;
            }
            { let __lp = ((&raw mut ((*(mac_ctx)).sys).gSysBbtPostedToLim)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if ((r#type) == ((((2 as i32)) as u32))) {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"IAPP Frame...\0".as_ptr()) as *const u8));
                ret = lim_post_msg_api(mac_ctx, msg);
                if ((ret) != ((0 as u32))) {
                    qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: posting to LIM2 failed, ret: %d\0".as_ptr()) as *const u8), ((b"sys_bbt_process_message_core\0".as_ptr()) as *const u8), ret);
                    break '__lbl_fail;
                }
                { let __lp = ((&raw mut ((*(mac_ctx)).sys).gSysBbtPostedToLim)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                __qdf_trace_noop((((53 as i32)) as u32), ((b"BBT received Invalid type: %d subtype: %d LIM state %X\0".as_ptr()) as *const u8), r#type, subtype, lim_get_sme_state(mac_ctx));
                break '__lbl_fail;
            }
        }
        return (0 as u32);
    } // label: fail
    { let __lp = ((&raw mut ((*(mac_ctx)).sys).gSysBbtDropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (((16 as i32)) as u32);
    0 as u32
}

