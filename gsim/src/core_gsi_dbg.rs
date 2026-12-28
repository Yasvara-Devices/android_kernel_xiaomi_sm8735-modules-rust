// ===========================================================================
// LAYER 1: Module Core Logic — gsi_dbg
// Source: qcom/opensource/dataipa/drivers/platform/msm/gsi/gsi_dbg.c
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
    pub static mut dent: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut dbg_buff: [u8; 4096] = [0 as u8; 4096];
    pub static mut gsi_ipc_logbuf_low: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static mut gsi_print_dp_stats_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((gsi_print_dp_stats_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((gsi_print_dp_stats_work).work).entry)) as *mut list_head);
__init.work.func = Some(gsi_wq_print_dp_stats);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut gsi_update_dp_stats_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((gsi_update_dp_stats_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((gsi_update_dp_stats_work).work).entry)) as *mut list_head);
__init.work.func = Some(gsi_wq_update_dp_stats);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static gsi_ev_dump_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_dump_evt);
__init } };
    pub static gsi_ch_dump_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_dump_ch);
__init } };
    pub static gsi_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_dump_stats);
__init } };
    pub static gsi_enable_dp_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_enable_dp_stats);
__init } };
    pub static gsi_max_elem_dp_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_set_max_elem_dp_stats);
__init } };
    pub static gsi_rst_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_rst_stats);
__init } };
    pub static gsi_print_dp_stats_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_print_dp_stats);
__init } };
    pub static gsi_ipc_low_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.write = Some(gsi_enable_ipc_low);
__init } };
    pub static gsi_hw_profiling_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(gsi_read_gsi_hw_profiling_stats);
__init } };
    pub static gsi_ver_ops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(gsi_read_gsi_fw_version);
__init } };
}
use __globals::dent;
use __globals::dbg_buff;
use __globals::gsi_ipc_logbuf_low;
use __globals::gsi_print_dp_stats_work;
use __globals::gsi_update_dp_stats_work;
use __globals::gsi_ev_dump_ops;
use __globals::gsi_ch_dump_ops;
use __globals::gsi_stats_ops;
use __globals::gsi_enable_dp_stats_ops;
use __globals::gsi_max_elem_dp_stats_ops;
use __globals::gsi_rst_stats_ops;
use __globals::gsi_print_dp_stats_ops;
use __globals::gsi_ipc_low_ops;
use __globals::gsi_hw_profiling_ops;
use __globals::gsi_ver_ops;

// source line 33
unsafe extern "C" fn gsi_dump_evt(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut arg1: u32 = 0 as u32;
    let mut arg2: u32 = 0 as u32;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut val: u32 = 0 as u32;
    let mut ctx: *mut gsi_evt_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_evt_ctx);
    let mut i: u16 = 0 as u16;
    if ((count) >= ((4096u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (arg1))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (arg2))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (0 as i32);
    if ((arg1) >= ((*(gsi_ctx)).max_ev)) {
        { {
}
_printk(((b"\x013%s:%d invalid evt ring id %u\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (70 as i32), arg1) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ((((*(gsi_ctx)).per).vote_clk_cb).unwrap_unchecked())();
    val = gsihal_read_reg_nk((((12 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (78 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((37 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (81 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((38 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX2  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (84 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((39 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX3  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (87 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((71 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX4  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (90 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((72 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX5  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (93 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((73 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX6  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (96 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((74 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX7  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (99 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((40 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX8  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (102 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((41 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX9  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (105 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((42 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX10 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (108 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((43 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX11 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (111 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((44 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX12 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (114 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((45 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d CTX13 0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (117 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((48 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d SCR0  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (120 as i32), arg1, val) };
    val = gsihal_read_reg_nk((((49 as i32)) as u32), ((*(gsi_ctx)).per).ee, arg1);
    { {
}
_printk(((b"\x013%s:%d EV%2d SCR1  0x%x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (123 as i32), arg1, val) };
    ((((*(gsi_ctx)).per).unvote_clk_cb).unwrap_unchecked())();
    if (arg2) != 0 {
        ctx = (((((((&raw mut (*(gsi_ctx)).evtr)) as *mut gsi_evt_ctx)).wrapping_offset((arg1) as isize))) as *mut gsi_evt_ctx);
        if !(((*(ctx)).props).ring_base_vaddr).is_null() {
            {
                i = (0 as u16);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ({ let __a: u32 = ((*(ctx)).props).ring_len; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    { {
}
_printk(((b"\x013%s:%d EV%2d (0x%08llx) %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (141 as i32), arg1, ((((*(ctx)).props).ring_base_addr).wrapping_add(((((((i) as i32)).wrapping_mul((16 as i32)))) as u64))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) };
                }
            }
        } else {
            { {
}
_printk(((b"\x013%s:%d No VA supplied for event ring id %u\n\0".as_ptr()) as *const u8), ((b"gsi_dump_evt\0".as_ptr()) as *const u8), (143 as i32), arg1) };
        }
    }
    return ((count) as i64);
}

// source line 150
unsafe extern "C" fn gsi_dump_ch(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut arg1: u32 = 0 as u32;
    let mut arg2: u32 = 0 as u32;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ctx: *mut gsi_chan_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gsi_chan_ctx);
    let mut i: u16 = 0 as u16;
    if ((count) >= ((4096u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
    if (missing) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sptr = (((&raw mut (dbg_buff))) as *mut u8);
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (arg1))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
    if (!(!(token).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (arg2))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (0 as i32);
    if ((arg1) >= ((*(gsi_ctx)).max_ch)) {
        { {
}
_printk(((b"\x013%s:%d invalid chan id %u\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch\0".as_ptr()) as *const u8), (186 as i32), arg1) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ((((*(gsi_ctx)).per).vote_clk_cb).unwrap_unchecked())();
    gsi_dump_ch_info(((arg1) as u64));
    ((((*(gsi_ctx)).per).unvote_clk_cb).unwrap_unchecked())();
    if (arg2) != 0 {
        ctx = (((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((arg1) as isize))) as *mut gsi_chan_ctx);
        if !(((*(ctx)).props).ring_base_vaddr).is_null() {
            {
                i = (0 as u16);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ({ let __a: u32 = ((*(ctx)).props).ring_len; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
                    { {
}
_printk(((b"\x013%s:%d CH%2d (0x%08llx) %08x %08x %08x %08x\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch\0".as_ptr()) as *const u8), (208 as i32), arg1, ((((*(ctx)).props).ring_base_addr).wrapping_add(((((((i) as i32)).wrapping_mul((16 as i32)))) as u64))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((0 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((4 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((8 as i32)) as isize)) as *mut u32))), (*(((((((((*(ctx)).props).ring_base_vaddr) as *mut u8)).wrapping_offset((((((i) as i32)).wrapping_mul((16 as i32)))) as isize)).wrapping_offset(((12 as i32)) as isize)) as *mut u32)))) };
                }
            }
        } else {
            { {
}
_printk(((b"\x013%s:%d No VA supplied for chan id %u\n\0".as_ptr()) as *const u8), ((b"gsi_dump_ch\0".as_ptr()) as *const u8), (210 as i32), arg1) };
        }
    }
    return ((count) as i64);
}

// source line 217
unsafe extern "C" fn gsi_dump_ch_stats(mut ctx: *mut gsi_chan_ctx) {
    if (!((*(ctx)).allocated)) {
        return;
    }
    { {
}
_printk(((b"\x013CH%2d:\n\0".as_ptr()) as *const u8), ((((*(ctx)).props).ch_id) as i32)) };
    { {
}
_printk(((b"\x013queued=%lu compl=%lu\n\0".as_ptr()) as *const u8), ((*(ctx)).stats).queued, ((*(ctx)).stats).completed) };
    { {
}
_printk(((b"\x013cb->poll=%lu poll->cb=%lu poll_pend_irq=%lu\n\0".as_ptr()) as *const u8), ((*(ctx)).stats).callback_to_poll, ((*(ctx)).stats).poll_to_callback, ((*(ctx)).stats).poll_pending_irq) };
    { {
}
_printk(((b"\x013invalid_tre_error=%lu\n\0".as_ptr()) as *const u8), ((*(ctx)).stats).invalid_tre_error) };
    { {
}
_printk(((b"\x013poll_ok=%lu poll_empty=%lu\n\0".as_ptr()) as *const u8), ((*(ctx)).stats).poll_ok, ((*(ctx)).stats).poll_empty) };
    if !((*(ctx)).evtr).is_null() {
        { {
}
_printk(((b"\x013compl_evt=%lu\n\0".as_ptr()) as *const u8), ((*((*(ctx)).evtr)).stats).completed) };
    }
    { {
}
_printk(((b"\x013userdata_in_use=%lu\n\0".as_ptr()) as *const u8), ((*(ctx)).stats).userdata_in_use) };
    { {
}
_printk(((b"\x013ch_below_lo=%lu\n\0".as_ptr()) as *const u8), (((*(ctx)).stats).dp).ch_below_lo) };
    { {
}
_printk(((b"\x013ch_below_hi=%lu\n\0".as_ptr()) as *const u8), (((*(ctx)).stats).dp).ch_below_hi) };
    { {
}
_printk(((b"\x013ch_above_hi=%lu\n\0".as_ptr()) as *const u8), (((*(ctx)).stats).dp).ch_above_hi) };
    { {
}
_printk(((b"\x013time_empty=%lums\n\0".as_ptr()) as *const u8), (((*(ctx)).stats).dp).empty_time) };
    { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
}

// source line 246
unsafe extern "C" fn gsi_dump_stats(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ch_id: i32 = 0 as i32;
    let mut min: i32 = 0 as i32;
    let mut max: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = kstrtos32_from_user(buf, count, (0 as u32), (((&raw mut (ch_id))) as *mut i32));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        if ((ch_id) == (((1 as i32)).wrapping_neg())) {
            min = (0 as i32);
            max = (((*(gsi_ctx)).max_ch) as i32);
        } else {
            if ((((((ch_id) < ((0 as i32)))) || (((((ch_id) as u32)) >= ((*(gsi_ctx)).max_ch))))) || ((!(((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).allocated)))) {
                break '__lbl_error;
            } else {
                min = ch_id;
                max = ((ch_id).wrapping_add((1 as i32)));
            }
        }
        {
            ch_id = min;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_id; let __nv = (__old).wrapping_add(1); ch_id = __nv; __old }; }
                if !(((ch_id) < (max))) { break '__kf_loop_1; }
                gsi_dump_ch_stats((((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))) as *mut gsi_chan_ctx));
            }
        }
        return ((count) as i64);
    } // label: error
    { {
}
_printk(((b"\x013%s:%d Usage: echo ch_id > stats. Use -1 for all\n\0".as_ptr()) as *const u8), ((b"gsi_dump_stats\0".as_ptr()) as *const u8), (272 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 276
unsafe extern "C" fn gsi_dbg_create_stats_wq() -> i32 {
    (*(gsi_ctx)).dp_stat_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"gsi_stat\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"gsi_stat\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!((*(gsi_ctx)).dp_stat_wq).is_null())) {
        { {
}
_printk(((b"\x013%s:%d failed create workqueue\n\0".as_ptr()) as *const u8), ((b"gsi_dbg_create_stats_wq\0".as_ptr()) as *const u8), (281 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn gsi_dbg_destroy_stats_wq() {
    cancel_delayed_work_sync((((&raw mut (gsi_update_dp_stats_work))) as *mut delayed_work));
    cancel_delayed_work_sync((((&raw mut (gsi_print_dp_stats_work))) as *mut delayed_work));
    { let mut _wq: *mut workqueue_struct = (*(gsi_ctx)).dp_stat_wq;
__flush_workqueue(_wq);
 };
    destroy_workqueue((*(gsi_ctx)).dp_stat_wq);
    (*(gsi_ctx)).dp_stat_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
}

// source line 297
unsafe extern "C" fn gsi_enable_dp_stats(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ch_id: i32 = 0 as i32;
    let mut enable: bool = false;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        if ((count) >= ((4096u64))) {
            break '__lbl_error;
        }
        if (copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            break '__lbl_error;
        }
        (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        if (((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((43 as i32)))) && ((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((45 as i32))))) {
            break '__lbl_error;
        }
        enable = (((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((43 as i32)));
        if (kstrtos32(((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (0 as u32), (((&raw mut (ch_id))) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        if ((((((ch_id) < ((0 as i32)))) || (((((ch_id) as u32)) >= ((*(gsi_ctx)).max_ch))))) || ((!(((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).allocated)))) {
            break '__lbl_error;
        }
        if ((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).enable_dp_stats) as i32)) == (((enable) as i32))) {
            { {
}
_printk(((b"\x013%s:%d ch_%d: already enabled/disabled\n\0".as_ptr()) as *const u8), ((b"gsi_enable_dp_stats\0".as_ptr()) as *const u8), (326 as i32), ch_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).enable_dp_stats = enable;
        if enable {
            { let __lp = ((&raw mut (*(gsi_ctx)).num_ch_dp_stats)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut (*(gsi_ctx)).num_ch_dp_stats)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if enable {
            if (((*(gsi_ctx)).num_ch_dp_stats) == ((1 as i32))) {
                ret = gsi_dbg_create_stats_wq();
                if (ret) != 0 {
                    return ((ret) as i64);
                }
            }
            cancel_delayed_work_sync((((&raw mut (gsi_update_dp_stats_work))) as *mut delayed_work));
            queue_delayed_work((*(gsi_ctx)).dp_stat_wq, (((&raw mut (gsi_update_dp_stats_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
        } else {
            if (((!(enable))) && ((((*(gsi_ctx)).num_ch_dp_stats) == ((0 as i32))))) {
                gsi_dbg_destroy_stats_wq();
            }
        }
        return ((count) as i64);
    } // label: error
    { {
}
_printk(((b"\x013%s:%d Usage: echo [+-]ch_id > enable_dp_stats\n\0".as_ptr()) as *const u8), ((b"gsi_enable_dp_stats\0".as_ptr()) as *const u8), (351 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 355
unsafe extern "C" fn gsi_set_max_elem_dp_stats(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ch_id: u32 = 0 as u32;
    let mut max_elem: u32 = 0 as u32;
    let mut missing: u64 = 0 as u64;
    let mut sptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        if ((count) >= ((4096u64))) {
            break '__lbl_error;
        }
        missing = copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count);
        if (missing) != 0 {
            break '__lbl_error;
        }
        (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        sptr = (((&raw mut (dbg_buff))) as *mut u8);
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            { {
}
_printk(((b"\x013%s:%d \n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (376 as i32)) };
            break '__lbl_error;
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (ch_id))) as *mut u32))) != 0 {
            { {
}
_printk(((b"\x013%s:%d \n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (381 as i32)) };
            break '__lbl_error;
        }
        token = strsep((((&raw mut (sptr))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            if (kstrtou32((((((&raw mut (dbg_buff))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (ch_id))) as *mut u32))) != 0 {
                break '__lbl_error;
            }
            if ((ch_id) >= ((*(gsi_ctx)).max_ch)) {
                break '__lbl_error;
            }
            { {
}
_printk(((b"\x013ch %d: max_re_expected=%d\n\0".as_ptr()) as *const u8), ch_id, (((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).props).max_re_expected) as i32)) };
            return ((count) as i64);
        }
        if (kstrtou32(((token) as *const u8), (0 as u32), (((&raw mut (max_elem))) as *mut u32))) != 0 {
            { {
}
_printk(((b"\x013%s:%d \n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (397 as i32)) };
            break '__lbl_error;
        }
        (0 as i32);
        if ((ch_id) >= ((*(gsi_ctx)).max_ch)) {
            { {
}
_printk(((b"\x013%s:%d invalid chan id %u\n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (404 as i32), ch_id) };
            break '__lbl_error;
        }
        (((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).props).max_re_expected = ((max_elem) as u16);
        return ((count) as i64);
    } // label: error
    { {
}
_printk(((b"\x013%s:%d Usage: (set) echo <ch_id> <max_elem> > max_elem_dp_stats\n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (413 as i32)) };
    { {
}
_printk(((b"\x013%s:%d Usage: (get) echo <ch_id> > max_elem_dp_stats\n\0".as_ptr()) as *const u8), ((b"gsi_set_max_elem_dp_stats\0".as_ptr()) as *const u8), (414 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 418
unsafe extern "C" fn gsi_wq_print_dp_stats(mut work: *mut work_struct) {
    let mut ch_id: i32 = 0 as i32;
    {
        ch_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_id; let __nv = (__old).wrapping_add(1); ch_id = __nv; __old }; }
            if !(((((ch_id) as u32)) < ((*(gsi_ctx)).max_ch))) { break '__kf_loop_1; }
            if ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).print_dp_stats {
                gsi_dump_ch_stats((((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))) as *mut gsi_chan_ctx));
            }
        }
    }
    queue_delayed_work((*(gsi_ctx)).dp_stat_wq, (((&raw mut (gsi_print_dp_stats_work))) as *mut delayed_work), msecs_to_jiffies((((1000 as i32)) as u32)));
}

// source line 431
unsafe extern "C" fn gsi_dbg_update_ch_dp_stats(mut ctx: *mut gsi_chan_ctx) {
    let mut start_hw: u16 = 0 as u16;
    let mut end_hw: u16 = 0 as u16;
    let mut rp_hw: u64 = 0 as u64;
    let mut wp_hw: u64 = 0 as u64;
    let mut ee: i32 = ((((*(gsi_ctx)).per).ee) as i32);
    let mut used_hw: u16 = 0 as u16;
    ((((*(gsi_ctx)).per).vote_clk_cb).unwrap_unchecked())();
    rp_hw = ((gsihal_read_reg_nk((((66 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
    { let __old = rp_hw; let __nv = (__old | (((((gsihal_read_reg_nk((((67 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64)) << (((32 as i32)) as u32)))); rp_hw = __nv; __nv };
    wp_hw = ((gsihal_read_reg_nk((((68 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64);
    { let __old = wp_hw; let __nv = (__old | (((((gsihal_read_reg_nk((((69 as i32)) as u32), ((ee) as u32), ((((*(ctx)).props).ch_id) as u32))) as u64)) << (((32 as i32)) as u32)))); wp_hw = __nv; __nv };
    ((((*(gsi_ctx)).per).unvote_clk_cb).unwrap_unchecked())();
    start_hw = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), rp_hw);
    end_hw = gsi_find_idx_from_addr((((&raw mut (*(ctx)).ring)) as *mut gsi_ring_ctx), wp_hw);
    if ((((end_hw) as i32)) >= (((start_hw) as i32))) {
        used_hw = ((((((end_hw) as i32)).wrapping_sub(((start_hw) as i32)))) as u16);
    } else {
        used_hw = ((((((((((*(ctx)).ring).max_num_elem) as i32)).wrapping_add((1 as i32)))).wrapping_sub(((((start_hw) as i32)).wrapping_sub(((end_hw) as i32)))))) as u16);
    }
    (0 as i32);
    gsi_update_ch_dp_stats(ctx, used_hw);
}

// source line 466
unsafe extern "C" fn gsi_wq_update_dp_stats(mut work: *mut work_struct) {
    let mut ch_id: i32 = 0 as i32;
    {
        ch_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_id; let __nv = (__old).wrapping_add(1); ch_id = __nv; __old }; }
            if !(((((ch_id) as u32)) < ((*(gsi_ctx)).max_ch))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).allocated) as i32)) != 0) && ((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).enable_dp_stats) as i32)) != 0)) {
                gsi_dbg_update_ch_dp_stats((((((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))) as *mut gsi_chan_ctx));
            }
        }
    }
    queue_delayed_work((*(gsi_ctx)).dp_stat_wq, (((&raw mut (gsi_update_dp_stats_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
}

// source line 481
unsafe extern "C" fn gsi_rst_stats(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ch_id: i32 = 0 as i32;
    let mut min: i32 = 0 as i32;
    let mut max: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        ret = kstrtos32_from_user(buf, count, (0 as u32), (((&raw mut (ch_id))) as *mut i32));
        if (ret) != 0 {
            return ((ret) as i64);
        }
        if ((ch_id) == (((1 as i32)).wrapping_neg())) {
            min = (0 as i32);
            max = (((*(gsi_ctx)).max_ch) as i32);
        } else {
            if ((((((ch_id) < ((0 as i32)))) || (((((ch_id) as u32)) >= ((*(gsi_ctx)).max_ch))))) || ((!(((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).allocated)))) {
                break '__lbl_error;
            } else {
                min = ch_id;
                max = ((ch_id).wrapping_add((1 as i32)));
            }
        }
        {
            ch_id = min;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ch_id; let __nv = (__old).wrapping_add(1); ch_id = __nv; __old }; }
                if !(((ch_id) < (max))) { break '__kf_loop_1; }
                memset((((((&raw mut ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).stats)) as *mut gsi_chan_stats)) as *mut core::ffi::c_void), (0 as i32), (112u64));
            }
        }
        return ((count) as i64);
    } // label: error
    { {
}
_printk(((b"\x013%s:%d Usage: echo ch_id > rst_stats. Use -1 for all\n\0".as_ptr()) as *const u8), ((b"gsi_rst_stats\0".as_ptr()) as *const u8), (508 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 512
unsafe extern "C" fn gsi_print_dp_stats(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ch_id: i32 = 0 as i32;
    let mut enable: bool = false;
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        if ((count) >= ((4096u64))) {
            break '__lbl_error;
        }
        if (copy_from_user((((((&raw mut (dbg_buff))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            break '__lbl_error;
        }
        (*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        if (((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((43 as i32)))) && ((((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((45 as i32))))) {
            break '__lbl_error;
        }
        enable = (((((*((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((43 as i32)));
        if (kstrtos32(((((((&raw mut (dbg_buff))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (0 as u32), (((&raw mut (ch_id))) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        if ((((((ch_id) < ((0 as i32)))) || (((((ch_id) as u32)) >= ((*(gsi_ctx)).max_ch))))) || ((!(((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).allocated)))) {
            break '__lbl_error;
        }
        if ((((((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).print_dp_stats) as i32)) == (((enable) as i32))) {
            { {
}
_printk(((b"\x013%s:%d ch_%d: already enabled/disabled\n\0".as_ptr()) as *const u8), ((b"gsi_print_dp_stats\0".as_ptr()) as *const u8), (541 as i32), ch_id) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ((*((((&raw mut (*(gsi_ctx)).chan)) as *mut gsi_chan_ctx)).wrapping_offset((ch_id) as isize))).print_dp_stats = enable;
        if enable {
            { let __lp = ((&raw mut (*(gsi_ctx)).num_ch_dp_stats)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut (*(gsi_ctx)).num_ch_dp_stats)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if enable {
            if (((*(gsi_ctx)).num_ch_dp_stats) == ((1 as i32))) {
                ret = gsi_dbg_create_stats_wq();
                if (ret) != 0 {
                    return ((ret) as i64);
                }
            }
            cancel_delayed_work_sync((((&raw mut (gsi_print_dp_stats_work))) as *mut delayed_work));
            queue_delayed_work((*(gsi_ctx)).dp_stat_wq, (((&raw mut (gsi_print_dp_stats_work))) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
        } else {
            if (((!(enable))) && ((((*(gsi_ctx)).num_ch_dp_stats) == ((0 as i32))))) {
                gsi_dbg_destroy_stats_wq();
            }
        }
        return ((count) as i64);
    } // label: error
    { {
}
_printk(((b"\x013%s:%d Usage: echo [+-]ch_id > print_dp_stats\n\0".as_ptr()) as *const u8), ((b"gsi_print_dp_stats\0".as_ptr()) as *const u8), (566 as i32)) };
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 570
unsafe extern "C" fn gsi_enable_ipc_low(mut file: *mut file, mut ubuf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut option: i8 = (0 as i8);
    let mut ret: i32 = kstrtos8_from_user(ubuf, count, (0 as u32), (((&raw mut (option))) as *mut i8));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    mutex_lock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    if (option) != 0 {
        if (!(!(gsi_ipc_logbuf_low).is_null())) {
            gsi_ipc_logbuf_low = ipc_log_context_create((50 as i32), ((b"gsi_low\0".as_ptr()) as *const u8), (((65536 as i32)) as u32));
            if ((gsi_ipc_logbuf_low) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                { {
}
_printk(((b"\x013%s:%d failed to get ipc_logbuf_low\n\0".as_ptr()) as *const u8), ((b"gsi_enable_ipc_low\0".as_ptr()) as *const u8), (587 as i32)) };
            }
        }
        (*(gsi_ctx)).ipc_logbuf_low = gsi_ipc_logbuf_low;
    } else {
        (*(gsi_ctx)).ipc_logbuf_low = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    mutex_unlock((((&raw mut (*(gsi_ctx)).mlock)) as *mut mutex));
    return ((count) as i64);
}

// source line 598
unsafe extern "C" fn gsi_read_gsi_hw_profiling_stats(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut stats: gsi_hw_profiling_data = core::mem::zeroed::<gsi_hw_profiling_data>();
    let mut ret: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut totalCycles: u64 = 0 as u64;
    let mut util: u64 = 0 as u64;
    '__lbl_done: {
        cnt = (0 as i32);
        totalCycles = (0 as u64);
        util = (0 as u64);
        if ((((*(gsi_ctx)).per).ver) < ((((8 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on GSI2.9+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        ((((*(gsi_ctx)).per).vote_clk_cb).unwrap_unchecked())();
        ret = gsi_get_hw_profiling_stats((((&raw mut (stats))) as *mut gsi_hw_profiling_data));
        ((((*(gsi_ctx)).per).unvote_clk_cb).unwrap_unchecked())();
        if (!((ret) != 0)) {
            totalCycles = (((((stats).mcs_busy_cnt).wrapping_add((stats).mcs_idle_cnt))).wrapping_add((stats).bp_and_pending_cnt));
            if ((totalCycles) != ((0 as u64))) {
                util = div_u64((((((100 as i32)) as u64)).wrapping_mul((((stats).mcs_busy_cnt).wrapping_add((stats).bp_and_pending_cnt)))), ((totalCycles) as u32));
            } else {
                util = (0 as u64);
            }
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"bp_count=0x%llx\nbp_and_pending_count=0x%llx\nmcs_busy=0x%llx\nmcs_idle=0x%llx\ntotal_cycle_count=0x%llx\nutilization_percentage=%llu%%\n\0".as_ptr()) as *const u8), (stats).bp_cnt, (stats).bp_and_pending_cnt, (stats).mcs_busy_cnt, (stats).mcs_idle_cnt, totalCycles, util);
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read GSI HW Profiling stats\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 649
unsafe extern "C" fn gsi_read_gsi_fw_version(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ver: gsi_fw_version = core::mem::zeroed::<gsi_fw_version>();
    let mut ret: i32 = 0 as i32;
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_done: {
        cnt = (0 as i32);
        if ((((*(gsi_ctx)).per).ver) < ((((8 as i32)) as u32))) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"This feature only support on GSI2.9+\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
            break '__lbl_done;
        }
        ((((*(gsi_ctx)).per).vote_clk_cb).unwrap_unchecked())();
        ret = gsi_get_fw_version((((&raw mut (ver))) as *mut gsi_fw_version));
        ((((*(gsi_ctx)).per).unvote_clk_cb).unwrap_unchecked())();
        if (!((ret) != 0)) {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"hw=%d\nflavor=%d\nfw=%d\n\0".as_ptr()) as *const u8), (ver).hw, (ver).flavor, (ver).fw);
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        } else {
            nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Fail to read GSI FW version\n\0".as_ptr()) as *const u8));
            { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
        }
    } // label: done
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
    0 as i64
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gsi_debugfs_init() {
    let mut write_only_mode: u32 = 0 as u32;
    let mut read_only_mode: u32 = 0 as u32;
    static mut dfile: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_fail: {
        write_only_mode = (((144 as i32)) as u32);
        read_only_mode = (((288 as i32)) as u32);
        dent = debugfs_create_dir(((b"gsi\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err(((dent) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013%s:%d fail to create dir\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (730 as i32)) };
            return;
        }
        dfile = debugfs_create_file_full(((b"ev_dump\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_ev_dump_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create ev_dump file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (737 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"ch_dump\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_ch_dump_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create ch_dump file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (744 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"stats\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_stats_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create stats file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (751 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"enable_dp_stats\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_enable_dp_stats_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create stats file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (758 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"max_elem_dp_stats\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_max_elem_dp_stats_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create stats file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (765 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"rst_stats\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_rst_stats_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create stats file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (772 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"print_dp_stats\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_print_dp_stats_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d fail to create stats file\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (779 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"ipc_low\0".as_ptr()) as *const u8), ((write_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_ipc_low_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d could not create ipc_low\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (786 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"gsi_hw_profiling_stats\0".as_ptr()) as *const u8), ((read_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_hw_profiling_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d could not create gsi_hw_profiling_stats\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (793 as i32)) };
            break '__lbl_fail;
        }
        dfile = debugfs_create_file_full(((b"gsi_fw_version\0".as_ptr()) as *const u8), ((read_only_mode) as u16), dent, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (gsi_ver_ops))) as *const file_operations));
        if (((!(!(dfile).is_null()))) || ((((__kforge_is_err(((dfile) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_printk(((b"\x013%s:%d could not create gsi_fw_version\n\0".as_ptr()) as *const u8), ((b"gsi_debugfs_init\0".as_ptr()) as *const u8), (800 as i32)) };
            break '__lbl_fail;
        }
        return;
    } // label: fail
    debugfs_remove(dent);
}

