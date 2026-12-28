// ===========================================================================
// LAYER 1: Module Core Logic — ipa_uc_holb_monitor
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_uc_holb_monitor.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 15
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_holb_client_handler() {
    let mut client_idx: i32 = 0 as i32;
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut num_clients: i32 = 0 as i32;
    if (!(((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor)) {
        return;
    }
    mutex_lock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    num_clients = (((((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients) as i32);
    ((*(ipa3_ctx)).uc_ctx).uc_holb_enabled = ((1 as i32)) != 0;
    {
        client_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_idx; let __nv = (__old).wrapping_add(1); client_idx = __nv; __old }; }
            if !(((client_idx) < (num_clients))) { break '__kf_loop_1; }
            holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
            if (((*(holb_client)).state) == ((((1 as i32)) as u32))) {
                ipa3_uc_add_holb_monitor((*(holb_client)).gsi_chan_hdl, (*(holb_client)).action_mask, (*(holb_client)).max_stuck_cnt, (*(holb_client)).ee);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d HOLB Client with GSI %d moved to ADD state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_holb_client_handler\0".as_ptr()) as *const u8), (37 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d HOLB Client with GSI %d moved to ADD state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_holb_client_handler\0".as_ptr()) as *const u8), (37 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                            }
                        }
                    }
                }
                (*(holb_client)).state = (((2 as i32)) as u32);
            }
        }
    }
    mutex_unlock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
}

// source line 52
unsafe extern "C" fn ipa3_get_holb_client_idx_by_ch(mut gsi_ch: u16) -> i32 {
    let mut client_idx: i32 = 0 as i32;
    let mut num_clients: i32 = (((((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients) as i32);
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    {
        client_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = client_idx; let __nv = (__old).wrapping_add(1); client_idx = __nv; __old }; }
            if !(((client_idx) < (num_clients))) { break '__kf_loop_1; }
            holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
            if (((((*(holb_client)).gsi_chan_hdl) as i32)) == (((gsi_ch) as i32))) {
                return client_idx;
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_holb_client_by_ch(mut client: ipa_uc_holb_client_info) {
    let mut gsi_ch: u16 = 0 as u16;
    let mut client_idx: i32 = 0 as i32;
    let mut num_clients: i32 = 0 as i32;
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    mutex_lock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    gsi_ch = (client).gsi_chan_hdl;
    client_idx = ipa3_get_holb_client_idx_by_ch(gsi_ch);
    if ((client_idx) != (((22 as i32)).wrapping_neg())) {
        holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
    } else {
        num_clients = (((((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients) as i32);
        holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((num_clients) as isize))) as *mut ipa_uc_holb_client_info);
        (((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients = (({ let __old = num_clients; let __nv = (__old).wrapping_add(1); num_clients = __nv; __nv }) as u32);
        (*(holb_client)).gsi_chan_hdl = gsi_ch;
    }
    (*(holb_client)).debugfs_param = (client).debugfs_param;
    if (*(holb_client)).debugfs_param {
        (*(holb_client)).max_stuck_cnt = (client).max_stuck_cnt;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d HOLB gsi_chan %d with max_stuck_cnt %d, set %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_holb_client_by_ch\0".as_ptr()) as *const u8), (100 as i32), ((gsi_ch) as i32), (*(holb_client)).max_stuck_cnt, (((*(holb_client)).debugfs_param) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d HOLB gsi_chan %d with max_stuck_cnt %d, set %d\n\0".as_ptr()) as *const u8), ((b"ipa3_set_holb_client_by_ch\0".as_ptr()) as *const u8), (100 as i32), ((gsi_ch) as i32), (*(holb_client)).max_stuck_cnt, (((*(holb_client)).debugfs_param) as i32));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_client_add_holb_monitor(mut gsi_ch: u16, mut action_mask: u32, mut max_stuck_cnt: u32, mut ee: u8) -> i32 {
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut ret: i32 = (0 as i32);
    let mut client_idx: i32 = 0 as i32;
    let mut num_clients: i32 = 0 as i32;
    if (!(((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor)) {
        return ret;
    }
    mutex_lock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    client_idx = ipa3_get_holb_client_idx_by_ch(gsi_ch);
    if ((client_idx) != (((22 as i32)).wrapping_neg())) {
        holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
    } else {
        num_clients = (((((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients) as i32);
        holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((num_clients) as isize))) as *mut ipa_uc_holb_client_info);
        (((*(ipa3_ctx)).uc_ctx).holb_monitor).num_holb_clients = (({ let __old = num_clients; let __nv = (__old).wrapping_add(1); num_clients = __nv; __nv }) as u32);
    }
    (*(holb_client)).gsi_chan_hdl = gsi_ch;
    (*(holb_client)).action_mask = action_mask;
    if (!((*(holb_client)).debugfs_param)) {
        (*(holb_client)).max_stuck_cnt = max_stuck_cnt;
    }
    (*(holb_client)).ee = ee;
    if (ipa3_uc_holb_enabled_check()) != 0 {
        if (((*(holb_client)).state) != ((((2 as i32)) as u32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI chan %d going to ADD state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_add_holb_monitor\0".as_ptr()) as *const u8), (148 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI chan %d going to ADD state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_add_holb_monitor\0".as_ptr()) as *const u8), (148 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                        }
                    }
                }
            }
            ret = ipa3_uc_add_holb_monitor((*(holb_client)).gsi_chan_hdl, (*(holb_client)).action_mask, (*(holb_client)).max_stuck_cnt, (*(holb_client)).ee);
            (*(holb_client)).state = (((2 as i32)) as u32);
        }
    } else {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI chan %d going to ADD_PENDING state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_add_holb_monitor\0".as_ptr()) as *const u8), (157 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI chan %d going to ADD_PENDING state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_add_holb_monitor\0".as_ptr()) as *const u8), (157 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                    }
                }
            }
        }
        (*(holb_client)).state = (((1 as i32)) as u32);
    }
    mutex_unlock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    return ret;
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_client_del_holb_monitor(mut gsi_ch: u16, mut ee: u8) -> i32 {
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut ret: i32 = (0 as i32);
    let mut client_idx: i32 = 0 as i32;
    if (!(((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor)) {
        return ret;
    }
    mutex_lock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    client_idx = ipa3_get_holb_client_idx_by_ch(gsi_ch);
    if ((client_idx) == (((22 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (188 as i32), ((gsi_ch) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (188 as i32), ((gsi_ch) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (188 as i32), ((gsi_ch) as i32));
                    }
                }
            }
        }
        return client_idx;
    }
    holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
    if (((ipa3_uc_holb_enabled_check()) != 0) && ((((*(holb_client)).state) == ((((2 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI chan %d going from ADD to DEL state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (196 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI chan %d going from ADD to DEL state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (196 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                    }
                }
            }
        }
        ret = ipa3_uc_del_holb_monitor((*(holb_client)).gsi_chan_hdl, ee);
        (*(holb_client)).state = (((3 as i32)) as u32);
    } else {
        if (((!((ipa3_uc_holb_enabled_check()) != 0))) && ((((*(holb_client)).state) == ((((1 as i32)) as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d GSI chan %d going from ADD_PENDING to DEL state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (203 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d GSI chan %d going from ADD_PENDING to DEL state\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_client_del_holb_monitor\0".as_ptr()) as *const u8), (203 as i32), (((*(holb_client)).gsi_chan_hdl) as i32));
                        }
                    }
                }
            }
            (*(holb_client)).state = (((3 as i32)) as u32);
        }
    }
    mutex_unlock((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).uc_holb_lock)) as *mut mutex));
    return ret;
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_uc_holb_event_log(mut gsi_ch: u16, mut enable: bool, mut qtimer_lsb: u32, mut qtimer_msb: u32) {
    let mut holb_client: *mut ipa_uc_holb_client_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_uc_holb_client_info);
    let mut client_idx: i32 = 0 as i32;
    let mut current_idx: i32 = 0 as i32;
    if (!(((*(ipa3_ctx)).uc_ctx).ipa_use_uc_holb_monitor)) {
        return;
    }
    client_idx = ipa3_get_holb_client_idx_by_ch(gsi_ch);
    if ((client_idx) == (((22 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_holb_event_log\0".as_ptr()) as *const u8), (231 as i32), ((gsi_ch) as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_holb_event_log\0".as_ptr()) as *const u8), (231 as i32), ((gsi_ch) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid client with GSI chan %d\n\0".as_ptr()) as *const u8), ((b"ipa3_uc_holb_event_log\0".as_ptr()) as *const u8), (231 as i32), ((gsi_ch) as i32));
                    }
                }
            }
        }
        return;
    }
    holb_client = (((((((&raw mut (((*(ipa3_ctx)).uc_ctx).holb_monitor).client)) as *mut ipa_uc_holb_client_info)).wrapping_offset((client_idx) as isize))) as *mut ipa_uc_holb_client_info);
    current_idx = (((*(holb_client)).current_idx) as i32);
    ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((current_idx) as isize))).enable = enable;
    ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((current_idx) as isize))).qTimerLSB = qtimer_lsb;
    ((*((((&raw mut (*(holb_client)).events)) as *mut ipa_holb_events)).wrapping_offset((current_idx) as isize))).qTimerMSB = qtimer_msb;
    if enable {
        { let __lp = ((&raw mut (*(holb_client)).enable_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (*(holb_client)).disable_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(holb_client)).current_idx = { let __a: u32 = (((*(holb_client)).current_idx).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((20 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
}

