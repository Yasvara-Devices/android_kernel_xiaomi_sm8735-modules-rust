// ===========================================================================
// LAYER 1: Module Core Logic — dp_reo
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/dp/wifi3.0/dp_reo.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 61
#[inline(always)]
unsafe extern "C" fn dp_reo_cmd_srng_event_record(mut soc: *mut dp_soc, mut r#type: u32, mut post_status: i32) {
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_send_cmd(mut soc: *mut dp_soc, mut r#type: u32, mut params: *mut hal_reo_cmd_params, mut callback_fn: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> u32 {
    let mut reo_cmd: *mut dp_reo_cmd_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
    let mut num: i32 = hal_reo_send_cmd((*(soc)).hal_soc, ((*(soc)).reo_cmd_ring).hal_srng, r#type, params);
    if ((num) < ((0 as i32))) {
        return (((4 as i32)) as u32);
    }
    dp_reo_cmd_srng_event_record(soc, r#type, num);
    if ((num) < ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    if !(callback_fn).is_null() {
        reo_cmd = ((__qdf_mem_malloc((40u64), ((b"dp_reo_send_cmd\0".as_ptr()) as *const u8), (((106 as i32)) as u32))) as *mut dp_reo_cmd_info);
        if (!(!(reo_cmd).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: alloc failed for REO cmd:%d!!\0".as_ptr()) as *const u8), ((b"dp_reo_send_cmd\0".as_ptr()) as *const u8), r#type);
            return (((2 as i32)) as u32);
        }
        (*(reo_cmd)).cmd = ((num) as u16);
        (*(reo_cmd)).cmd_type = r#type;
        (*(reo_cmd)).handler = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut dp_soc, *mut core::ffi::c_void, *mut hal_reo_status)>>((callback_fn) as *const ());
        (*(reo_cmd)).data = data;
        qdf_spin_lock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock), ((b"dp_reo_send_cmd\0".as_ptr()) as *const u8));
        {
            ((*(reo_cmd)).reo_cmd_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
            ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev = (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last;
            (*((*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last)) = reo_cmd;
            (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last = (((&raw mut ((*(reo_cmd)).reo_cmd_list_elem).tqe_next)) as *mut *mut dp_reo_cmd_info);
        }
        qdf_spin_unlock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock));
    }
    return (0 as u32);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_status_ring_handler(mut int_ctx: *mut dp_intr, mut soc: *mut dp_soc) -> u32 {
    let mut reo_desc: *mut hal_ring_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hal_ring_desc);
    let mut reo_cmd: *mut dp_reo_cmd_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
    let mut reo_status: hal_reo_status = core::mem::zeroed::<hal_reo_status>();
    let mut num: i32 = 0 as i32;
    let mut processed_count: i32 = 0 as i32;
    let mut tlv: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                reo_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
                processed_count = (0 as i32);
                if (dp_srng_access_start(int_ctx, soc, ((*(soc)).reo_status_ring).hal_srng)) != 0 {
                    return ((processed_count) as u32);
                }
                reo_desc = ((hal_srng_dst_get_next((((*(soc)).hal_soc) as *mut core::ffi::c_void), ((*(soc)).reo_status_ring).hal_srng)) as *mut hal_ring_desc);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(reo_desc).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                tlv = ((tlv_32_hdr::__bf_get_tlv_tag(((((reo_desc) as *mut tlv_32_hdr)) as *const tlv_32_hdr))) as u16);
                { let __old = processed_count; let __nv = (__old).wrapping_add(1); processed_count = __nv; __old };
                status = hal_reo_status_update((*(soc)).hal_soc, reo_desc, (((((&raw mut (reo_status))) as *mut hal_reo_status)) as *mut core::ffi::c_void), ((tlv) as u32), (((&raw mut (num))) as *mut i32));
                if ((status) != ((0 as u32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                qdf_spin_lock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock), ((b"dp_reo_status_ring_handler\0".as_ptr()) as *const u8));
                {
                    reo_cmd = (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_first;
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_reo_cmd_info = ((*(reo_cmd)).reo_cmd_list_elem).tqe_next; reo_cmd = __v; __v }; }
                        if !(!(reo_cmd).is_null()) { break '__kf_loop_1; }
                        if (((((*(reo_cmd)).cmd) as i32)) == (num)) {
                            {
                                if ((((*(reo_cmd)).reo_cmd_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info))) {
                                    ((*(((*(reo_cmd)).reo_cmd_list_elem).tqe_next)).reo_cmd_list_elem).tqe_prev = ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev;
                                } else {
                                    (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last = ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev;
                                }
                                (*(((*(reo_cmd)).reo_cmd_list_elem).tqe_prev)) = ((*(reo_cmd)).reo_cmd_list_elem).tqe_next;
                                {
                                    ((*(reo_cmd)).reo_cmd_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
                                }
                                {
                                    ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_reo_cmd_info);
                                }
                            }
                            break '__kf_loop_1;
                        }
                    }
                }
                qdf_spin_unlock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock));
                if !(reo_cmd).is_null() {
                    (((*(reo_cmd)).handler).unwrap_unchecked())(soc, (*(reo_cmd)).data, (((&raw mut (reo_status))) as *mut hal_reo_status));
                    __qdf_mem_free(((reo_cmd) as *mut core::ffi::c_void));
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                reo_desc = ((hal_srng_dst_get_next(((soc) as *mut core::ffi::c_void), ((*(soc)).reo_status_ring).hal_srng)) as *mut hal_ring_desc);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                dp_srng_access_end(int_ctx, soc, ((*(soc)).reo_status_ring).hal_srng);
                return ((processed_count) as u32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_reo_cmdlist_destroy(mut soc: *mut dp_soc) {
    let mut reo_cmd: *mut dp_reo_cmd_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
    let mut tmp_cmd: *mut dp_reo_cmd_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
    let mut reo_status: hal_reo_status = core::mem::zeroed::<hal_reo_status>();
    (((reo_status).queue_status).header).status = (((255 as i32)) as u32);
    qdf_spin_lock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock), ((b"dp_reo_cmdlist_destroy\0".as_ptr()) as *const u8));
    {
        reo_cmd = (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_reo_cmd_info = tmp_cmd; reo_cmd = __v; __v }; }
            if !(((!(reo_cmd).is_null()) && (({ { let __v: *mut dp_reo_cmd_info = ((*(reo_cmd)).reo_cmd_list_elem).tqe_next; tmp_cmd = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            {
                if ((((*(reo_cmd)).reo_cmd_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info))) {
                    ((*(((*(reo_cmd)).reo_cmd_list_elem).tqe_next)).reo_cmd_list_elem).tqe_prev = ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev;
                } else {
                    (*((((&raw mut ((*(soc)).rx).reo_cmd_list)) as *mut __anon_rec_b5df9747fbf9))).tqh_last = ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev;
                }
                (*(((*(reo_cmd)).reo_cmd_list_elem).tqe_prev)) = ((*(reo_cmd)).reo_cmd_list_elem).tqe_next;
                {
                    ((*(reo_cmd)).reo_cmd_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_reo_cmd_info);
                }
                {
                    ((*(reo_cmd)).reo_cmd_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dp_reo_cmd_info);
                }
            }
            (((*(reo_cmd)).handler).unwrap_unchecked())(soc, (*(reo_cmd)).data, (((&raw mut (reo_status))) as *mut hal_reo_status));
            __qdf_mem_free(((reo_cmd) as *mut core::ffi::c_void));
        }
    }
    qdf_spin_unlock_bh((((&raw mut ((*(soc)).rx).reo_cmd_lock)) as *mut qdf_spinlock));
}

