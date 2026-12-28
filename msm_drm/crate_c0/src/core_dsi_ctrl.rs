// ===========================================================================
// LAYER 1: Module Core Logic — dsi_ctrl
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_ctrl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t112_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut dsi_ctrl_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (dsi_ctrl_list))) as *mut list_head);
__init.prev = (((&raw mut (dsi_ctrl_list))) as *mut list_head);
__init } };
    pub static mut dsi_ctrl_list_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static dsi_ctrl_v2_2: u32 = (((1 as i32)) as u32);
    pub static dsi_ctrl_v2_3: u32 = (((2 as i32)) as u32);
    pub static dsi_ctrl_v2_4: u32 = (((3 as i32)) as u32);
    pub static dsi_ctrl_v2_5: u32 = (((4 as i32)) as u32);
    pub static dsi_ctrl_v2_6: u32 = (((5 as i32)) as u32);
    pub static dsi_ctrl_v2_7: u32 = (((6 as i32)) as u32);
    pub static dsi_ctrl_v2_8: u32 = (((7 as i32)) as u32);
    pub static dsi_ctrl_v2_9: u32 = (((8 as i32)) as u32);
    pub static msm_dsi_of_match: [of_device_id; 9] = unsafe { { let mut __init: [of_device_id; 9] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 100u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 116u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 108u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 104u8;
__init[0].compatible[15] = 119u8;
__init[0].compatible[16] = 45u8;
__init[0].compatible[17] = 118u8;
__init[0].compatible[18] = 50u8;
__init[0].compatible[19] = 46u8;
__init[0].compatible[20] = 50u8;
__init[0].data = (((((&raw const (dsi_ctrl_v2_2))) as *const u32)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 100u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 105u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 99u8;
__init[1].compatible[10] = 116u8;
__init[1].compatible[11] = 114u8;
__init[1].compatible[12] = 108u8;
__init[1].compatible[13] = 45u8;
__init[1].compatible[14] = 104u8;
__init[1].compatible[15] = 119u8;
__init[1].compatible[16] = 45u8;
__init[1].compatible[17] = 118u8;
__init[1].compatible[18] = 50u8;
__init[1].compatible[19] = 46u8;
__init[1].compatible[20] = 51u8;
__init[1].data = (((((&raw const (dsi_ctrl_v2_3))) as *const u32)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 100u8;
__init[2].compatible[6] = 115u8;
__init[2].compatible[7] = 105u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 99u8;
__init[2].compatible[10] = 116u8;
__init[2].compatible[11] = 114u8;
__init[2].compatible[12] = 108u8;
__init[2].compatible[13] = 45u8;
__init[2].compatible[14] = 104u8;
__init[2].compatible[15] = 119u8;
__init[2].compatible[16] = 45u8;
__init[2].compatible[17] = 118u8;
__init[2].compatible[18] = 50u8;
__init[2].compatible[19] = 46u8;
__init[2].compatible[20] = 52u8;
__init[2].data = (((((&raw const (dsi_ctrl_v2_4))) as *const u32)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 100u8;
__init[3].compatible[6] = 115u8;
__init[3].compatible[7] = 105u8;
__init[3].compatible[8] = 45u8;
__init[3].compatible[9] = 99u8;
__init[3].compatible[10] = 116u8;
__init[3].compatible[11] = 114u8;
__init[3].compatible[12] = 108u8;
__init[3].compatible[13] = 45u8;
__init[3].compatible[14] = 104u8;
__init[3].compatible[15] = 119u8;
__init[3].compatible[16] = 45u8;
__init[3].compatible[17] = 118u8;
__init[3].compatible[18] = 50u8;
__init[3].compatible[19] = 46u8;
__init[3].compatible[20] = 53u8;
__init[3].data = (((((&raw const (dsi_ctrl_v2_5))) as *const u32)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 100u8;
__init[4].compatible[6] = 115u8;
__init[4].compatible[7] = 105u8;
__init[4].compatible[8] = 45u8;
__init[4].compatible[9] = 99u8;
__init[4].compatible[10] = 116u8;
__init[4].compatible[11] = 114u8;
__init[4].compatible[12] = 108u8;
__init[4].compatible[13] = 45u8;
__init[4].compatible[14] = 104u8;
__init[4].compatible[15] = 119u8;
__init[4].compatible[16] = 45u8;
__init[4].compatible[17] = 118u8;
__init[4].compatible[18] = 50u8;
__init[4].compatible[19] = 46u8;
__init[4].compatible[20] = 54u8;
__init[4].data = (((((&raw const (dsi_ctrl_v2_6))) as *const u32)) as *const core::ffi::c_void);
__init[5].compatible[0] = 113u8;
__init[5].compatible[1] = 99u8;
__init[5].compatible[2] = 111u8;
__init[5].compatible[3] = 109u8;
__init[5].compatible[4] = 44u8;
__init[5].compatible[5] = 100u8;
__init[5].compatible[6] = 115u8;
__init[5].compatible[7] = 105u8;
__init[5].compatible[8] = 45u8;
__init[5].compatible[9] = 99u8;
__init[5].compatible[10] = 116u8;
__init[5].compatible[11] = 114u8;
__init[5].compatible[12] = 108u8;
__init[5].compatible[13] = 45u8;
__init[5].compatible[14] = 104u8;
__init[5].compatible[15] = 119u8;
__init[5].compatible[16] = 45u8;
__init[5].compatible[17] = 118u8;
__init[5].compatible[18] = 50u8;
__init[5].compatible[19] = 46u8;
__init[5].compatible[20] = 55u8;
__init[5].data = (((((&raw const (dsi_ctrl_v2_7))) as *const u32)) as *const core::ffi::c_void);
__init[6].compatible[0] = 113u8;
__init[6].compatible[1] = 99u8;
__init[6].compatible[2] = 111u8;
__init[6].compatible[3] = 109u8;
__init[6].compatible[4] = 44u8;
__init[6].compatible[5] = 100u8;
__init[6].compatible[6] = 115u8;
__init[6].compatible[7] = 105u8;
__init[6].compatible[8] = 45u8;
__init[6].compatible[9] = 99u8;
__init[6].compatible[10] = 116u8;
__init[6].compatible[11] = 114u8;
__init[6].compatible[12] = 108u8;
__init[6].compatible[13] = 45u8;
__init[6].compatible[14] = 104u8;
__init[6].compatible[15] = 119u8;
__init[6].compatible[16] = 45u8;
__init[6].compatible[17] = 118u8;
__init[6].compatible[18] = 50u8;
__init[6].compatible[19] = 46u8;
__init[6].compatible[20] = 56u8;
__init[6].data = (((((&raw const (dsi_ctrl_v2_8))) as *const u32)) as *const core::ffi::c_void);
__init[7].compatible[0] = 113u8;
__init[7].compatible[1] = 99u8;
__init[7].compatible[2] = 111u8;
__init[7].compatible[3] = 109u8;
__init[7].compatible[4] = 44u8;
__init[7].compatible[5] = 100u8;
__init[7].compatible[6] = 115u8;
__init[7].compatible[7] = 105u8;
__init[7].compatible[8] = 45u8;
__init[7].compatible[9] = 99u8;
__init[7].compatible[10] = 116u8;
__init[7].compatible[11] = 114u8;
__init[7].compatible[12] = 108u8;
__init[7].compatible[13] = 45u8;
__init[7].compatible[14] = 104u8;
__init[7].compatible[15] = 119u8;
__init[7].compatible[16] = 45u8;
__init[7].compatible[17] = 118u8;
__init[7].compatible[18] = 50u8;
__init[7].compatible[19] = 46u8;
__init[7].compatible[20] = 57u8;
__init[7].data = (((((&raw const (dsi_ctrl_v2_9))) as *const u32)) as *const core::ffi::c_void);
__init } };
    pub static state_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(debugfs_state_info_read);
__init } };
    pub static reg_dump_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(debugfs_reg_dump_read);
__init } };
    pub static cmd_dma_stats_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(debugfs_line_count_read);
__init } };
    pub static mut dsi_ctrl_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(dsi_ctrl_dev_probe);
__init.remove = Some(dsi_ctrl_dev_remove);
__init.driver.name = ((b"drm_dsi_ctrl\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_dsi_of_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::dsi_ctrl_list;
use __globals::dsi_ctrl_list_lock;
use __globals::dsi_ctrl_v2_2;
use __globals::dsi_ctrl_v2_3;
use __globals::dsi_ctrl_v2_4;
use __globals::dsi_ctrl_v2_5;
use __globals::dsi_ctrl_v2_6;
use __globals::dsi_ctrl_v2_7;
use __globals::dsi_ctrl_v2_8;
use __globals::dsi_ctrl_v2_9;
use __globals::msm_dsi_of_match;
use __globals::state_info_fops;
use __globals::reg_dump_fops;
use __globals::cmd_dma_stats_fops;
use __globals::dsi_ctrl_driver;

// source line 100
unsafe extern "C" fn debugfs_state_info_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dsi_ctrl: *mut dsi_ctrl = (((*(file)).private_data) as *mut dsi_ctrl);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    if (!(!(dsi_ctrl).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"Current State:\n\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tCTRL_ENGINE = %s\n\0".as_ptr()) as *const u8), (if (((*(dsi_ctrl)).current_state).controller_state) != 0 { ((b"ON\0".as_ptr()) as *mut u8) } else { ((b"OFF\0".as_ptr()) as *mut u8) }))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tVIDEO_ENGINE = %s\n\tCOMMAND_ENGINE = %s\n\0".as_ptr()) as *const u8), (if (((*(dsi_ctrl)).current_state).vid_engine_state) != 0 { ((b"ON\0".as_ptr()) as *mut u8) } else { ((b"OFF\0".as_ptr()) as *mut u8) }), (if (((*(dsi_ctrl)).current_state).cmd_engine_state) != 0 { ((b"ON\0".as_ptr()) as *mut u8) } else { ((b"OFF\0".as_ptr()) as *mut u8) }))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\nClock Info:\n\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tBYTE_CLK = %u, PIXEL_CLK = %u, ESC_CLK = %u\n\0".as_ptr()) as *const u8), ((*(dsi_ctrl)).clk_freq).byte_clk_rate, ((*(dsi_ctrl)).clk_freq).pix_clk_rate, ((*(dsi_ctrl)).clk_freq).esc_clk_rate)) as u32)); len = __nv; __nv };
    if ((((len) as u64)) > (count)) {
        len = ((count) as u32);
    }
    len = (({ let mut __UNIQUE_ID_x__719: u64 = ((len) as u64);
let mut __UNIQUE_ID_y__720: u64 = (((4096 as i32)) as u64);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) }) as u32);
    if (copy_to_user(((buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 151
unsafe extern "C" fn debugfs_reg_dump_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut dsi_ctrl: *mut dsi_ctrl = (((*(file)).private_data) as *mut dsi_ctrl);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut clk_info: dsi_clk_ctrl_info = core::mem::zeroed::<dsi_clk_ctrl_info>();
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    (clk_info).client = (((1 as i32)) as u32);
    (clk_info).clk_type = (((1 as i32)) as u32);
    (clk_info).clk_state = (((1 as i32)) as u32);
    rc = ((((*(dsi_ctrl)).clk_cb).dsi_clk_cb).unwrap_unchecked())(((*(dsi_ctrl)).clk_cb).r#priv, clk_info);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable DSI core clocks\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        kfree(((buf) as *const core::ffi::c_void));
        return ((rc) as i64);
    }
    if ((((*(dsi_ctrl)).hw).ops).reg_dump_to_buffer).is_some() {
        len = (((((((*(dsi_ctrl)).hw).ops).reg_dump_to_buffer).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), buf, (((4096 as i32)) as u32))) as u32);
    }
    (clk_info).clk_state = (0 as u32);
    rc = ((((*(dsi_ctrl)).clk_cb).dsi_clk_cb).unwrap_unchecked())(((*(dsi_ctrl)).clk_cb).r#priv, clk_info);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable DSI core clocks\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        kfree(((buf) as *const core::ffi::c_void));
        return ((rc) as i64);
    }
    if ((((len) as u64)) > (count)) {
        len = ((count) as u32);
    }
    len = (({ let mut __UNIQUE_ID_x__721: u64 = ((len) as u64);
let mut __UNIQUE_ID_y__722: u64 = (((4096 as i32)) as u64);
(if ((__UNIQUE_ID_x__721) < (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) }) as u32);
    if (copy_to_user(((buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 209
unsafe extern "C" fn debugfs_line_count_read(mut file: *mut file, mut user_buf: *mut u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut max_len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__723: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__724: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        dsi_ctrl = (((*(file)).private_data) as *mut dsi_ctrl);
        rc = (0 as i32);
        len = (0 as u32);
        max_len = { let mut __UNIQUE_ID_x__723: u64 = user_len;
let mut __UNIQUE_ID_y__724: u64 = (((4096 as i32)) as u64);
(if ((__UNIQUE_ID_x__723) < (__UNIQUE_ID_y__724)) { __UNIQUE_ID_x__723 } else { __UNIQUE_ID_y__724 }) };
        if (!(!(dsi_ctrl).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(max_len, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(max_len, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(buf, max_len, ((b"Command triggered at line: %04x\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).cmd_trigger_line)) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((max_len).wrapping_sub(((len) as u64))), ((b"Command triggered at frame: %04x\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).cmd_trigger_frame)) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((max_len).wrapping_sub(((len) as u64))), ((b"Command successful at line: %04x\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(dsi_ctrl)).cmd_success_line)) as *mut atomic_t)) as *const atomic_t)))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((max_len).wrapping_sub(((len) as u64))), ((b"Command successful at frame: %04x\n\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(dsi_ctrl)).cmd_success_frame)) as *mut atomic_t)) as *const atomic_t)))) as u32)); len = __nv; __nv };
        mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        if ((((len) as u64)) > (max_len)) {
            len = ((max_len) as u32);
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 276
unsafe extern "C" fn dsi_ctrl_debugfs_init(mut dsi_ctrl: *mut dsi_ctrl, mut parent: *mut dentry) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut state_file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut reg_dump: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut cmd_dma_logs: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_error: {
        '__lbl_error_remove_dir: {
            rc = (0 as i32);
            if (((!(!(dsi_ctrl).is_null()))) || ((!(!(parent).is_null())))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                return ((22 as i32)).wrapping_neg();
            }
            dir = debugfs_create_dir((*(dsi_ctrl)).name, parent);
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: debugfs create dir failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
            state_file = debugfs_create_file_full(((b"state_info\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((dsi_ctrl) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (state_info_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((state_file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((state_file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: state file failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error_remove_dir;
            }
            reg_dump = debugfs_create_file_full(((b"reg_dump\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((dsi_ctrl) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (reg_dump_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((reg_dump) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((reg_dump) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: reg dump file failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error_remove_dir;
            }
            debugfs_create_bool(((b"enable_cmd_dma_stats\0".as_ptr()) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*(dsi_ctrl)).enable_cmd_dma_stats)) as *mut bool));
            cmd_dma_logs = debugfs_create_file_full(((b"cmd_dma_stats\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((dsi_ctrl) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cmd_dma_stats_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((cmd_dma_logs) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((cmd_dma_logs) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Line count file failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error_remove_dir;
            }
            (*(dsi_ctrl)).debugfs_root = dir;
            return rc;
        } // label: error_remove_dir
        debugfs_remove(dir);
    } // label: error
    return rc;
    0 as i32
}

// source line 341
unsafe extern "C" fn dsi_ctrl_debugfs_deinit(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    if !((*(dsi_ctrl)).debugfs_root).is_null() {
        debugfs_remove((*(dsi_ctrl)).debugfs_root);
        (*(dsi_ctrl)).debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return (0 as i32);
}

// source line 369
#[inline(always)]
unsafe extern "C" fn dsi_ctrl_get_aspace(mut dsi_ctrl: *mut dsi_ctrl, mut domain: i32) -> *mut msm_gem_address_space {
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!((*(dsi_ctrl)).drm_dev).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    }
    return msm_gem_smmu_address_space_get((*(dsi_ctrl)).drm_dev, ((domain) as u32));
}

// source line 378
unsafe extern "C" fn dsi_ctrl_dma_cmd_wait_for_done(mut dsi_ctrl: *mut dsi_ctrl) {
    let mut ret: i32 = (0 as i32);
    let mut status: u32 = 0 as u32;
    let mut mask: u32 = (((1 as i32)) as u32);
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = ((*(dsi_ctrl)).hw).ops;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_dma_cmd_wait_for_done\0".as_ptr()) as *const u8), (386 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), (3235823343 as u32));
    ret = ((wait_for_completion_timeout((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_dma_done)) as *mut completion), msecs_to_jiffies((((1200 as i32)) as u32)))) as i32);
    if ((((ret) == ((0 as i32)))) && ((!((atomic_read((((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
        status = (((dsi_hw_ops).get_interrupt_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        if (((status) & (mask))) != 0 {
            { let __old = status; let __nv = (__old | ((((33 as i32)) as u32))); status = __nv; __nv };
            (((dsi_hw_ops).clear_interrupt_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), status);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_dma_cmd_wait_for_done\0".as_ptr()) as *const u8), (397 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (3235823343 as u32));
            { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: %s: dma_tx done but irq not triggered\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) })) };
        } else {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_dma_cmd_wait_for_done\0".as_ptr()) as *const u8), (401 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (60333 as i32), (3235823343 as u32));
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Command transfer failed\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        }
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (0 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_dma_cmd_wait_for_done\0".as_ptr()) as *const u8), (408 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (8738 as i32), (3235823343 as u32));
}

// source line 416
unsafe extern "C" fn dsi_ctrl_clear_dma_status(mut dsi_ctrl: *mut dsi_ctrl) {
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = core::mem::zeroed::<dsi_ctrl_hw_ops>();
    let mut status: u32 = (0 as u32);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return;
    }
    dsi_hw_ops = ((*(dsi_ctrl)).hw).ops;
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    status = (((dsi_hw_ops).poll_dma_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_clear_dma_status\0".as_ptr()) as *const u8), (432 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), status, (3235823343 as u32));
    { let __old = status; let __nv = (__old | ((((33 as i32)) as u32))); status = __nv; __nv };
    (((dsi_hw_ops).clear_interrupt_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), status);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 440
unsafe extern "C" fn dsi_ctrl_post_cmd_transfer(mut dsi_ctrl: *mut dsi_ctrl) {
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = ((*(dsi_ctrl)).hw).ops;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_post_cmd_transfer\0".as_ptr()) as *const u8), (444 as i32), ((-1i128) as i32), (4369 as i32), (*(dsi_ctrl)).cell_index, (*(dsi_ctrl)).pending_cmd_flags, (3235823343 as u32));
    if ((((((((*(dsi_ctrl)).pending_cmd_flags) as u64)) & ((2 as u64)))) != 0) && ((!(((((((*(dsi_ctrl)).pending_cmd_flags) as u64)) & ((4 as u64)))) != 0)))) {
        dsi_ctrl_clear_dma_status(dsi_ctrl);
    } else {
        if (!(((((((*(dsi_ctrl)).pending_cmd_flags) as u64)) & ((1 as u64)))) != 0)) {
            dsi_ctrl_dma_cmd_wait_for_done(dsi_ctrl);
        }
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if ((*(dsi_ctrl)).hw).reset_trig_ctrl {
        (((dsi_hw_ops).reset_trig_ctrl).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg));
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    dsi_ctrl_transfer_cleanup(dsi_ctrl);
}

// source line 466
unsafe extern "C" fn dsi_ctrl_post_cmd_transfer_work(mut work: *mut work_struct) {
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    dsi_ctrl = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1848 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl) };
    dsi_ctrl_post_cmd_transfer(dsi_ctrl);
    (*(dsi_ctrl)).post_tx_queued = ((0 as i32)) != 0;
}

// source line 476
unsafe extern "C" fn dsi_ctrl_flush_cmd_dma_queue(mut dsi_ctrl: *mut dsi_ctrl) {
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_flush_cmd_dma_queue\0".as_ptr()) as *const u8), (490 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    if (atomic_read((((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        if cancel_work_sync((((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct)) {
            dsi_ctrl_post_cmd_transfer(dsi_ctrl);
            (*(dsi_ctrl)).post_tx_queued = ((0 as i32)) != 0;
        }
    } else {
        { let mut _wq: *mut workqueue_struct = (*(dsi_ctrl)).post_cmd_tx_workq;
__flush_workqueue(_wq);
 };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_flush_cmd_dma_queue\0".as_ptr()) as *const u8), (499 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
    }
}

// source line 503
unsafe extern "C" fn dsi_ctrl_check_state(mut dsi_ctrl: *mut dsi_ctrl, mut op: u32, mut op_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut state: *mut dsi_ctrl_state_info = (((&raw mut (*(dsi_ctrl)).current_state)) as *mut dsi_ctrl_state_info);
    let mut esync_enabled: bool = ((0 as i32)) != 0;
    let mut host_config: *mut dsi_host_config = (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config);
    if !(host_config).is_null() {
        esync_enabled = (*(host_config)).esync_enabled;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_check_state\0".as_ptr()) as *const u8), (516 as i32), ((-1i128) as i32), ((esync_enabled) as i32), (*(dsi_ctrl)).cell_index, op, op_state, (3235823343 as u32));
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            if (((*(state)).power_state) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, pwr_state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((*(state)).power_state) == ((((1 as i32)) as u32))) {
                    if (((((*(state)).vid_engine_state) == ((((1 as i32)) as u32)))) && ((!(esync_enabled)))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state, (*(state)).vid_engine_state);
                        rc = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (((*(state)).cmd_engine_state) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, cmd_state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((((*(state)).power_state) != ((((1 as i32)) as u32)))) || ((((*(state)).controller_state) != ((((1 as i32)) as u32))))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state, (*(state)).controller_state);
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((*(state)).vid_engine_state) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, cmd_state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((!(esync_enabled))) && ((((((*(state)).power_state) != ((((1 as i32)) as u32)))) || ((((*(state)).controller_state) != ((((1 as i32)) as u32))))))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state, (*(state)).controller_state);
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if (((*(state)).controller_state) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, ctrl_state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((*(state)).power_state) != ((((1 as i32)) as u32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error (link is off): op=%d:, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state, (*(state)).power_state);
                    rc = ((22 as i32)).wrapping_neg();
                } else {
                    if ((((op_state) == ((0 as u32)))) && ((((((*(state)).cmd_engine_state) != ((0 as u32)))) || ((((*(state)).vid_engine_state) != ((0 as u32))))))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error (eng on): op=%d: %d, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state, (*(state)).cmd_engine_state, (*(state)).vid_engine_state);
                        rc = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((((((*(state)).power_state) != ((((1 as i32)) as u32)))) || ((!((*(state)).host_initialized))))) || ((((*(state)).cmd_engine_state) != ((((1 as i32)) as u32))))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d, %d, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state, (((*(state)).host_initialized) as i32), (*(state)).cmd_engine_state);
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((((*(state)).host_initialized) as u32)) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, host_init=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((*(state)).power_state) != ((((1 as i32)) as u32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state);
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (((((*(state)).tpg_enabled) as u32)) == (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No change in state, tpg_enabled=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            } else {
                if (((((*(state)).power_state) != ((((1 as i32)) as u32)))) || ((((*(state)).controller_state) != ((((1 as i32)) as u32))))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state, (*(state)).controller_state);
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (((*(state)).power_state) != ((((1 as i32)) as u32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: State error: op=%d: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op, (*(state)).power_state);
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (((*(state)).vid_engine_state) != (op_state)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Unexpected engine state vid_state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), op_state);
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((524 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_validate_host_state(mut dsi_ctrl: *mut dsi_ctrl) -> bool {
    let mut state: *mut dsi_ctrl_state_info = (((&raw mut (*(dsi_ctrl)).current_state)) as *mut dsi_ctrl_state_info);
    if (!(!(state).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid host state for DSI controller\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return (((22 as i32)).wrapping_neg()) != 0;
    }
    if (!((*(state)).host_initialized)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 655
unsafe extern "C" fn dsi_ctrl_update_state(mut dsi_ctrl: *mut dsi_ctrl, mut op: u32, mut op_state: u32) {
    let mut state: *mut dsi_ctrl_state_info = (((&raw mut (*(dsi_ctrl)).current_state)) as *mut dsi_ctrl_state_info);
    match ((op) as i128) {
        0 => '__kf_sw_1: {
            (*(state)).power_state = op_state;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(state)).cmd_engine_state = op_state;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(state)).vid_engine_state = op_state;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(state)).controller_state = op_state;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            (*(state)).host_initialized = ((if ((op_state) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(state)).tpg_enabled = ((if ((op_state) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 687
unsafe extern "C" fn dsi_ctrl_init_regmap(mut pdev: *mut platform_device, mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ptr: *mut core::ffi::c_void = msm_ioremap(pdev, ((b"dsi_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).name);
    if __kforge_is_err(((ptr) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((ptr) as *const core::ffi::c_void))) as i32);
        return rc;
    }
    ((*(ctrl)).hw).base = ptr;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: map dsi_ctrl registers to %pK\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((*(ctrl)).hw).base);
    match (((*(ctrl)).version) as i128) {
        1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 => '__kf_sw_1: {
            ptr = msm_ioremap(pdev, ((b"disp_cc_base\0".as_ptr()) as *const u8), (*(ctrl)).name);
            if __kforge_is_err(((ptr) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: disp_cc base address not found for\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                rc = ((__kforge_ptr_err(((ptr) as *const core::ffi::c_void))) as i32);
                return rc;
            }
            ((*(ctrl)).hw).disp_cc_base = ptr;
            ((*(ctrl)).hw).mmss_misc_base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ptr = msm_ioremap(pdev, ((b"mdp_intf_base\0".as_ptr()) as *const u8), (*(ctrl)).name);
            if (!(__kforge_is_err(((ptr) as *const core::ffi::c_void)))) {
                ((*(ctrl)).hw).mdp_intf_base = ptr;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 731
unsafe extern "C" fn dsi_ctrl_clocks_deinit(mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut core: *mut dsi_core_clk_info = (((&raw mut ((*(ctrl)).clk_info).core_clks)) as *mut dsi_core_clk_info);
    let mut lp_link: *mut dsi_link_lp_clk_info = (((&raw mut ((*(ctrl)).clk_info).lp_link_clks)) as *mut dsi_link_lp_clk_info);
    let mut hs_link: *mut dsi_link_hs_clk_info = (((&raw mut ((*(ctrl)).clk_info).hs_link_clks)) as *mut dsi_link_hs_clk_info);
    let mut rcg: *mut dsi_clk_link_set = (((&raw mut ((*(ctrl)).clk_info).rcg_clks)) as *mut dsi_clk_link_set);
    let mut esync: *mut dsi_esync_clk_info = (((&raw mut ((*(ctrl)).clk_info).esync_clk)) as *mut dsi_esync_clk_info);
    let mut osc: *mut dsi_osc_clk_info = (((&raw mut ((*(ctrl)).clk_info).osc_clk)) as *mut dsi_osc_clk_info);
    if !((*(core)).mdp_core_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(core)).mdp_core_clk);
    }
    if !((*(core)).iface_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(core)).iface_clk);
    }
    if !((*(core)).core_mmss_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(core)).core_mmss_clk);
    }
    if !((*(core)).bus_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(core)).bus_clk);
    }
    if !((*(core)).mnoc_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(core)).mnoc_clk);
    }
    memset(((core) as *mut core::ffi::c_void), (0 as i32), (48u64));
    if !((*(hs_link)).byte_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(hs_link)).byte_clk);
    }
    if !((*(hs_link)).pixel_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(hs_link)).pixel_clk);
    }
    if !((*(esync)).clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(esync)).clk);
    }
    if !((*(lp_link)).esc_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(lp_link)).esc_clk);
    }
    if !((*(osc)).clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(osc)).clk);
    }
    if !((*(hs_link)).byte_intf_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(hs_link)).byte_intf_clk);
    }
    memset(((hs_link) as *mut core::ffi::c_void), (0 as i32), (24u64));
    memset(((lp_link) as *mut core::ffi::c_void), (0 as i32), (8u64));
    if !((*(rcg)).byte_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(rcg)).byte_clk);
    }
    if !((*(rcg)).pixel_clk).is_null() {
        devm_clk_put((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (*(rcg)).pixel_clk);
    }
    memset(((rcg) as *mut core::ffi::c_void), (0 as i32), (16u64));
    return (0 as i32);
}

// source line 779
unsafe extern "C" fn dsi_ctrl_clocks_init(mut pdev: *mut platform_device, mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut dsi_core_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_core_clk_info);
    let mut lp_link: *mut dsi_link_lp_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_lp_clk_info);
    let mut hs_link: *mut dsi_link_hs_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_link_hs_clk_info);
    let mut rcg: *mut dsi_clk_link_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_link_set);
    let mut xo: *mut dsi_clk_link_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_link_set);
    let mut esync: *mut dsi_esync_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_esync_clk_info);
    let mut osc: *mut dsi_osc_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_osc_clk_info);
    '__lbl_fail: {
        rc = (0 as i32);
        core = (((&raw mut ((*(ctrl)).clk_info).core_clks)) as *mut dsi_core_clk_info);
        lp_link = (((&raw mut ((*(ctrl)).clk_info).lp_link_clks)) as *mut dsi_link_lp_clk_info);
        hs_link = (((&raw mut ((*(ctrl)).clk_info).hs_link_clks)) as *mut dsi_link_hs_clk_info);
        rcg = (((&raw mut ((*(ctrl)).clk_info).rcg_clks)) as *mut dsi_clk_link_set);
        xo = (((&raw mut ((*(ctrl)).clk_info).xo_clk)) as *mut dsi_clk_link_set);
        esync = (((&raw mut ((*(ctrl)).clk_info).esync_clk)) as *mut dsi_esync_clk_info);
        osc = (((&raw mut ((*(ctrl)).clk_info).osc_clk)) as *mut dsi_osc_clk_info);
        (*(core)).mdp_core_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"mdp_core_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(core)).mdp_core_clk) as *const core::ffi::c_void)) {
            (*(core)).mdp_core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get mdp_core_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(core)).iface_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"iface_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(core)).iface_clk) as *const core::ffi::c_void)) {
            (*(core)).iface_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get iface_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(core)).core_mmss_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"core_mmss_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(core)).core_mmss_clk) as *const core::ffi::c_void)) {
            (*(core)).core_mmss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get core_mmss_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(core)).bus_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"bus_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(core)).bus_clk) as *const core::ffi::c_void)) {
            (*(core)).bus_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get bus_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(core)).mnoc_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"mnoc_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(core)).mnoc_clk) as *const core::ffi::c_void)) {
            (*(core)).mnoc_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: can't get mnoc clock, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(hs_link)).byte_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"byte_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(hs_link)).byte_clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(hs_link)).byte_clk) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get byte_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_fail;
        }
        (*(hs_link)).pixel_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"pixel_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(hs_link)).pixel_clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(hs_link)).pixel_clk) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get pixel_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_fail;
        }
        (*(esync)).clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"esync_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(esync)).clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(esync)).clk) as *const core::ffi::c_void))) as i32);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: can't find esync_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(lp_link)).esc_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"esc_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(lp_link)).esc_clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(lp_link)).esc_clk) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get esc_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_fail;
        }
        (*(osc)).clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"osc_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(osc)).clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(osc)).clk) as *const core::ffi::c_void))) as i32);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: can't find osc_clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(hs_link)).byte_intf_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"byte_intf_clk\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(hs_link)).byte_intf_clk) as *const core::ffi::c_void)) {
            (*(hs_link)).byte_intf_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: can't find byte intf clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(rcg)).byte_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"byte_clk_rcg\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(rcg)).byte_clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(rcg)).byte_clk) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get byte_clk_rcg, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_fail;
        }
        (*(rcg)).pixel_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"pixel_clk_rcg\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(rcg)).pixel_clk) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(rcg)).pixel_clk) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get pixel_clk_rcg, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_fail;
        }
        (*(xo)).byte_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"xo\0".as_ptr()) as *const u8));
        if __kforge_is_err((((*(xo)).byte_clk) as *const core::ffi::c_void)) {
            (*(xo)).byte_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get xo clk, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
        (*(xo)).pixel_clk = (*(xo)).byte_clk;
        return (0 as i32);
    } // label: fail
    dsi_ctrl_clocks_deinit(ctrl);
    return rc;
    0 as i32
}

// source line 889
unsafe extern "C" fn dsi_ctrl_supplies_deinit(mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut regs: *mut dsi_regulator_info = (((&raw mut ((*(ctrl)).pwr_info).digital)) as *mut dsi_regulator_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
            if (!(!(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: vreg is NULL, should not reach here\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            } else {
                devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            }
        }
    }
    regs = (((&raw mut ((*(ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
            if (!(!(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: vreg is NULL, should not reach here\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            } else {
                devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
            }
        }
    }
    if (!(!((((*(ctrl)).pwr_info).host_pwr).vregs).is_null())) {
        devm_kfree((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (((((*(ctrl)).pwr_info).host_pwr).vregs) as *const core::ffi::c_void));
        (((*(ctrl)).pwr_info).host_pwr).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(ctrl)).pwr_info).host_pwr).count = (0 as u32);
    }
    if (!(!((((*(ctrl)).pwr_info).digital).vregs).is_null())) {
        devm_kfree((((&raw mut (*((*(ctrl)).pdev)).dev)) as *mut device), (((((*(ctrl)).pwr_info).digital).vregs) as *const core::ffi::c_void));
        (((*(ctrl)).pwr_info).digital).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(ctrl)).pwr_info).digital).count = (0 as u32);
    }
    return rc;
}

// source line 928
unsafe extern "C" fn dsi_ctrl_supplies_init(mut pdev: *mut platform_device, mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut regs: *mut dsi_regulator_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_regulator_info);
    let mut vreg: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    '__lbl_error_digital: {
        '__lbl_error_host_pwr: {
            '__lbl_error_digital_put: {
                rc = (0 as i32);
                i = (0 as i32);
                vreg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
                rc = dsi_pwr_get_dt_vreg_data((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut ((*(ctrl)).pwr_info).digital)) as *mut dsi_regulator_info), ((b"qcom,core-supply-entries\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: failed to get digital supply, rc = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                }
                rc = dsi_pwr_get_dt_vreg_data((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut ((*(ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info), ((b"qcom,ctrl-supply-entries\0".as_ptr()) as *mut u8));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get host power supplies, rc = %d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_error_digital;
                }
                regs = (((&raw mut ((*(ctrl)).pwr_info).digital)) as *mut dsi_regulator_info);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_1; }
                        vreg = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8));
                        if __kforge_is_err(((vreg) as *const core::ffi::c_void)) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get %s regulator\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8));
                            rc = ((__kforge_ptr_err(((vreg) as *const core::ffi::c_void))) as i32);
                            break '__lbl_error_host_pwr;
                        }
                        ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg = vreg;
                    }
                }
                regs = (((&raw mut ((*(ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_2; }
                        vreg = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8)) as *const u8));
                        if __kforge_is_err(((vreg) as *const core::ffi::c_void)) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get %s regulator\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (((&raw mut ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg_name)) as *mut u8));
                            {
                                { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
                                    devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
                                }
                            }
                            rc = ((__kforge_ptr_err(((vreg) as *const core::ffi::c_void))) as i32);
                            break '__lbl_error_digital_put;
                        }
                        ((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg = vreg;
                    }
                }
                return rc;
            } // label: error_digital_put
            regs = (((&raw mut ((*(ctrl)).pwr_info).digital)) as *mut dsi_regulator_info);
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(regs)).count))) { break '__kf_loop_4; }
                    devm_regulator_put(((*((*(regs)).vregs).wrapping_offset((i) as isize))).vreg);
                }
            }
        } // label: error_host_pwr
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(ctrl)).pwr_info).host_pwr).vregs) as *const core::ffi::c_void));
        (((*(ctrl)).pwr_info).host_pwr).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
        (((*(ctrl)).pwr_info).host_pwr).count = (0 as u32);
    } // label: error_digital
    if !((((*(ctrl)).pwr_info).digital).vregs).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((((*(ctrl)).pwr_info).digital).vregs) as *const core::ffi::c_void));
    }
    (((*(ctrl)).pwr_info).digital).vregs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_vreg);
    (((*(ctrl)).pwr_info).digital).count = (0 as u32);
    return rc;
    0 as i32
}

// source line 996
unsafe extern "C" fn dsi_ctrl_validate_panel_info(mut dsi_ctrl: *mut dsi_ctrl, mut config: *mut dsi_host_config) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut host_cfg: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    '__lbl_err: {
        rc = (0 as i32);
        host_cfg = (((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg);
        if (((*(config)).panel_mode) >= ((((4 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid dsi operation mode (%d)\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (*(config)).panel_mode);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (((((*(host_cfg)).data_lanes) & ((((15 as i32)) as u32)))) == ((0 as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: No data lanes are enabled\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
    } // label: err
    return rc;
    0 as i32
}

// source line 1019
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_pixel_format_to_bpp(mut dst_format: u32) -> i32 {
    let mut bpp: u32 = (0 as u32);
    match ((dst_format) as i128) {
        4 => '__kf_sw_1: {
            bpp = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            bpp = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            bpp = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            bpp = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 | 2 => '__kf_sw_1: {
            bpp = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            bpp = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            bpp = (((30 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            bpp = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return ((bpp) as i32);
}

// source line 1053
unsafe extern "C" fn dsi_ctrl_update_link_freqs(mut dsi_ctrl: *mut dsi_ctrl, mut config: *mut dsi_host_config, mut clk_handle: *mut core::ffi::c_void, mut mode: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_of_lanes: u32 = 0 as u32;
    let mut bits_per_symbol: u32 = 0 as u32;
    let mut num_of_symbols: u32 = 0 as u32;
    let mut bpp: u32 = 0 as u32;
    let mut frame_time_us: u32 = 0 as u32;
    let mut byte_intf_clk_div: u32 = 0 as u32;
    let mut h_period: u64 = 0 as u64;
    let mut v_period: u64 = 0 as u64;
    let mut bit_rate: u64 = 0 as u64;
    let mut pclk_rate: u64 = 0 as u64;
    let mut bit_rate_per_lane: u64 = 0 as u64;
    let mut byte_clk_rate: u64 = 0 as u64;
    let mut byte_intf_clk_rate: u64 = 0 as u64;
    let mut host_cfg: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    let mut split_link: *mut dsi_split_link_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_split_link_config);
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut dsi_transfer_time_us: u64 = 0 as u64;
    let mut min_dsi_clk_hz: u64 = 0 as u64;
    let mut x_: i32 = 0 as i32;
    let mut n_: i32 = 0 as i32;
    let mut d_: u32 = 0 as u32;
    let mut q: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    let mut __base__5: u32 = 0 as u32;
    let mut __rem__6: u32 = 0 as u32;
    let mut __base__7: u32 = 0 as u32;
    let mut __rem__8: u32 = 0 as u32;
    let mut __x: u64 = 0 as u64;
    let mut __d: i32 = 0 as i32;
    let mut __base__9: u32 = 0 as u32;
    let mut __rem__10: u32 = 0 as u32;
    let mut __base__11: u32 = 0 as u32;
    let mut __rem__12: u32 = 0 as u32;
    let mut __base__13: u32 = 0 as u32;
    let mut __rem__14: u32 = 0 as u32;
    let mut __base__15: u32 = 0 as u32;
    let mut __rem__16: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        num_of_lanes = (0 as u32);
        bits_per_symbol = (((16 as i32)) as u32);
        num_of_symbols = (((7 as i32)) as u32);
        host_cfg = (((&raw mut (*(config)).common_config)) as *mut dsi_host_common_cfg);
        split_link = (((&raw mut (*(host_cfg)).split_link)) as *mut dsi_split_link_config);
        timing = (((&raw mut (*(config)).video_timing)) as *mut dsi_mode_info);
        dsi_transfer_time_us = (((*((*(mode)).priv_info)).dsi_transfer_time_us) as u64);
        min_dsi_clk_hz = (*((*(mode)).priv_info)).min_dsi_clk_hz;
        bpp = ((dsi_ctrl_pixel_format_to_bpp((*(host_cfg)).dst_format)) as u32);
        frame_time_us = { let mut x_: i32 = (1000 as i32);
let mut n_: i32 = (1000 as i32);
let mut d_: u32 = (*(timing)).refresh_rate;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q).wrapping_mul(n_))) as u32)).wrapping_add({ let __a: u32 = ((((r).wrapping_mul(n_))) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
        if ((((*(host_cfg)).data_lanes) & ((((1 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host_cfg)).data_lanes) & ((((2 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host_cfg)).data_lanes) & ((((4 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if ((((*(host_cfg)).data_lanes) & ((((8 as i32)) as u32)))) != 0 {
            { let __old = num_of_lanes; let __nv = (__old).wrapping_add(1); num_of_lanes = __nv; __old };
        }
        if (*(split_link)).enabled {
            num_of_lanes = (*(split_link)).lanes_per_sublink;
        }
        ((*(config)).common_config).num_data_lanes = ((num_of_lanes) as u8);
        ((*(config)).common_config).bpp = ((bpp) as u8);
        if (((*(config)).bit_clk_rate_hz_override) != ((0 as u64))) {
            bit_rate = (((*(config)).bit_clk_rate_hz_override).wrapping_mul(((num_of_lanes) as u64)));
            if (((*(host_cfg)).phy_type) == ((((1 as i32)) as u32))) {
                { let __old = bit_rate; let __nv = __old.wrapping_mul(((bits_per_symbol) as u64)); bit_rate = __nv; __nv };
                { let mut __base: u32 = num_of_symbols;
let mut __rem: u32 = (({ let __a: u64 = bit_rate; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate = { let __a: u64 = bit_rate; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            }
        } else {
            if (((*(config)).panel_mode) == ((((2 as i32)) as u32))) {
                if (((*(host_cfg)).phy_type) == ((((1 as i32)) as u32))) {
                    { let __old = min_dsi_clk_hz; let __nv = __old.wrapping_mul(((bits_per_symbol) as u64)); min_dsi_clk_hz = __nv; __nv };
                    { let mut __base__1: u32 = num_of_symbols;
let mut __rem__2: u32 = (({ let __a: u64 = min_dsi_clk_hz; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
min_dsi_clk_hz = { let __a: u64 = min_dsi_clk_hz; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 };
                }
                bit_rate = ((min_dsi_clk_hz).wrapping_mul(((frame_time_us) as u64)));
                { let mut __base__3: u32 = ((dsi_transfer_time_us) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = bit_rate; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate = { let __a: u64 = bit_rate; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 };
                bit_rate = ((bit_rate).wrapping_mul(((num_of_lanes) as u64)));
            } else {
                h_period = dsi_h_total_dce(timing);
                v_period = (((((((((*(timing)).v_active).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_front_porch))) as u64);
                bit_rate = ((((((h_period).wrapping_mul(v_period))).wrapping_mul((((*(timing)).refresh_rate) as u64)))).wrapping_mul(((bpp) as u64)));
            }
        }
        pclk_rate = bit_rate;
        { let mut __base__5: u32 = bpp;
let mut __rem__6: u32 = (({ let __a: u64 = pclk_rate; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_rate = { let __a: u64 = pclk_rate; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__6 };
        if (((*(host_cfg)).phy_type) == ((0 as u32))) {
            bit_rate_per_lane = bit_rate;
            { let mut __base__7: u32 = num_of_lanes;
let mut __rem__8: u32 = (({ let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__7) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate_per_lane = { let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__7) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__8 };
            byte_clk_rate = bit_rate_per_lane;
            byte_clk_rate = { let mut __x: u64 = byte_clk_rate;
let mut __d: i32 = (8 as i32);
{ let __a: u64 = ((__x).wrapping_add((({ let __a: i32 = __d; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64))); let __b: u64 = ((__d) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } };
            byte_clk_rate = ((((byte_clk_rate).wrapping_add((((1 as i32)) as u64)))) & ((!((1 as u64)))));
            byte_intf_clk_rate = byte_clk_rate;
            byte_intf_clk_div = (*(host_cfg)).byte_intf_clk_div;
            { let mut __base__9: u32 = byte_intf_clk_div;
let mut __rem__10: u32 = (({ let __a: u64 = byte_intf_clk_rate; let __b: u64 = ((__base__9) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
byte_intf_clk_rate = { let __a: u64 = byte_intf_clk_rate; let __b: u64 = ((__base__9) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__10 };
            (*(config)).bit_clk_rate_hz = ((byte_clk_rate).wrapping_mul((((8 as i32)) as u64)));
        } else {
            { let mut __base__11: u32 = bits_per_symbol;
let mut __rem__12: u32 = (({ let __a: u64 = bit_rate; let __b: u64 = ((__base__11) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate = { let __a: u64 = bit_rate; let __b: u64 = ((__base__11) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__12 };
            { let __old = bit_rate; let __nv = __old.wrapping_mul(((num_of_symbols) as u64)); bit_rate = __nv; __nv };
            bit_rate_per_lane = bit_rate;
            { let mut __base__13: u32 = num_of_lanes;
let mut __rem__14: u32 = (({ let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__13) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate_per_lane = { let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__13) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__14 };
            byte_clk_rate = bit_rate_per_lane;
            { let mut __base__15: u32 = (((7 as i32)) as u32);
let mut __rem__16: u32 = (({ let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__15) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
byte_clk_rate = { let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__15) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__16 };
            byte_intf_clk_rate = byte_clk_rate;
            (*(config)).bit_clk_rate_hz = ((byte_clk_rate).wrapping_mul((((7 as i32)) as u64)));
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: bit_clk_rate = %llu, bit_clk_rate_per_lane = %llu\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), bit_rate, bit_rate_per_lane);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: byte_clk_rate = %llu, byte_intf_clk = %llu\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), byte_clk_rate, byte_intf_clk_rate);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: pclk_rate = %llu\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), pclk_rate);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_update_link_freqs\0".as_ptr()) as *const u8), (1143 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, bit_rate, byte_clk_rate, pclk_rate, (3235823343 as u32));
        ((*(dsi_ctrl)).clk_freq).byte_clk_rate = ((byte_clk_rate) as u32);
        ((*(dsi_ctrl)).clk_freq).byte_intf_clk_rate = ((byte_intf_clk_rate) as u32);
        ((*(dsi_ctrl)).clk_freq).pix_clk_rate = ((pclk_rate) as u32);
        ((*(dsi_ctrl)).clk_freq).esc_clk_rate = (((*(config)).esc_clk_rate_hz) as u32);
        rc = dsi_clk_set_link_frequencies(clk_handle, (*(dsi_ctrl)).clk_freq, (*(dsi_ctrl)).cell_index);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to update link frequencies\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            break '__lbl_error;
        }
        if (*(config)).esync_enabled {
            (*(dsi_ctrl)).esync_clk_freq = pclk_rate;
            rc = dsi_clk_set_esync_frequency(clk_handle, (*(dsi_ctrl)).esync_clk_freq, (*(dsi_ctrl)).cell_index);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to update esync frequency\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                break '__lbl_error;
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 1171
unsafe extern "C" fn dsi_ctrl_aoss_update(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cp_level: u32 = 0 as u32;
    let mut esync_enabled: bool = false;
    let mut host_config: *mut dsi_host_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_config);
    '__lbl_error: {
        '__lbl_error_get_sync: {
            esync_enabled = ((0 as i32)) != 0;
            host_config = (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config);
            if !(host_config).is_null() {
                esync_enabled = (*(host_config)).esync_enabled;
            }
            if enable {
                rc = pm_runtime_resume_and_get((*((*(dsi_ctrl)).drm_dev)).dev);
                if ((rc) < ((0 as i32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable power resource %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_aoss_update\0".as_ptr()) as *const u8), (1187 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                    break '__lbl_error;
                }
                rc = sde_cesta_aoss_update((*(dsi_ctrl)).cesta_client, (((4 as i32)) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable AOSS VCD, rc:%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_error_get_sync;
                }
            } else {
                cp_level = (((if ((((((*(dsi_ctrl)).idle_pc) as i32)) != 0) || ((((esync_enabled) as i32)) != 0)) { (1 as i32) } else { (0 as i32) })) as u32);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_aoss_update\0".as_ptr()) as *const u8), (1200 as i32), ((-1i128) as i32), ((esync_enabled) as i32), (((*(dsi_ctrl)).idle_pc) as i32), cp_level, (3235823343 as u32));
                rc = sde_cesta_aoss_update((*(dsi_ctrl)).cesta_client, cp_level);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to update AOSS VCD, cp:%d, idle_pc:%d, rc:%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), cp_level, (((*(dsi_ctrl)).idle_pc) as i32), rc);
                    break '__lbl_error;
                }
                pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
            }
            return (0 as i32);
        } // label: error_get_sync
        pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
    } // label: error
    return rc;
    0 as i32
}

// source line 1221
unsafe extern "C" fn dsi_ctrl_enable_supplies(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_get_sync: {
            rc = (0 as i32);
            if !((*(dsi_ctrl)).cesta_client).is_null() {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: skip phy regulator voting; AOSS voted w/CESTA, en:%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((enable) as i32));
                return dsi_ctrl_aoss_update(dsi_ctrl, enable);
            }
            if enable {
                rc = pm_runtime_resume_and_get((*((*(dsi_ctrl)).drm_dev)).dev);
                if ((rc) < ((0 as i32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable power resource %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_enable_supplies\0".as_ptr()) as *const u8), (1239 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                    break '__lbl_error;
                }
                if (!(((*(dsi_ctrl)).current_state).host_initialized)) {
                    rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable host power regs\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                        break '__lbl_error_get_sync;
                    }
                }
                rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_ctrl)).pwr_info).digital)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable gdsc, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    dsi_pwr_enable_regulator((((&raw mut ((*(dsi_ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
                    break '__lbl_error_get_sync;
                }
                return rc;
            } else {
                rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_ctrl)).pwr_info).digital)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable gdsc, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_error;
                }
                if (!(((*(dsi_ctrl)).current_state).host_initialized)) {
                    rc = dsi_pwr_enable_regulator((((&raw mut ((*(dsi_ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable host power regs\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                        break '__lbl_error;
                    }
                }
                pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
                return rc;
            }
        } // label: error_get_sync
        pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
    } // label: error
    return rc;
    0 as i32
}

// source line 1290
unsafe extern "C" fn dsi_ctrl_copy_and_pad_cmd(mut dsi_ctrl: *mut dsi_ctrl, mut packet: *const mipi_dsi_packet, mut buffer: *mut *mut u8, mut size: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut cmd_type: u8 = (0 as u8);
    len = (((*(packet)).size) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((3 as i32)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = (__old & ((((!((3 as i32)))) as u32))); len = __nv; __nv };
    buf = ((devm_kzalloc((((&raw mut (*((*(dsi_ctrl)).pdev)).dev)) as *mut device), ((len) as u64), (3264 as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (len))) { break '__kf_loop_1; }
            if ((((i) as u64)) >= ((*(packet)).size)) {
                (*(buf).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
            } else {
                if ((((i) as u64)) < ((4u64))) {
                    (*(buf).wrapping_offset((i) as isize)) = (*((((&raw const (*(packet)).header)) as *const u8)).wrapping_offset((i) as isize));
                } else {
                    (*(buf).wrapping_offset((i) as isize)) = (*((*(packet)).payload).wrapping_offset((((((i) as u64)).wrapping_sub((4u64)))) as isize));
                }
            }
        }
    }
    if (((*(packet)).payload_length) > ((0 as u64))) {
        { let __lp = (((buf).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u8))); *__lp = __nv; __nv };
    }
    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw const (*(packet)).header)) as *const u8)).wrapping_offset(((1 as i32)) as isize));
    (*(buf).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw const (*(packet)).header)) as *const u8)).wrapping_offset(((2 as i32)) as isize));
    (*(buf).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw const (*(packet)).header)) as *const u8)).wrapping_offset(((0 as i32)) as isize));
    cmd_type = (((((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((63 as i32)))) as u8);
    if ((((((((((cmd_type) as i32)) == ((6 as i32)))) || (((((cmd_type) as i32)) == ((4 as i32)))))) || (((((cmd_type) as i32)) == ((20 as i32)))))) || (((((cmd_type) as i32)) == ((36 as i32))))) {
        { let __lp = (((buf).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((32 as u64)) as u8))); *__lp = __nv; __nv };
    }
    (*(buffer)) = buf;
    (*(size)) = len;
    return rc;
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_wait_for_cmd_mode_mdp_idle(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(dsi_ctrl)).host_config).panel_mode) != ((((2 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    rc = (((((*(dsi_ctrl)).hw).ops).wait_for_cmd_mode_mdp_idle).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 1359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_message_validate_tx_mode(mut dsi_ctrl: *mut dsi_ctrl, mut cmd_len: u32, mut flags: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((((*(flags))) as u64)) & ((16 as u64)))) != 0 {
        if ((((cmd_len).wrapping_add((((4 as i32)) as u32)))) > ((((64 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Cannot transfer Cmd in FIFO config\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
        if (!(((((*(dsi_ctrl)).hw).ops).kickoff_fifo_command).is_some())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Cannot transfer command,ops not defined\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
    }
    if ((((((*(flags))) as u64)) & ((128 as u64)))) != 0 {
        if ((((((*(flags))) as u64)) & ((2 as u64)))) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Non embedded not supported with broadcast\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
        if (!(((((*(dsi_ctrl)).hw).ops).kickoff_command_non_embedded_mode).is_some())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s:  Cannot transfer command,ops not defined\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
        if ((((cmd_len).wrapping_add((((4 as i32)) as u32)))) > ((((4096 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Cannot transfer,size is greater than 4096\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
    }
    if ((((((*(flags))) as u64)) & ((32 as u64)))) != 0 {
        if (((((((*(dsi_ctrl)).cmd_len).wrapping_add(cmd_len))).wrapping_add((((4 as i32)) as u32)))) > ((((4096 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Cannot transfer,size is greater than 4096\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((524 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 1402
unsafe extern "C" fn dsi_configure_command_scheduling(mut dsi_ctrl: *mut dsi_ctrl, mut cmd_mem: *mut dsi_ctrl_cmd_dma_info, mut do_peripheral_flush: bool) {
    let mut line_no: u32 = (0 as u32);
    let mut window: u32 = (0 as u32);
    let mut sched_line_no: u32 = (0 as u32);
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = ((*(dsi_ctrl)).hw).ops;
    let mut timing: *mut dsi_mode_info = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
    line_no = (((*(dsi_ctrl)).host_config).common_config).dma_sched_line;
    window = (((*(dsi_ctrl)).host_config).common_config).dma_sched_window;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_configure_command_scheduling\0".as_ptr()) as *const u8), (1412 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), line_no, window, (3235823343 as u32));
    if ((((((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32)))) && (((dsi_hw_ops).schedule_dma_cmd).is_some()))) && (((((*(dsi_ctrl)).current_state).vid_engine_state) == ((((1 as i32)) as u32))))) {
        sched_line_no = (if ((line_no) == ((0 as u32))) { (((1 as i32)) as u32) } else { line_no });
        if !(timing).is_null() {
            if ((sched_line_no) >= ((*(timing)).v_front_porch)) {
                sched_line_no = (((1 as i32)) as u32);
            }
            { let __old = sched_line_no; let __nv = __old.wrapping_add((((((*(timing)).v_back_porch).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_active))); sched_line_no = __nv; __nv };
        }
        (((dsi_hw_ops).schedule_dma_cmd).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((sched_line_no) as i32), do_peripheral_flush);
    }
    if ((((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32)))) && (((dsi_hw_ops).configure_cmddma_window).is_some())) {
        sched_line_no = (if ((line_no) == ((0 as u32))) { (((5 as i32)) as u32) } else { line_no });
        window = (if ((window) == ((0 as u32))) { (*(timing)).v_active } else { window });
        { let __old = sched_line_no; let __nv = __old.wrapping_add((*(timing)).v_active); sched_line_no = __nv; __nv };
        (((dsi_hw_ops).configure_cmddma_window).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd_mem, sched_line_no, window);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_configure_command_scheduling\0".as_ptr()) as *const u8), (1452 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (8738 as i32), sched_line_no, window, (3235823343 as u32));
}

// source line 1455
unsafe extern "C" fn calculate_schedule_line(mut dsi_ctrl: *mut dsi_ctrl, mut flags: u32) -> u32 {
    let mut line_no: u32 = (((1 as i32)) as u32);
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    if ((((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32)))) && ((((((flags) as u64)) & ((256 as u64)))) != 0)) {
        line_no = (((*(dsi_ctrl)).host_config).common_config).dma_sched_line;
    }
    timing = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
    if !(timing).is_null() {
        { let __old = line_no; let __nv = __old.wrapping_add((((((*(timing)).v_back_porch).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_active))); line_no = __nv; __nv };
    }
    return line_no;
}

// source line 1474
unsafe extern "C" fn dsi_kickoff_msg_tx(mut dsi_ctrl: *mut dsi_ctrl, mut msg: *const mipi_dsi_msg, mut cmd: *mut dsi_ctrl_cmd_dma_fifo_info, mut cmd_mem: *mut dsi_ctrl_cmd_dma_info, mut flags: u32, mut do_peripheral_flush: bool) {
    let mut hw_flags: u32 = (0 as u32);
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = ((*(dsi_ctrl)).hw).ops;
    let mut split_link: *mut dsi_split_link_config = (((&raw mut (((*(dsi_ctrl)).host_config).common_config).split_link)) as *mut dsi_split_link_config);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_kickoff_msg_tx\0".as_ptr()) as *const u8), (1487 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), flags, (((*(msg)).flags) as i32), (3235823343 as u32));
    if ((((dsi_hw_ops).splitlink_cmd_setup).is_some()) && (((((*(split_link)).enabled) as i32)) != 0)) {
        (((dsi_hw_ops).splitlink_cmd_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), flags);
    }
    if ((dsi_hw_ops).init_cmddma_trig_ctrl).is_some() {
        (((dsi_hw_ops).init_cmddma_trig_ctrl).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), do_peripheral_flush);
    }
    if (((((((flags) as u64)) & ((256 as u64)))) != 0) || (((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32))))) {
        dsi_configure_command_scheduling(dsi_ctrl, cmd_mem, do_peripheral_flush);
    }
    (*(dsi_ctrl)).cmd_mode = ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32)));
    { let __old = hw_flags; let __nv = (__old | ((((if (((((flags) as u64)) & ((8 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) as u32))); hw_flags = __nv; __nv };
    if (((((flags) as u64)) & ((64 as u64)))) != 0 {
        { let __old = hw_flags; let __nv = (__old | ((((64 as u64)) as u32))); hw_flags = __nv; __nv };
    }
    if (((((flags) as u64)) & ((4096 as u64)))) != 0 {
        { let __old = hw_flags; let __nv = (__old | ((((4096 as u64)) as u32))); hw_flags = __nv; __nv };
    }
    if (((((flags) as u64)) & ((8 as u64)))) != 0 {
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            if (((((flags) as u64)) & ((128 as u64)))) != 0 {
                (((dsi_hw_ops).kickoff_command_non_embedded_mode).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd_mem, hw_flags);
            } else {
                (((dsi_hw_ops).kickoff_command).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd_mem, hw_flags);
            }
        } else {
            if (((((flags) as u64)) & ((16 as u64)))) != 0 {
                (((dsi_hw_ops).kickoff_fifo_command).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd, hw_flags);
            }
        }
    }
    if (!((((((flags) as u64)) & ((8 as u64)))) != 0)) {
        atomic_set((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t), (0 as i32));
        dsi_ctrl_enable_status_interrupt(dsi_ctrl, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_event_cb_info));
        reinit_completion((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_dma_done)) as *mut completion));
        if (((((flags) as u64)) & ((32 as u64)))) != 0 {
            if (((((flags) as u64)) & ((128 as u64)))) != 0 {
                (((dsi_hw_ops).kickoff_command_non_embedded_mode).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd_mem, hw_flags);
            } else {
                (((dsi_hw_ops).kickoff_command).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd_mem, hw_flags);
            }
        } else {
            if (((((flags) as u64)) & ((16 as u64)))) != 0 {
                (((dsi_hw_ops).kickoff_fifo_command).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), cmd, hw_flags);
            }
        }
        if (*(dsi_ctrl)).enable_cmd_dma_stats {
            let mut reg: u32 = (((dsi_hw_ops).log_line_count).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).cmd_mode);
            (*(dsi_ctrl)).cmd_trigger_line = ((reg) & ((((65535 as i32)) as u32)));
            (*(dsi_ctrl)).cmd_trigger_frame = ((((reg) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_kickoff_msg_tx\0".as_ptr()) as *const u8), (1575 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (*(dsi_ctrl)).cmd_trigger_line, (*(dsi_ctrl)).cmd_trigger_frame, (3235823343 as u32));
        }
        (((dsi_hw_ops).reset_cmd_fifo).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        if (((((flags) as u64)) & ((128 as u64)))) != 0 {
            if (((*(dsi_ctrl)).version) < ((((3 as i32)) as u32))) {
                (((dsi_hw_ops).soft_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
            }
            (*(dsi_ctrl)).cmd_len = (0 as u32);
        }
    }
}

// source line 1594
unsafe extern "C" fn dsi_message_tx(mut dsi_ctrl: *mut dsi_ctrl, mut cmd_desc: *mut dsi_cmd_desc, mut do_peripheral_flush: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut packet: mipi_dsi_packet = core::mem::zeroed::<mipi_dsi_packet>();
    let mut cmd: dsi_ctrl_cmd_dma_fifo_info = core::mem::zeroed::<dsi_ctrl_cmd_dma_fifo_info>();
    let mut cmd_mem: dsi_ctrl_cmd_dma_info = core::mem::zeroed::<dsi_ctrl_cmd_dma_info>();
    let mut msg: *const mipi_dsi_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *const mipi_dsi_msg);
    let mut length: u32 = 0 as u32;
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cnt: u32 = 0 as u32;
    let mut cmdbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut flags: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_error: {
        '__lbl_kickoff: {
            rc = (0 as i32);
            length = (0 as u32);
            buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            cnt = (0 as u32);
            msg = (((((&raw mut (*(cmd_desc)).msg)) as *mut mipi_dsi_msg)) as *const mipi_dsi_msg);
            flags = (((&raw mut (*(cmd_desc)).ctrl_flags)) as *mut u32);
            rc = dsi_message_validate_tx_mode(dsi_ctrl, (((*(msg)).tx_len) as u32), flags);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Cmd tx validation failed, cannot transfer cmd\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_message_tx\0".as_ptr()) as *const u8), (1620 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), (*(flags)), (*(dsi_ctrl)).cmd_len, (3235823343 as u32));
            if ((((((*(flags))) as u64)) & ((128 as u64)))) != 0 {
                (cmd_mem).offset = (*(dsi_ctrl)).cmd_buffer_iova;
                (cmd_mem).en_broadcast = ((if ((((((*(flags))) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (cmd_mem).is_master = ((if ((((((*(flags))) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (cmd_mem).use_lpm = ((if ((((((*(msg)).flags) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (cmd_mem).datatype = (*(msg)).r#type;
                (cmd_mem).length = (((*(msg)).tx_len) as u32);
                (*(dsi_ctrl)).cmd_len = (((*(msg)).tx_len) as u32);
                memcpy((*(dsi_ctrl)).vaddr, (*(msg)).tx_buf, (*(msg)).tx_len);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: non-embedded mode , size of command =%zd\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (*(msg)).tx_len);
                break '__lbl_kickoff;
            }
            rc = mipi_dsi_create_packet((((&raw mut (packet))) as *mut mipi_dsi_packet), msg);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to create message packet, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
            rc = dsi_ctrl_copy_and_pad_cmd(dsi_ctrl, (((((&raw mut (packet))) as *mut mipi_dsi_packet)) as *const mipi_dsi_packet), (((&raw mut (buffer))) as *mut *mut u8), (((&raw mut (length))) as *mut u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to copy message, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
            if ((((((((*(flags))) as u64)) & ((32 as u64)))) != 0) && (((((((*(flags))) as u64)) & ((2 as u64)))) != 0)) {
                if (((((((*(dsi_ctrl)).cmd_len).wrapping_add(length))) > ((((240 as i32)) as u32)))) && ((!(((((((*(flags))) as u64)) & ((64 as u64)))) != 0)))) {
                    { let __lp = (flags) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as u64)) as u32))); *__lp = __nv; __nv };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_message_tx\0".as_ptr()) as *const u8), (1666 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (*(flags)), (3235823343 as u32));
                }
            }
            if ((((((*(flags))) as u64)) & ((64 as u64)))) != 0 {
                { let __lp = (((buffer).wrapping_offset(((3 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u8))); *__lp = __nv; __nv };
            }
            if ((((((*(flags))) as u64)) & ((32 as u64)))) != 0 {
                (cmd_mem).offset = (*(dsi_ctrl)).cmd_buffer_iova;
                (cmd_mem).en_broadcast = ((if ((((((*(flags))) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (cmd_mem).is_master = ((if ((((((*(flags))) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                (cmd_mem).use_lpm = ((if ((((((*(msg)).flags) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                cmdbuf = (((*(dsi_ctrl)).vaddr) as *mut u8);
                {
                    cnt = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                        if !(((cnt) < (length))) { break '__kf_loop_1; }
                        (*(cmdbuf).wrapping_offset(((((*(dsi_ctrl)).cmd_len).wrapping_add(cnt))) as isize)) = (*(buffer).wrapping_offset((cnt) as isize));
                    }
                }
                { let __lp = ((&raw mut (*(dsi_ctrl)).cmd_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(length); *__lp = __nv; __nv };
                msm_gem_sync((*(dsi_ctrl)).tx_cmd_buf);
                if ((((((*(flags))) as u64)) & ((64 as u64)))) != 0 {
                    (cmd_mem).length = (*(dsi_ctrl)).cmd_len;
                    (*(dsi_ctrl)).cmd_len = (0 as u32);
                } else {
                    break '__lbl_error;
                }
            } else {
                if ((((((*(flags))) as u64)) & ((16 as u64)))) != 0 {
                    (cmd).command = ((buffer) as *mut u32);
                    (cmd).size = length;
                    (cmd).en_broadcast = ((if ((((((*(flags))) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                    (cmd).is_master = ((if ((((((*(flags))) as u64)) & ((4 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                    (cmd).use_lpm = ((if ((((((*(msg)).flags) as u64)) & ((2 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
                }
            }
        } // label: kickoff
        dsi_kickoff_msg_tx(dsi_ctrl, msg, (((&raw mut (cmd))) as *mut dsi_ctrl_cmd_dma_fifo_info), (((&raw mut (cmd_mem))) as *mut dsi_ctrl_cmd_dma_info), (*(flags)), do_peripheral_flush);
    } // label: error
    if !(buffer).is_null() {
        devm_kfree((((&raw mut (*((*(dsi_ctrl)).pdev)).dev)) as *mut device), ((buffer) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 1717
unsafe extern "C" fn dsi_set_max_return_size(mut dsi_ctrl: *mut dsi_ctrl, mut rx_cmd: *mut dsi_cmd_desc, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rx_msg: *const mipi_dsi_msg = (((((&raw mut (*(rx_cmd)).msg)) as *mut mipi_dsi_msg)) as *const mipi_dsi_msg);
    let mut tx: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = ((((size) & ((((255 as i32)) as u32)))) as u8);
__init[1] = ((((size) >> (((8 as i32)) as u32))) as u8);
__init };
    let mut dflags: u16 = (*(rx_msg)).flags;
    let mut cmd: dsi_cmd_desc = { let mut __init: dsi_cmd_desc = core::mem::zeroed();
__init.msg.channel = (*(rx_msg)).channel;
__init.msg.r#type = (((55 as i32)) as u8);
__init.msg.tx_len = (((2 as i32)) as u64);
__init.msg.tx_buf = (((((&raw mut (tx))) as *mut u8)) as *const core::ffi::c_void);
__init.msg.flags = (*(rx_msg)).flags;
__init };
    { let __old = dflags; let __nv = (__old & ((((!((8 as u64)))) as u16))); dflags = __nv; __nv };
    ((cmd).msg).flags = dflags;
    (cmd).ctrl_flags = (((32 as u64)) as u32);
    rc = dsi_message_tx(dsi_ctrl, (((&raw mut (cmd))) as *mut dsi_cmd_desc), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to send max return size packet, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
    }
    return rc;
}

// source line 1745
unsafe extern "C" fn dsi_parse_short_read1_resp(mut msg: *const mipi_dsi_msg, mut buff: *mut u8) -> i32 {
    let mut data: *mut u8 = (((*(msg)).rx_buf) as *mut u8);
    let mut read_len: i32 = (1 as i32);
    if (!(!(data).is_null())) {
        return (0 as i32);
    }
    if (((*(msg)).rx_len) >= ((((1 as i32)) as u64))) {
        (*(data).wrapping_offset(((0 as i32)) as isize)) = (*(buff).wrapping_offset(((1 as i32)) as isize));
    } else {
        read_len = (0 as i32);
    }
    return read_len;
}

// source line 1763
unsafe extern "C" fn dsi_parse_short_read2_resp(mut msg: *const mipi_dsi_msg, mut buff: *mut u8) -> i32 {
    let mut data: *mut u8 = (((*(msg)).rx_buf) as *mut u8);
    let mut read_len: i32 = (2 as i32);
    if (!(!(data).is_null())) {
        return (0 as i32);
    }
    if (((*(msg)).rx_len) >= ((((2 as i32)) as u64))) {
        (*(data).wrapping_offset(((0 as i32)) as isize)) = (*(buff).wrapping_offset(((1 as i32)) as isize));
        (*(data).wrapping_offset(((1 as i32)) as isize)) = (*(buff).wrapping_offset(((2 as i32)) as isize));
    } else {
        read_len = (0 as i32);
    }
    return read_len;
}

// source line 1783
unsafe extern "C" fn dsi_parse_long_read_resp(mut msg: *const mipi_dsi_msg, mut buff: *mut u8) -> i32 {
    if (!(!((*(msg)).rx_buf).is_null())) {
        return (0 as i32);
    }
    if ((!((*(msg)).rx_buf).is_null()) && (((*(msg)).rx_len) != 0)) {
        memcpy((*(msg)).rx_buf, (((buff).wrapping_offset(((4 as i32)) as isize)) as *const core::ffi::c_void), (*(msg)).rx_len);
    }
    return (((*(msg)).rx_len) as i32);
}

// source line 1796
unsafe extern "C" fn dsi_message_rx(mut dsi_ctrl: *mut dsi_ctrl, mut cmd_desc: *mut dsi_cmd_desc) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rd_pkt_size: u32 = 0 as u32;
    let mut total_read_len: u32 = 0 as u32;
    let mut hw_read_cnt: u32 = 0 as u32;
    let mut current_read_len: u32 = 0 as u32;
    let mut total_bytes_read: u32 = 0 as u32;
    let mut short_resp: bool = false;
    let mut read_done: bool = false;
    let mut dlen: u32 = 0 as u32;
    let mut diff: u32 = 0 as u32;
    let mut rlen: u32 = 0 as u32;
    let mut buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmd: u8 = 0 as u8;
    let mut msg: *const mipi_dsi_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *const mipi_dsi_msg);
    let mut buffer_sz: u32 = 0 as u32;
    let mut header_offset: u32 = 0 as u32;
    let mut head: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        current_read_len = (0 as u32);
        total_bytes_read = (0 as u32);
        short_resp = ((0 as i32)) != 0;
        read_done = ((0 as i32)) != 0;
        buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buffer_sz = (0 as u32);
        header_offset = (0 as u32);
        head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!(!(cmd_desc).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid command\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        msg = (((((&raw mut (*(cmd_desc)).msg)) as *mut mipi_dsi_msg)) as *const mipi_dsi_msg);
        rlen = (((*(msg)).rx_len) as u32);
        if (((*(msg)).rx_len) <= ((((2 as i32)) as u64))) {
            short_resp = ((1 as i32)) != 0;
            rd_pkt_size = (((*(msg)).rx_len) as u32);
            total_read_len = (((4 as i32)) as u32);
            buffer_sz = (((4 as i32)) as u32);
        } else {
            short_resp = ((0 as i32)) != 0;
            current_read_len = (((10 as i32)) as u32);
            if (((*(msg)).rx_len) < (((current_read_len) as u64))) {
                rd_pkt_size = (((*(msg)).rx_len) as u32);
            } else {
                rd_pkt_size = current_read_len;
            }
            total_read_len = ((current_read_len).wrapping_add((((6 as i32)) as u32)));
            buffer_sz = (((((((((4 as i32)) as u64)).wrapping_add((*(msg)).rx_len))).wrapping_add((((2 as i32)) as u64)))) as u32);
            buffer_sz = ((((buffer_sz).wrapping_add((3 as u32)))) & ((!((3 as u32)))));
            if ((buffer_sz) < ((((16 as i32)) as u32))) {
                buffer_sz = (((16 as i32)) as u32);
            }
        }
        buff = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buffer_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buffer_sz) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buff).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        head = buff;
        '__kf_loop_1: while (!(read_done)) {
            rc = dsi_set_max_return_size(dsi_ctrl, cmd_desc, rd_pkt_size);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to set max return packet size, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
            (((((*(dsi_ctrl)).hw).ops).clear_rdbk_register).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
            rc = dsi_message_tx(dsi_ctrl, cmd_desc, ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Message transmission failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
            dsi_ctrl_dma_cmd_wait_for_done(dsi_ctrl);
            if ((*(cmd_desc)).post_wait_ms) != 0 {
                usleep_range((((((*(cmd_desc)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((((((*(cmd_desc)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
            }
            dlen = (((((*(dsi_ctrl)).hw).ops).get_cmd_read_data).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), buff, total_bytes_read, total_read_len, rd_pkt_size, (((&raw mut (hw_read_cnt))) as *mut u32));
            if (!((dlen) != 0)) {
                break '__lbl_error;
            }
            if short_resp {
                break '__kf_loop_1;
            }
            if ((rlen) <= (current_read_len)) {
                diff = ((current_read_len).wrapping_sub(rlen));
                read_done = ((1 as i32)) != 0;
            } else {
                diff = (0 as u32);
                { let __old = rlen; let __nv = __old.wrapping_sub(current_read_len); rlen = __nv; __nv };
            }
            { let __old = dlen; let __nv = __old.wrapping_sub((((2 as i32)) as u32)); dlen = __nv; __nv };
            { let __old = dlen; let __nv = __old.wrapping_sub(diff); dlen = __nv; __nv };
            { let __old = buff; let __nv = __old.wrapping_offset((dlen) as isize); buff = __nv; __nv };
            { let __old = total_bytes_read; let __nv = __old.wrapping_add(dlen); total_bytes_read = __nv; __nv };
            if (!(read_done)) {
                current_read_len = (((14 as i32)) as u32);
                if ((rlen) < (current_read_len)) {
                    { let __old = rd_pkt_size; let __nv = __old.wrapping_add(rlen); rd_pkt_size = __nv; __nv };
                } else {
                    { let __old = rd_pkt_size; let __nv = __old.wrapping_add(current_read_len); rd_pkt_size = __nv; __nv };
                }
            }
        }
        buff = head;
        if ((((hw_read_cnt) < ((((16 as i32)) as u32)))) && ((!(short_resp)))) {
            header_offset = (((((16 as i32)) as u32)).wrapping_sub(hw_read_cnt));
        } else {
            header_offset = (0 as u32);
        }
        cmd = (*(buff).wrapping_offset((header_offset) as isize));
        match ((((cmd) as i32)) as i128) {
            2 => '__kf_sw_2: {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Rx ACK_ERROR 0x%x\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((cmd) as i32));
                rc = (0 as i32);
                break '__kf_sw_2;
            },
            17 | 33 => '__kf_sw_2: {
                rc = dsi_parse_short_read1_resp(msg, ((((buff).wrapping_offset((header_offset) as isize))) as *mut u8));
                break '__kf_sw_2;
            },
            18 | 34 => '__kf_sw_2: {
                rc = dsi_parse_short_read2_resp(msg, ((((buff).wrapping_offset((header_offset) as isize))) as *mut u8));
                break '__kf_sw_2;
            },
            26 | 28 => '__kf_sw_2: {
                rc = dsi_parse_long_read_resp(msg, ((((buff).wrapping_offset((header_offset) as isize))) as *mut u8));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: %s: Invalid response: 0x%x\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((cmd) as i32)) };
                rc = (0 as i32);
            },
        }
    } // label: error
    kfree(((buff) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1949
unsafe extern "C" fn dsi_enable_ulps(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut lanes: u32 = (0 as u32);
    let mut ulps_lanes: u32 = 0 as u32;
    lanes = (((*(dsi_ctrl)).host_config).common_config).data_lanes;
    rc = (((((*(dsi_ctrl)).hw).ops).wait_for_lane_idle).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), lanes);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: lanes not entering idle, skip ULPS\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return rc;
    }
    if (((!((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_request).is_some()))) || ((!((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_exit).is_some())))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: DSI controller ULPS ops not present\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return (0 as i32);
    }
    if (!(dsi_is_type_cphy((((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg)))) {
        { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    }
    ((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_request).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), lanes);
    ulps_lanes = ((((((*(dsi_ctrl)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    if ((((lanes) & (ulps_lanes))) != (lanes)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to enter ULPS, request=0x%x, actual=0x%x\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), lanes, ulps_lanes);
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1984
unsafe extern "C" fn dsi_disable_ulps(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ulps_lanes: u32 = 0 as u32;
    let mut lanes: u32 = (0 as u32);
    (((((*(dsi_ctrl)).hw).ops).clear_phy0_ln_err).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    if (((!((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_request).is_some()))) || ((!((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_exit).is_some())))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: DSI controller ULPS ops not present\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return (0 as i32);
    }
    lanes = (((*(dsi_ctrl)).host_config).common_config).data_lanes;
    if (!(dsi_is_type_cphy((((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg)))) {
        { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    }
    ulps_lanes = ((((((*(dsi_ctrl)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    if ((((lanes) & (ulps_lanes))) != (lanes)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Mismatch between lanes in ULPS\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
    }
    { let __old = lanes; let __nv = (__old & (ulps_lanes)); lanes = __nv; __nv };
    ((((((*(dsi_ctrl)).hw).ops).ulps_ops).ulps_exit).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), lanes);
    ulps_lanes = ((((((*(dsi_ctrl)).hw).ops).ulps_ops).get_lanes_in_ulps).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    if (((ulps_lanes) & (lanes))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Lanes (0x%x) stuck in ULPS\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ulps_lanes);
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 2020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_toggle_error_interrupt_status(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) {
    if (!(enable)) {
        (((((*(dsi_ctrl)).hw).ops).enable_error_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (0 as u64));
    } else {
        if ((((((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32)))) && ((!(((((*(dsi_ctrl)).host_config).u).video_engine).bllp_lp11_en))))) && ((!(((((*(dsi_ctrl)).host_config).u).video_engine).eof_bllp_lp11_en)))) {
            (((((*(dsi_ctrl)).hw).ops).enable_error_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((16711840 as i32)) as u64));
        } else {
            (((((*(dsi_ctrl)).hw).ops).enable_error_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((16711904 as i32)) as u64));
        }
    }
}

// source line 2034
unsafe extern "C" fn dsi_ctrl_drv_state_init(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut splash_enabled: bool = ((0 as i32)) != 0;
    let mut state: *mut dsi_ctrl_state_info = (((&raw mut (*(dsi_ctrl)).current_state)) as *mut dsi_ctrl_state_info);
    if (!(splash_enabled)) {
        (*(state)).power_state = (0 as u32);
        (*(state)).cmd_engine_state = (0 as u32);
        (*(state)).vid_engine_state = (0 as u32);
    }
    return rc;
}

// source line 2049
unsafe extern "C" fn dsi_ctrl_buffer_deinit(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    if !((*(dsi_ctrl)).tx_cmd_buf).is_null() {
        aspace = dsi_ctrl_get_aspace(dsi_ctrl, (0 as i32));
        if (!(!(aspace).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get address space\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((12 as i32)).wrapping_neg();
        }
        msm_gem_put_iova((*(dsi_ctrl)).tx_cmd_buf, aspace);
        mutex_lock((((&raw mut (*((((*((*(dsi_ctrl)).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
        msm_gem_free_object((*(dsi_ctrl)).tx_cmd_buf);
        mutex_unlock((((&raw mut (*((((*((*(dsi_ctrl)).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
        (*(dsi_ctrl)).tx_cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
    }
    return (0 as i32);
}

// source line 2072
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_buffer_init(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut iova: u64 = 0 as u64;
    let mut aspace: *mut msm_gem_address_space = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
    '__lbl_error: {
        rc = (0 as i32);
        iova = (0 as u64);
        aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
        aspace = dsi_ctrl_get_aspace(dsi_ctrl, (0 as i32));
        if (!(!(aspace).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get address space\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((12 as i32)).wrapping_neg();
        }
        (*(dsi_ctrl)).tx_cmd_buf = msm_gem_new((*(dsi_ctrl)).drm_dev, (((4096 as i32)) as u32), (((262144 as i32)) as u32));
        if __kforge_is_err((((*(dsi_ctrl)).tx_cmd_buf) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(dsi_ctrl)).tx_cmd_buf) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to allocate gem, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            (*(dsi_ctrl)).tx_cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object);
            break '__lbl_error;
        }
        (*(dsi_ctrl)).cmd_buffer_size = (((4096 as i32)) as u32);
        rc = msm_gem_get_iova((*(dsi_ctrl)).tx_cmd_buf, aspace, (((&raw mut (iova))) as *mut u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get iova, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            dsi_ctrl_buffer_deinit(dsi_ctrl);
            break '__lbl_error;
        }
        if (((iova) & ((((7 as i32)) as u64)))) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Tx command buffer is not 8 byte aligned\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            rc = ((524 as i32)).wrapping_neg();
            dsi_ctrl_buffer_deinit(dsi_ctrl);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 2114
unsafe extern "C" fn dsi_enable_io_clamp(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool, mut ulps_enabled: bool) -> i32 {
    let mut lanes: u32 = (0 as u32);
    if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))) {
        lanes = (((*(dsi_ctrl)).host_config).common_config).data_lanes;
    }
    { let __old = lanes; let __nv = (__old | ((((16 as i32)) as u32))); lanes = __nv; __nv };
    if enable {
        (((((*(dsi_ctrl)).hw).ops).clamp_enable).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), lanes, ulps_enabled);
    } else {
        (((((*(dsi_ctrl)).hw).ops).clamp_disable).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), lanes, ulps_enabled);
    }
    return (0 as i32);
}

// source line 2134
unsafe extern "C" fn dsi_ctrl_dts_parse(mut dsi_ctrl: *mut dsi_ctrl, mut of_node: *mut device_node) -> i32 {
    let mut index: u32 = (0 as u32);
    let mut frame_threshold_time_us: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!(of_node).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: invalid dsi_ctrl:%d or of_node:%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((((dsi_ctrl) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl)))) as i32), ((((of_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (index))) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: cell index not set, default to 0\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        index = (0 as u32);
    }
    (*(dsi_ctrl)).cell_index = index;
    (*(dsi_ctrl)).name = ((of_get_property(((of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!((*(dsi_ctrl)).name).is_null())) {
        (*(dsi_ctrl)).name = ((b"MDSS DSI CTRL\0".as_ptr()) as *const u8);
    }
    (*(dsi_ctrl)).null_insertion_enabled = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,null-insertion-enabled\0".as_ptr()) as *const u8));
    (*(dsi_ctrl)).split_link_supported = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,split-link-supported\0".as_ptr()) as *const u8));
    (*(dsi_ctrl)).phy_pll_bypass = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,dsi-phy-pll-bypass\0".as_ptr()) as *const u8));
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"frame-threshold-time-us\0".as_ptr()) as *const u8), (((&raw mut (frame_threshold_time_us))) as *mut u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: frame-threshold-time not specified, defaulting\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        frame_threshold_time_us = (((2666 as i32)) as u32);
    }
    (*(dsi_ctrl)).frame_threshold_time_us = frame_threshold_time_us;
    (*(dsi_ctrl)).dsi_ctrl_shared = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,dsi-ctrl-shared\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 2181
unsafe extern "C" fn dsi_ctrl_dev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut item: *mut dsi_ctrl_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl_list_item);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut version: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        '__lbl_fail_supplies: {
            '__lbl_fail_clks: {
                rc = (0 as i32);
                id = of_match_node((((&raw const (msm_dsi_of_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
                if (!(!(id).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                version = (*((((*(id)).data) as *mut u32)));
                item = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (24u64), (3264 as u32))) as *mut dsi_ctrl_list_item);
                if (!(!(item).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                dsi_ctrl = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (1976u64), (3264 as u32))) as *mut dsi_ctrl);
                if (!(!(dsi_ctrl).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                (*(dsi_ctrl)).version = version;
                ((*(dsi_ctrl)).irq_info).irq_num = ((1 as i32)).wrapping_neg();
                ((*(dsi_ctrl)).irq_info).irq_stat_mask = (0 as u32);
                {
                    {
                        __init_work((((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct))).func = Some(dsi_ctrl_post_cmd_transfer_work);
                    }
                }
                atomic_set((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t), (0 as i32));
                {
                    spinlock_check((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock));
                    (*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                rc = dsi_ctrl_dts_parse(dsi_ctrl, ((*(pdev)).dev).of_node);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: dts parse failed, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_fail;
                }
                rc = dsi_ctrl_init_regmap(pdev, dsi_ctrl);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to parse register information, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_fail;
                }
                rc = dsi_ctrl_supplies_init(pdev, dsi_ctrl);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to parse voltage supplies, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_fail;
                }
                rc = dsi_ctrl_clocks_init(pdev, dsi_ctrl);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to parse clock information, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_fail_supplies;
                }
                rc = dsi_catalog_ctrl_setup((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).version, (*(dsi_ctrl)).cell_index, (*(dsi_ctrl)).phy_pll_bypass, (*(dsi_ctrl)).null_insertion_enabled);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Catalog does not support version (%d)\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (*(dsi_ctrl)).version);
                    break '__lbl_fail_clks;
                }
                (*(item)).ctrl = dsi_ctrl;
                sde_dbg_dsi_ctrl_register(((*(dsi_ctrl)).hw).base, (*(dsi_ctrl)).name);
                mutex_lock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
                list_add((((&raw mut (*(item)).list)) as *mut list_head), (((&raw mut (dsi_ctrl_list))) as *mut list_head));
                mutex_unlock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
                {
                    __mutex_init((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex), ((b"&dsi_ctrl->ctrl_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                }
                (*(dsi_ctrl)).secure_mode = ((0 as i32)) != 0;
                (*(dsi_ctrl)).pdev = pdev;
                platform_set_drvdata(pdev, ((dsi_ctrl) as *mut core::ffi::c_void));
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: %s: Probe successful\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).name);
                return (0 as i32);
            } // label: fail_clks
            dsi_ctrl_clocks_deinit(dsi_ctrl);
        } // label: fail_supplies
        dsi_ctrl_supplies_deinit(dsi_ctrl);
    } // label: fail
    return rc;
    0 as i32
}

// source line 2272
unsafe extern "C" fn dsi_ctrl_dev_remove(mut pdev: *mut platform_device) {
    let mut rc: i32 = (0 as i32);
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    dsi_ctrl = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dsi_ctrl);
    mutex_lock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_ctrl_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_ctrl_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_ctrl_list_item = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl_list_item) };
            if (((*(n)).ctrl) == (dsi_ctrl)) {
                list_del((((&raw mut (*(n)).list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    dsi_ctrl_isr_configure(dsi_ctrl, ((0 as i32)) != 0);
    rc = dsi_ctrl_supplies_deinit(dsi_ctrl);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to deinitialize voltage supplies, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
    }
    rc = dsi_ctrl_clocks_deinit(dsi_ctrl);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to deinitialize clocks, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
    }
    atomic_set((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t), (0 as i32));
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((dsi_ctrl) as *const core::ffi::c_void));
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 2326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_get_io_resources(mut io_res: *mut msm_io_res) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dsi_ctrl: *mut dsi_ctrl_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl_list_item);
    mutex_lock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    {
        dsi_ctrl = { {
}
((((((((*((((&raw mut (dsi_ctrl_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl_list_item) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dsi_ctrl_list_item = { {
}
(((((((((*(dsi_ctrl)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl_list_item) }; dsi_ctrl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(dsi_ctrl)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (dsi_ctrl_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rc = msm_dss_get_io_mem((*((*(dsi_ctrl)).ctrl)).pdev, (((&raw mut (*(io_res)).mem)) as *mut list_head));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to get io mem, rc = %d\n\0".as_ptr()) as *const u8), (if !((*(dsi_ctrl)).ctrl).is_null() { (*((*(dsi_ctrl)).ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                return rc;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    return rc;
}

// source line 2355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_check_resource(mut of_node: *mut device_node) -> bool {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    mutex_lock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_ctrl_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_ctrl_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_ctrl_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl_list_item);
            n = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl_list_item) };
            if (((!(!((*(n)).ctrl).is_null()))) || ((!(!((*((*(n)).ctrl)).pdev).is_null())))) {
                break '__kf_loop_1;
            }
            if ((((*((*((*(n)).ctrl)).pdev)).dev).of_node) == (of_node)) {
                ctrl = (*(n)).ctrl;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    return ((if !(ctrl).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 2388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_get(mut of_node: *mut device_node) -> *mut dsi_ctrl {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    mutex_lock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    {
        { { let __v: *mut list_head = (*((((&raw mut (dsi_ctrl_list))) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (dsi_ctrl_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut n: *mut dsi_ctrl_list_item = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl_list_item);
            n = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_ctrl_list_item) };
            if ((((*((*((*(n)).ctrl)).pdev)).dev).of_node) == (of_node)) {
                ctrl = (*(n)).ctrl;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (dsi_ctrl_list_lock))) as *mut mutex));
    if (!(!(ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Device with of node not found rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((517 as i32)).wrapping_neg());
        ctrl = ((__kforge_err_ptr((((((517 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dsi_ctrl);
        return ctrl;
    }
    mutex_lock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
    if ((((((((*(ctrl)).dsi_ctrl_shared) as i32)) != 0) && ((((*(ctrl)).refcount) == ((((2 as i32)) as u32)))))) || ((((!((*(ctrl)).dsi_ctrl_shared))) && ((((*(ctrl)).refcount) == ((((1 as i32)) as u32))))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Device in use\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        mutex_unlock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
        ctrl = ((__kforge_err_ptr((((((16 as i32)).wrapping_neg()) as i64)) as i64)) as *mut dsi_ctrl);
        return ctrl;
    }
    { let __lp = ((&raw mut (*(ctrl)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
    return ctrl;
}

// source line 2433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_put(mut dsi_ctrl: *mut dsi_ctrl) {
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if (((*(dsi_ctrl)).refcount) == ((0 as u32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Unbalanced %s call\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((b"dsi_ctrl_put\0".as_ptr()) as *const u8));
    } else {
        { let __lp = ((&raw mut (*(dsi_ctrl)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 2455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_drv_init(mut dsi_ctrl: *mut dsi_ctrl, mut parent: *mut dentry) -> i32 {
    let mut dbg_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_drv_state_init(dsi_ctrl);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to initialize driver state, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        rc = dsi_ctrl_debugfs_init(dsi_ctrl, parent);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to init debug fs, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        snprintf((((&raw mut (dbg_name))) as *mut u8), (((32 as i32)) as u64), ((b"dsi%d_ctrl\0".as_ptr()) as *const u8), (*(dsi_ctrl)).cell_index);
        sde_dbg_reg_register_base((((((&raw mut (dbg_name))) as *mut u8)) as *const u8), ((*(dsi_ctrl)).hw).base, msm_iomap_size((*(dsi_ctrl)).pdev, ((b"dsi_ctrl\0".as_ptr()) as *const u8)), msm_get_phys_addr((*(dsi_ctrl)).pdev, ((b"dsi_ctrl\0".as_ptr()) as *const u8)), (32 as u64));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_drv_deinit(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    rc = dsi_ctrl_debugfs_deinit(dsi_ctrl);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to release debugfs root, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
    }
    rc = dsi_ctrl_buffer_deinit(dsi_ctrl);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to free cmd buffers, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 2522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_clk_cb_register(mut dsi_ctrl: *mut dsi_ctrl, mut clk_cb: *mut clk_ctrl_cb) -> i32 {
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!(clk_cb).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    ((*(dsi_ctrl)).clk_cb).r#priv = (*(clk_cb)).r#priv;
    ((*(dsi_ctrl)).clk_cb).dsi_clk_cb = (*(clk_cb)).dsi_clk_cb;
    return (0 as i32);
}

// source line 2547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_phy_sw_reset(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((7 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        (((((*(dsi_ctrl)).hw).ops).phy_sw_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: PHY soft reset done\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        dsi_ctrl_update_state(dsi_ctrl, (((7 as i32)) as u32), (0 as u32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_async_timing_update(mut dsi_ctrl: *mut dsi_ctrl, mut timing: *mut dsi_mode_info) -> i32 {
    let mut host_mode: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || ((!(!(timing).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((8 as i32)) as u32), (((1 as i32)) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_exit;
        }
        host_mode = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
        memcpy(((host_mode) as *mut core::ffi::c_void), ((timing) as *const core::ffi::c_void), (152u64));
        (((((*(dsi_ctrl)).hw).ops).set_timing_db).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
        (((((*(dsi_ctrl)).hw).ops).set_video_timing).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config));
    } // label: exit
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_timing_db_update(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool, mut pf_time_in_us: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid dsi_ctrl\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((8 as i32)) as u32), (((1 as i32)) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_exit;
        }
        if ((pf_time_in_us) > ((((2000 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Programmable fetch time check failed, pf_time_in_us=%u\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), pf_time_in_us);
            pf_time_in_us = (((2000 as i32)) as u32);
        }
        usleep_range(((pf_time_in_us) as u64), ((((pf_time_in_us).wrapping_add((((10 as i32)) as u32)))) as u64));
        (((((*(dsi_ctrl)).hw).ops).set_timing_db).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), enable);
    } // label: exit
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_timing_setup(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))) {
        (((((*(dsi_ctrl)).hw).ops).cmd_engine_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (((&raw mut (((*(dsi_ctrl)).host_config).u).cmd_engine)) as *mut dsi_cmd_engine_cfg));
        (((((*(dsi_ctrl)).hw).ops).setup_cmd_stream).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (0 as u32), (((&raw mut (*(dsi_ctrl)).roi)) as *mut dsi_rect));
        (((((*(dsi_ctrl)).hw).ops).cmd_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
    } else {
        (((((*(dsi_ctrl)).hw).ops).video_engine_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (((&raw mut (((*(dsi_ctrl)).host_config).u).video_engine)) as *mut dsi_video_engine_cfg));
        (((((*(dsi_ctrl)).hw).ops).set_video_timing).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config));
        (((((*(dsi_ctrl)).hw).ops).video_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 2702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_setup(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = dsi_ctrl_timing_setup(dsi_ctrl);
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).setup_lane_map).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).lane_map)) as *mut dsi_lane_map));
    (((((*(dsi_ctrl)).hw).ops).host_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg));
    (((((*(dsi_ctrl)).hw).ops).enable_status_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (0 as u32));
    dsi_ctrl_toggle_error_interrupt_status(dsi_ctrl, ((1 as i32)) != 0);
    (((((*(dsi_ctrl)).hw).ops).ctrl_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 2727
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_roi(mut dsi_ctrl: *mut dsi_ctrl, mut roi: *mut dsi_rect, mut changed: *mut bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(dsi_ctrl).is_null()))) || ((!(!(roi).is_null()))))) || ((!(!(changed).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if (((!(dsi_rect_is_equal((((&raw mut (*(dsi_ctrl)).roi)) as *mut dsi_rect), roi)))) || (((((*(dsi_ctrl)).modeupdated) as i32)) != 0)) {
        (*(changed)) = ((1 as i32)) != 0;
        memcpy((((((&raw mut (*(dsi_ctrl)).roi)) as *mut dsi_rect)) as *mut core::ffi::c_void), ((roi) as *const core::ffi::c_void), (8u64));
        (*(dsi_ctrl)).modeupdated = ((0 as i32)) != 0;
    } else {
        (*(changed)) = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 2758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_config_clk_gating(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool, mut clk_selection: u32) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(dsi_ctrl)).hw).ops).config_clk_gating).is_some() {
        (((((*(dsi_ctrl)).hw).ops).config_clk_gating).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), enable, clk_selection);
    }
    return (0 as i32);
}

// source line 2781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_phy_reset_config(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(dsi_ctrl)).hw).ops).phy_reset_config).is_some() {
        (((((*(dsi_ctrl)).hw).ops).phy_reset_config).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), enable);
    }
    return (0 as i32);
}

// source line 2794
unsafe extern "C" fn dsi_ctrl_check_for_spurious_error_interrupts(mut dsi_ctrl: *mut dsi_ctrl) -> bool {
    let mut intr_check_interval: u64 = msecs_to_jiffies((((1000 as i32)) as u32));
    let mut interrupt_threshold: u32 = (((15 as i32)) as u32);
    let mut jiffies_now: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid DSI controller structure\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((0 as i32)) != 0;
    }
    if (((*(dsi_ctrl)).jiffies_start) == ((0 as u64))) {
        (*(dsi_ctrl)).jiffies_start = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
    }
    { let __lp = ((&raw mut (*(dsi_ctrl)).error_interrupt_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((jiffies_now).wrapping_sub((*(dsi_ctrl)).jiffies_start))) < (intr_check_interval)) {
        if (((*(dsi_ctrl)).error_interrupt_count) > (interrupt_threshold)) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_check_for_spurious_error_interrupts\0".as_ptr()) as *const u8), (2815 as i32), (2 as i32), (*(dsi_ctrl)).cell_index, (*(dsi_ctrl)).error_interrupt_count, interrupt_threshold, (3235823343 as u32));
            return ((1 as i32)) != 0;
        }
    } else {
        (*(dsi_ctrl)).jiffies_start = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
        (*(dsi_ctrl)).error_interrupt_count = (((1 as i32)) as u32);
    }
    return ((0 as i32)) != 0;
}

// source line 2825
unsafe extern "C" fn dsi_ctrl_handle_error_status(mut dsi_ctrl: *mut dsi_ctrl, mut error: u64) {
    let mut cb_info: dsi_event_cb_info = ((*(dsi_ctrl)).irq_info).irq_err_cb;
    if ((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).is_some() {
        (((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((0 as i32)) != 0);
    }
    if ((((*(dsi_ctrl)).hw).ops).clear_error_status).is_some() {
        (((((*(dsi_ctrl)).hw).ops).clear_error_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), error);
    }
    if (((error) & ((((50335232 as i32)) as u64)))) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dsi_ctrl_handle_error_status\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[%s] dsi PHY contention error: 0x%lx\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).name, error) };
}
 };
    }
    if ((((((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32)))) && ((!(((((*(dsi_ctrl)).host_config).u).video_engine).bllp_lp11_en))))) && ((!(((((*(dsi_ctrl)).host_config).u).video_engine).eof_bllp_lp11_en)))) {
        { let __old = error; let __nv = (__old & ((((!((64 as u32)))) as u64))); error = __nv; __nv };
    }
    if (((error) & ((((224 as i32)) as u64)))) != 0 {
        if (((error) & ((((160 as i32)) as u64)))) != 0 {
            if ((cb_info).event_cb).is_some() {
                (cb_info).event_idx = (((3 as i32)) as u32);
                (((cb_info).event_cb).unwrap_unchecked())((cb_info).event_usr_ptr, (cb_info).event_idx, (*(dsi_ctrl)).cell_index, (0 as u32), (0 as u32), (0 as u32), (0 as u32));
            }
        }
    }
    if (((error) & ((((983040 as i32)) as u64)))) != 0 {
        let mut mask: u32 = (0 as u32);
        if ((((*(dsi_ctrl)).hw).ops).get_error_mask).is_some() {
            mask = (((((*(dsi_ctrl)).hw).ops).get_error_mask).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        }
        if ((((cb_info).event_cb).is_some()) && ((!((((mask) & ((((983040 as i32)) as u32)))) != 0)))) {
            (cb_info).event_idx = (((1 as i32)) as u32);
            (((cb_info).event_cb).unwrap_unchecked())((cb_info).event_usr_ptr, (cb_info).event_idx, (*(dsi_ctrl)).cell_index, (0 as u32), (0 as u32), (0 as u32), (0 as u32));
        }
    }
    if (((error) & ((((15728640 as i32)) as u64)))) != 0 {
        if ((cb_info).event_cb).is_some() {
            (cb_info).event_idx = (((2 as i32)) as u32);
            (((cb_info).event_cb).unwrap_unchecked())((cb_info).event_usr_ptr, (cb_info).event_idx, (*(dsi_ctrl)).cell_index, (0 as u32), (0 as u32), (0 as u32), (0 as u32));
        }
    }
    if (((error) & ((256 as u64)))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: dsi PLL unlock error: 0x%lx\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), error);
    }
    if (((error) & ((((15 as i32)) as u64)))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: ack error: 0x%lx\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), error);
    }
    if (((((dsi_ctrl_check_for_spurious_error_interrupts(dsi_ctrl)) as i32)) != 0) && (((((*(dsi_ctrl)).esd_check_underway) as i32)) != 0)) {
        (((((*(dsi_ctrl)).hw).ops).soft_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        return;
    }
    if ((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).is_some() {
        (((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
    }
}

// source line 2924
unsafe extern "C" fn dsi_ctrl_isr(mut irq: i32, mut ptr: *mut core::ffi::c_void) -> u32 {
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut cb_info: dsi_event_cb_info = core::mem::zeroed::<dsi_event_cb_info>();
    let mut flags: u64 = 0 as u64;
    let mut status: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut errors: u64 = (0 as u64);
    if (!(!(ptr).is_null())) {
        return (0 as u32);
    }
    dsi_ctrl = ((ptr) as *mut dsi_ctrl);
    if ((((*(dsi_ctrl)).hw).ops).get_interrupt_status).is_some() {
        status = (((((*(dsi_ctrl)).hw).ops).get_interrupt_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    }
    if ((((*(dsi_ctrl)).hw).ops).get_error_status).is_some() {
        errors = (((((*(dsi_ctrl)).hw).ops).get_error_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    }
    if ((((*(dsi_ctrl)).hw).ops).clear_interrupt_status).is_some() {
        (((((*(dsi_ctrl)).hw).ops).clear_interrupt_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (0 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_isr\0".as_ptr()) as *const u8), (2948 as i32), (2 as i32), (*(dsi_ctrl)).cell_index, status, errors, (3235823343 as u32));
    if (((status) & ((((1024 as i32)) as u32)))) != 0 {
        dsi_ctrl_handle_error_status(dsi_ctrl, errors);
    }
    if (((status) & ((((1 as i32)) as u32)))) != 0 {
        if (*(dsi_ctrl)).enable_cmd_dma_stats {
            let mut reg: u32 = (((((*(dsi_ctrl)).hw).ops).log_line_count).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).cmd_mode);
            atomic_set((((&raw mut (*(dsi_ctrl)).cmd_success_line)) as *mut atomic_t), ((((reg) & ((((65535 as i32)) as u32)))) as i32));
            atomic_set((((&raw mut (*(dsi_ctrl)).cmd_success_frame)) as *mut atomic_t), ((((((reg) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)))) as i32));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_isr\0".as_ptr()) as *const u8), (2962 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (*(dsi_ctrl)).cmd_success_line, (*(dsi_ctrl)).cmd_success_frame, (3235823343 as u32));
        }
        atomic64_set((((&raw mut (*(dsi_ctrl)).cmd_success_ts)) as *mut atomic64_t), ktime_get());
        atomic_set((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t), (1 as i32));
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (0 as u32));
        complete_all((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_dma_done)) as *mut completion));
    }
    if (((status) & ((((64 as i32)) as u32)))) != 0 {
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (((6 as i32)) as u32));
        complete_all((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_frame_done)) as *mut completion));
    }
    if (((status) & ((((16 as i32)) as u32)))) != 0 {
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (((4 as i32)) as u32));
        complete_all((((&raw mut ((*(dsi_ctrl)).irq_info).vid_frame_done)) as *mut completion));
    }
    if (((status) & ((((32 as i32)) as u32)))) != 0 {
        let mut fifo_overflow_mask: u32 = (983040 as u32);
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (((5 as i32)) as u32));
        complete_all((((&raw mut ((*(dsi_ctrl)).irq_info).bta_done)) as *mut completion));
        if ((((*(dsi_ctrl)).hw).ops).clear_error_status).is_some() {
            (((((*(dsi_ctrl)).hw).ops).clear_error_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((fifo_overflow_mask) as u64));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !((((status) != 0) && (((i) < ((((11 as i32)) as u32)))))) { break '__kf_loop_1; }
            if (((status) & ((((1 as i32)) as u32)))) != 0 {
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                cb_info = (*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_cb)) as *mut dsi_event_cb_info)).wrapping_offset((i) as isize));
                spin_unlock_irqrestore((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock), flags);
                if ((cb_info).event_cb).is_some() {
                    (((cb_info).event_cb).unwrap_unchecked())((cb_info).event_usr_ptr, (cb_info).event_idx, (*(dsi_ctrl)).cell_index, ((irq) as u32), (0 as u32), (0 as u32), (0 as u32));
                }
            }
            { let __old = status; let __nv = (__old >> (((1 as i32)) as u32)); status = __nv; __nv };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3021
unsafe extern "C" fn _dsi_ctrl_setup_isr(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut irq_num: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(dsi_ctrl)).irq_info).irq_num) != (((1 as i32)).wrapping_neg())) {
        return (0 as i32);
    }
    init_completion((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_dma_done)) as *mut completion));
    init_completion((((&raw mut ((*(dsi_ctrl)).irq_info).vid_frame_done)) as *mut completion));
    init_completion((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_frame_done)) as *mut completion));
    init_completion((((&raw mut ((*(dsi_ctrl)).irq_info).bta_done)) as *mut completion));
    irq_num = platform_get_irq((*(dsi_ctrl)).pdev, (0 as u32));
    if ((irq_num) < ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to get IRQ number, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), irq_num);
        rc = irq_num;
    } else {
        rc = devm_request_threaded_irq((((&raw mut (*((*(dsi_ctrl)).pdev)).dev)) as *mut device), ((irq_num) as u32), Some(dsi_ctrl_isr), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), (0 as u64), ((b"dsi_ctrl\0".as_ptr()) as *const u8), ((dsi_ctrl) as *mut core::ffi::c_void));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to request IRQ, %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        } else {
            ((*(dsi_ctrl)).irq_info).irq_num = irq_num;
            disable_irq_nosync(((irq_num) as u32));
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: %s: IRQ %d registered\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).name, irq_num);
        }
    }
    return rc;
}

// source line 3060
unsafe extern "C" fn _dsi_ctrl_destroy_isr(mut dsi_ctrl: *mut dsi_ctrl) {
    if (((((!(!(dsi_ctrl).is_null()))) || ((!(!((*(dsi_ctrl)).pdev).is_null()))))) || (((((*(dsi_ctrl)).irq_info).irq_num) < ((0 as i32))))) {
        return;
    }
    if ((((*(dsi_ctrl)).irq_info).irq_num) != (((1 as i32)).wrapping_neg())) {
        devm_free_irq((((&raw mut (*((*(dsi_ctrl)).pdev)).dev)) as *mut device), ((((*(dsi_ctrl)).irq_info).irq_num) as u32), ((dsi_ctrl) as *mut core::ffi::c_void));
        ((*(dsi_ctrl)).irq_info).irq_num = ((1 as i32)).wrapping_neg();
    }
}

// source line 3072
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_enable_status_interrupt(mut dsi_ctrl: *mut dsi_ctrl, mut intr_idx: u32, mut event_info: *mut dsi_event_cb_info) {
    let mut flags: u64 = 0 as u64;
    if (((((!(!(dsi_ctrl).is_null()))) || (((((*(dsi_ctrl)).irq_info).irq_num) == (((1 as i32)).wrapping_neg()))))) || (((intr_idx) >= ((((11 as i32)) as u32))))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_enable_status_interrupt\0".as_ptr()) as *const u8), (3083 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), intr_idx, ((*(dsi_ctrl)).irq_info).irq_num, ((*(dsi_ctrl)).irq_info).irq_stat_mask, (*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize)), (3235823343 as u32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize))) == ((0 as i32))) {
        if ((((*(dsi_ctrl)).irq_info).irq_stat_mask) == ((0 as u32))) {
            enable_irq(((((*(dsi_ctrl)).irq_info).irq_num) as u32));
        }
        { let __lp = ((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((intr_idx) as u32))) as u32))); *__lp = __nv; __nv };
        (((((*(dsi_ctrl)).hw).ops).enable_status_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).irq_info).irq_stat_mask);
    }
    if ((intr_idx) == ((0 as u32))) {
        (((((*(dsi_ctrl)).hw).ops).enable_status_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).irq_info).irq_stat_mask);
    }
    { let __lp = ((((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    if !(event_info).is_null() {
        (*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_cb)) as *mut dsi_event_cb_info)).wrapping_offset((intr_idx) as isize)) = (*(event_info));
    }
    spin_unlock_irqrestore((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock), flags);
}

// source line 3109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_disable_status_interrupt(mut dsi_ctrl: *mut dsi_ctrl, mut intr_idx: u32) {
    let mut flags: u64 = 0 as u64;
    if (((!(!(dsi_ctrl).is_null()))) || (((intr_idx) >= ((((11 as i32)) as u32))))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_disable_status_interrupt\0".as_ptr()) as *const u8), (3119 as i32), (2 as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), intr_idx, ((*(dsi_ctrl)).irq_info).irq_num, ((*(dsi_ctrl)).irq_info).irq_stat_mask, (*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize)), (3235823343 as u32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((*((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize))) != 0 {
        if (({ let __lp = ((((((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_refcount)) as *mut i32)).wrapping_offset((intr_idx) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            { let __lp = ((&raw mut ((*(dsi_ctrl)).irq_info).irq_stat_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((intr_idx) as u32))))) as u32))); *__lp = __nv; __nv };
            (((((*(dsi_ctrl)).hw).ops).enable_status_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).irq_info).irq_stat_mask);
            if ((((((*(dsi_ctrl)).irq_info).irq_stat_mask) == ((0 as u32)))) && (((((*(dsi_ctrl)).irq_info).irq_num) != (((1 as i32)).wrapping_neg())))) {
                disable_irq_nosync(((((*(dsi_ctrl)).irq_info).irq_num) as u32));
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut ((*(dsi_ctrl)).irq_info).irq_lock)) as *mut spinlock), flags);
}

// source line 3138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_host_timing_update(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if ((((*(dsi_ctrl)).hw).ops).host_setup).is_some() {
        (((((*(dsi_ctrl)).hw).ops).host_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg));
    }
    if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))) {
        if ((((*(dsi_ctrl)).hw).ops).cmd_engine_setup).is_some() {
            (((((*(dsi_ctrl)).hw).ops).cmd_engine_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (((&raw mut (((*(dsi_ctrl)).host_config).u).cmd_engine)) as *mut dsi_cmd_engine_cfg));
        }
        if ((((*(dsi_ctrl)).hw).ops).setup_cmd_stream).is_some() {
            (((((*(dsi_ctrl)).hw).ops).setup_cmd_stream).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_rect));
        }
    } else {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: invalid panel mode for resolution switch\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_update_host_state(mut dsi_ctrl: *mut dsi_ctrl, mut op: u32, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut state: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    if (!(!(dsi_ctrl).is_null())) {
        return rc;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    rc = dsi_ctrl_check_state(dsi_ctrl, op, state);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        return rc;
    }
    dsi_ctrl_update_state(dsi_ctrl, op, state);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_host_init(mut dsi_ctrl: *mut dsi_ctrl, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((5 as i32)) as u32), (((1 as i32)) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if (!(skip_op)) {
            (((((*(dsi_ctrl)).hw).ops).setup_lane_map).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).lane_map)) as *mut dsi_lane_map));
            (((((*(dsi_ctrl)).hw).ops).host_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg));
            if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))) {
                (((((*(dsi_ctrl)).hw).ops).cmd_engine_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (((&raw mut (((*(dsi_ctrl)).host_config).u).cmd_engine)) as *mut dsi_cmd_engine_cfg));
                (((((*(dsi_ctrl)).hw).ops).setup_cmd_stream).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_rect));
            } else {
                (((((*(dsi_ctrl)).hw).ops).video_engine_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (((&raw mut (((*(dsi_ctrl)).host_config).u).video_engine)) as *mut dsi_video_engine_cfg));
                (((((*(dsi_ctrl)).hw).ops).set_video_timing).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config));
            }
        }
        (((((*(dsi_ctrl)).hw).ops).enable_status_interrupts).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (0 as u32));
        dsi_ctrl_toggle_error_interrupt_status(dsi_ctrl, ((1 as i32)) != 0);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Host initialization complete, skip op: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((skip_op) as i32));
        dsi_ctrl_update_state(dsi_ctrl, (((5 as i32)) as u32), (((1 as i32)) as u32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_isr_configure(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) {
    if (!(!(dsi_ctrl).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if enable {
        _dsi_ctrl_setup_isr(dsi_ctrl);
    } else {
        _dsi_ctrl_destroy_isr(dsi_ctrl);
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 3294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_hs_req_sel(mut dsi_ctrl: *mut dsi_ctrl, mut sel_phy: bool) {
    if (!(!(dsi_ctrl).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).hs_req_sel).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), sel_phy);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 3304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_continuous_clk(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) {
    if (!(!(dsi_ctrl).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).set_continuous_clk).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), enable);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 3314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_soft_reset(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).soft_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Soft reset complete\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
    return (0 as i32);
}

// source line 3327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_reset(mut dsi_ctrl: *mut dsi_ctrl, mut mask: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    rc = (((((*(dsi_ctrl)).hw).ops).ctrl_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), mask);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_get_hw_version(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    rc = (((((((*(dsi_ctrl)).hw).ops).get_hw_version).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw))) as i32);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_vid_engine_en(mut dsi_ctrl: *mut dsi_ctrl, mut on: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).video_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), on);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_setup_avr(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32))) {
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        (((((*(dsi_ctrl)).hw).ops).setup_avr).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), enable);
        mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 3392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_host_deinit(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((5 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: driver state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Host deinitization complete\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        dsi_ctrl_update_state(dsi_ctrl, (((5 as i32)) as u32), (0 as u32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_update_host_config(mut ctrl: *mut dsi_ctrl, mut config: *mut dsi_host_config, mut mode: *mut dsi_display_mode, mut flags: i32, mut clk_handle: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(ctrl).is_null()))) || ((!(!(config).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_validate_panel_info(ctrl, config);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: panel validation failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if (!((((flags) & ((49 as i32)))) != 0)) {
            rc = dsi_ctrl_update_link_freqs(ctrl, config, clk_handle, mode);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to update link frequency, rc=%d\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Host config updated\n\0".as_ptr()) as *const u8), (if !(ctrl).is_null() { (*(ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        memcpy((((((&raw mut (*(ctrl)).host_config)) as *mut dsi_host_config)) as *mut core::ffi::c_void), ((config) as *const core::ffi::c_void), (320u64));
        ((*(ctrl)).mode_bounds).x = (((((((*(ctrl)).host_config).video_timing).h_active).wrapping_mul((*(ctrl)).horiz_index))) as u16);
        ((*(ctrl)).mode_bounds).y = (0 as u16);
        ((*(ctrl)).mode_bounds).w = (((((*(ctrl)).host_config).video_timing).h_active) as u16);
        ((*(ctrl)).mode_bounds).h = (((((*(ctrl)).host_config).video_timing).v_active) as u16);
        memcpy((((((&raw mut (*(ctrl)).roi)) as *mut dsi_rect)) as *mut core::ffi::c_void), (((((&raw mut (*(ctrl)).mode_bounds)) as *mut dsi_rect)) as *const core::ffi::c_void), (8u64));
        (*(ctrl)).modeupdated = ((1 as i32)) != 0;
        ((*(ctrl)).roi).x = (0 as u16);
    } // label: error
    mutex_unlock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_validate_timing(mut dsi_ctrl: *mut dsi_ctrl, mut mode: *mut dsi_mode_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!(mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 3514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_transfer_prepare(mut dsi_ctrl: *mut dsi_ctrl, mut flags: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clk_info: dsi_clk_ctrl_info = core::mem::zeroed::<dsi_clk_ctrl_info>();
    let mut mask: u32 = 0 as u32;
    '__lbl_error_disable_gdsc: {
        '__lbl_error_disable_clks: {
            rc = (0 as i32);
            mask = (((2 as u64)) as u32);
            if (!(!(dsi_ctrl).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            if (((((((flags) as u64)) & ((32 as u64)))) != 0) && ((((*(dsi_ctrl)).cmd_len) != ((0 as u32))))) {
                return rc;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_transfer_prepare\0".as_ptr()) as *const u8), (3526 as i32), ((-1i128) as i32), (4369 as i32), (*(dsi_ctrl)).cell_index, flags, (3235823343 as u32));
            rc = pm_runtime_resume_and_get((*((*(dsi_ctrl)).drm_dev)).dev);
            if ((rc) < ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable power resource %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_transfer_prepare\0".as_ptr()) as *const u8), (3532 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                return rc;
            }
            (clk_info).client = (((1 as i32)) as u32);
            (clk_info).clk_type = (((3 as i32)) as u32);
            (clk_info).clk_state = (((1 as i32)) as u32);
            rc = ((((*(dsi_ctrl)).clk_cb).dsi_clk_cb).unwrap_unchecked())(((*(dsi_ctrl)).clk_cb).r#priv, clk_info);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable clocks\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
                break '__lbl_error_disable_gdsc;
            }
            if (*(dsi_ctrl)).post_tx_queued {
                dsi_ctrl_flush_cmd_dma_queue(dsi_ctrl);
            }
            mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
            if (!((((((flags) as u64)) & ((1 as u64)))) != 0)) {
                dsi_ctrl_mask_error_status_interrupts(dsi_ctrl, mask, ((1 as i32)) != 0);
            }
            rc = dsi_ctrl_set_cmd_engine_state(dsi_ctrl, (((1 as i32)) as u32), ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable command engine: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
                break '__lbl_error_disable_clks;
            }
            mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
            return rc;
        } // label: error_disable_clks
        (clk_info).clk_state = (0 as u32);
        ((((*(dsi_ctrl)).clk_cb).dsi_clk_cb).unwrap_unchecked())(((*(dsi_ctrl)).clk_cb).r#priv, clk_info);
    } // label: error_disable_gdsc
    pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
    return rc;
    0 as i32
}

// source line 3590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_cmd_transfer(mut dsi_ctrl: *mut dsi_ctrl, mut cmd: *mut dsi_cmd_desc, mut do_peripheral_flush: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!(cmd).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if ((((((*(cmd)).ctrl_flags) as u64)) & ((1 as u64)))) != 0 {
        rc = dsi_message_rx(dsi_ctrl, cmd);
        if ((rc) <= ((0 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: read message failed read length, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
    } else {
        rc = dsi_message_tx(dsi_ctrl, cmd, do_peripheral_flush);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: command msg transfer failed, rc = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
        }
    }
    (*(cmd)).ts = atomic64_read((((((&raw mut (*(dsi_ctrl)).cmd_success_ts)) as *mut atomic64_t)) as *const atomic64_t));
    dsi_ctrl_update_state(dsi_ctrl, (((4 as i32)) as u32), (0 as u32));
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_transfer_cleanup(mut dsi_ctrl: *mut dsi_ctrl) {
    let mut rc: i32 = (0 as i32);
    let mut clk_info: dsi_clk_ctrl_info = core::mem::zeroed::<dsi_clk_ctrl_info>();
    let mut mask: u32 = (((2 as u64)) as u32);
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_transfer_cleanup\0".as_ptr()) as *const u8), (3629 as i32), ((-1i128) as i32), (4369 as i32), (*(dsi_ctrl)).cell_index, (*(dsi_ctrl)).pending_cmd_flags, (3235823343 as u32));
    rc = dsi_ctrl_set_cmd_engine_state(dsi_ctrl, (0 as u32), ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable command engine\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
    }
    if (!(((((((*(dsi_ctrl)).pending_cmd_flags) as u64)) & ((1 as u64)))) != 0)) {
        dsi_ctrl_mask_error_status_interrupts(dsi_ctrl, mask, ((0 as i32)) != 0);
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (clk_info).client = (((1 as i32)) as u32);
    (clk_info).clk_type = (((3 as i32)) as u32);
    (clk_info).clk_state = (0 as u32);
    rc = ((((*(dsi_ctrl)).clk_cb).dsi_clk_cb).unwrap_unchecked())(((*(dsi_ctrl)).clk_cb).r#priv, clk_info);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable clocks\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
    }
    pm_runtime_put_sync((*((*(dsi_ctrl)).drm_dev)).dev);
}

// source line 3663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_transfer_unprepare(mut dsi_ctrl: *mut dsi_ctrl, mut flags: u32) {
    if (!(!(dsi_ctrl).is_null())) {
        return;
    }
    (*(dsi_ctrl)).pending_cmd_flags = flags;
    if (!((((((flags) as u64)) & ((64 as u64)))) != 0)) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_transfer_unprepare\0".as_ptr()) as *const u8), (3673 as i32), ((-1i128) as i32), (4369 as i32), (*(dsi_ctrl)).cell_index, flags, (3235823343 as u32));
    if (((((flags) as u64)) & ((512 as u64)))) != 0 {
        (*(dsi_ctrl)).post_tx_queued = ((1 as i32)) != 0;
        queue_work((*(dsi_ctrl)).post_cmd_tx_workq, (((&raw mut (*(dsi_ctrl)).post_cmd_tx_work)) as *mut work_struct));
    } else {
        (*(dsi_ctrl)).post_tx_queued = ((0 as i32)) != 0;
        dsi_ctrl_post_cmd_transfer(dsi_ctrl);
    }
}

// source line 3691
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_cmd_tx_trigger(mut dsi_ctrl: *mut dsi_ctrl, mut flags: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dsi_hw_ops: dsi_ctrl_hw_ops = core::mem::zeroed::<dsi_ctrl_hw_ops>();
    let mut v_total: u32 = (0 as u32);
    let mut fps: u32 = (0 as u32);
    let mut cur_line: u32 = (0 as u32);
    let mut mem_latency_us: u32 = (((100 as i32)) as u32);
    let mut line_time: u32 = (0 as u32);
    let mut schedule_line: u32 = (((1 as i32)) as u32);
    let mut latency_by_line: u32 = (0 as u32);
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut flag: u64 = 0 as u64;
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    dsi_hw_ops = ((*(dsi_ctrl)).hw).ops;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_cmd_tx_trigger\0".as_ptr()) as *const u8), (3707 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (4369 as i32), flags, (3235823343 as u32));
    if (!((((((flags) as u64)) & ((64 as u64)))) != 0)) {
        return rc;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    timing = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
    if ((!(timing).is_null()) && (((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32))))) {
        v_total = (((((((*(timing)).v_sync_width).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).v_front_porch))).wrapping_add((*(timing)).v_active));
        fps = (*(timing)).refresh_rate;
        schedule_line = calculate_schedule_line(dsi_ctrl, flags);
        line_time = { let __a: u32 = { let __a: u32 = (((1000000 as i32)) as u32); let __b: u32 = fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = v_total; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        latency_by_line = { let __a: u32 = ((mem_latency_us).wrapping_add(((line_time).wrapping_sub((((1 as i32)) as u32))))); let __b: u32 = line_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if (!((((((flags) as u64)) & ((4 as u64)))) != 0)) {
        (((dsi_hw_ops).trigger_command_dma).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        if (*(dsi_ctrl)).enable_cmd_dma_stats {
            let mut reg: u32 = (((dsi_hw_ops).log_line_count).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).cmd_mode);
            (*(dsi_ctrl)).cmd_trigger_line = ((reg) & ((((65535 as i32)) as u32)));
            (*(dsi_ctrl)).cmd_trigger_frame = ((((reg) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_cmd_tx_trigger\0".as_ptr()) as *const u8), (3735 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (*(dsi_ctrl)).cmd_trigger_line, (*(dsi_ctrl)).cmd_trigger_frame, (3235823343 as u32));
        }
    }
    if (((((((flags) as u64)) & ((2 as u64)))) != 0) && ((((((flags) as u64)) & ((4 as u64)))) != 0)) {
        atomic_set((((&raw mut (*(dsi_ctrl)).dma_irq_trig)) as *mut atomic_t), (0 as i32));
        dsi_ctrl_enable_status_interrupt(dsi_ctrl, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_event_cb_info));
        reinit_completion((((&raw mut ((*(dsi_ctrl)).irq_info).cmd_dma_done)) as *mut completion));
        if ((((((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32)))) && (((dsi_hw_ops).schedule_dma_cmd).is_some()))) && (((((*(dsi_ctrl)).current_state).vid_engine_state) == ((((1 as i32)) as u32))))) {
            '__kf_loop_1: while ((1 as i32)) != 0 {
                {
                    {
                        (1 as i32);
                        flag = arch_local_irq_save();
                    }
                }
                cur_line = (((dsi_hw_ops).log_line_count).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).cmd_mode);
                if ((((cur_line) < (((schedule_line).wrapping_sub(latency_by_line))))) || (((cur_line) > (((schedule_line).wrapping_add((((1 as i32)) as u32))))))) {
                    (((dsi_hw_ops).trigger_command_dma).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
                    {
                        {
                            (1 as i32);
                            {
                            }
                            arch_local_irq_restore(flag);
                        }
                    }
                    break '__kf_loop_1;
                }
                {
                    {
                        (1 as i32);
                        {
                        }
                        arch_local_irq_restore(flag);
                    }
                }
                udelay((((1000 as i32)) as u64));
            }
        } else {
            (((dsi_hw_ops).trigger_command_dma).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
        }
        if (*(dsi_ctrl)).enable_cmd_dma_stats {
            let mut reg: u32 = (((dsi_hw_ops).log_line_count).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (*(dsi_ctrl)).cmd_mode);
            (*(dsi_ctrl)).cmd_trigger_line = ((reg) & ((((65535 as i32)) as u32)));
            (*(dsi_ctrl)).cmd_trigger_frame = ((((reg) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_cmd_tx_trigger\0".as_ptr()) as *const u8), (3784 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, (13107 as i32), (*(dsi_ctrl)).cmd_trigger_line, (*(dsi_ctrl)).cmd_trigger_frame, (3235823343 as u32));
        }
        if (((((flags) as u64)) & ((128 as u64)))) != 0 {
            if (((*(dsi_ctrl)).version) < ((((3 as i32)) as u32))) {
                (((dsi_hw_ops).soft_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
            }
            (*(dsi_ctrl)).cmd_len = (0 as u32);
        }
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 3802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_cache_misr(mut dsi_ctrl: *mut dsi_ctrl) {
    let mut misr: u32 = 0 as u32;
    if (((!(!(dsi_ctrl).is_null()))) || ((!(((((*(dsi_ctrl)).hw).ops).collect_misr).is_some())))) {
        return;
    }
    misr = (((((*(dsi_ctrl)).hw).ops).collect_misr).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).host_config).panel_mode);
    if (misr) != 0 {
        (*(dsi_ctrl)).misr_cache = misr;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: misr_cache = %x\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (*(dsi_ctrl)).misr_cache);
}

// source line 3825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_get_host_engine_init_state(mut dsi_ctrl: *mut dsi_ctrl, mut state: *mut bool) -> i32 {
    if (((!(!(dsi_ctrl).is_null()))) || ((!(!(state).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid Params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (*(state)) = ((*(dsi_ctrl)).current_state).host_initialized;
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3850
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_power_state(mut dsi_ctrl: *mut dsi_ctrl, mut state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || (((state) >= ((((2 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid Params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (0 as u32), state);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if ((state) == ((((1 as i32)) as u32))) {
            rc = dsi_ctrl_enable_supplies(dsi_ctrl, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to enable voltage supplies, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                break '__lbl_error;
            }
        } else {
            if ((state) == ((0 as u32))) {
                rc = dsi_ctrl_enable_supplies(dsi_ctrl, ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable vreg supplies, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
                    break '__lbl_error;
                }
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Power state updated to %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), state);
        dsi_ctrl_update_state(dsi_ctrl, (0 as u32), state);
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3903
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_tpg_state(mut dsi_ctrl: *mut dsi_ctrl, mut on: bool, mut r#type: u32, mut init_val: u32, mut pattern: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((6 as i32)) as u32), ((on) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if on {
            if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((1 as i32)) as u32))) {
                (((((*(dsi_ctrl)).hw).ops).video_test_pattern_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), r#type, init_val);
            } else {
                (((((*(dsi_ctrl)).hw).ops).cmd_test_pattern_setup).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), r#type, init_val, (0 as u32));
            }
        }
        (((((*(dsi_ctrl)).hw).ops).test_pattern_enable).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), on, pattern, ((*(dsi_ctrl)).host_config).panel_mode);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Set test pattern state=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((on) as i32));
        dsi_ctrl_update_state(dsi_ctrl, (((6 as i32)) as u32), ((on) as u32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_trigger_test_pattern(mut dsi_ctrl: *mut dsi_ctrl) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (((((*(dsi_ctrl)).hw).ops).trigger_cmd_test_pattern).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (0 as u32));
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return ret;
}

// source line 3975
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_host_engine_state(mut dsi_ctrl: *mut dsi_ctrl, mut state: u32, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || (((state) >= ((((2 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((3 as i32)) as u32), state);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if (!(skip_op)) {
            if ((state) == ((((1 as i32)) as u32))) {
                (((((*(dsi_ctrl)).hw).ops).ctrl_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
            } else {
                (((((*(dsi_ctrl)).hw).ops).ctrl_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((0 as i32)) != 0);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_set_host_engine_state\0".as_ptr()) as *const u8), (4001 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, state, ((skip_op) as i32), (3235823343 as u32));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Set host engine state = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), state);
        dsi_ctrl_update_state(dsi_ctrl, (((3 as i32)) as u32), state);
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_cmd_engine_state(mut dsi_ctrl: *mut dsi_ctrl, mut state: u32, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || (((state) >= ((((2 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        if ((state) == ((((1 as i32)) as u32))) {
            if (((*(dsi_ctrl)).cmd_engine_refcount) > ((0 as u32))) {
                { let __lp = ((&raw mut (*(dsi_ctrl)).cmd_engine_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_error;
            }
        } else {
            if (((*(dsi_ctrl)).cmd_engine_refcount) > ((((1 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(dsi_ctrl)).cmd_engine_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__lbl_error;
            }
        }
        rc = dsi_ctrl_check_state(dsi_ctrl, (((1 as i32)) as u32), state);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if (!(skip_op)) {
            if ((state) == ((((1 as i32)) as u32))) {
                (((((*(dsi_ctrl)).hw).ops).cmd_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
            } else {
                (((((*(dsi_ctrl)).hw).ops).cmd_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((0 as i32)) != 0);
            }
        }
        if ((state) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(dsi_ctrl)).cmd_engine_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            (*(dsi_ctrl)).cmd_engine_refcount = (0 as u32);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_set_cmd_engine_state\0".as_ptr()) as *const u8), (4061 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, state, ((skip_op) as i32), (3235823343 as u32));
        dsi_ctrl_update_state(dsi_ctrl, (((1 as i32)) as u32), state);
    } // label: error
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Set cmd engine state:%d, skip_op:%d, enable count: %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), state, ((skip_op) as i32), (*(dsi_ctrl)).cmd_engine_refcount);
    return rc;
    0 as i32
}

// source line 4082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_vid_engine_state(mut dsi_ctrl: *mut dsi_ctrl, mut state: u32, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut on: bool = false;
    let mut vid_eng_busy: bool = false;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || (((state) >= ((((2 as i32)) as u32))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_ctrl_check_state(dsi_ctrl, (((2 as i32)) as u32), state);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Controller state check failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            break '__lbl_error;
        }
        if (!(skip_op)) {
            on = ((if ((state) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            (((((*(dsi_ctrl)).hw).ops).video_engine_en).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), on);
            vid_eng_busy = (((((*(dsi_ctrl)).hw).ops).vid_engine_busy).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
            if (((!(on))) && ((((vid_eng_busy) as i32)) != 0)) {
                (((((*(dsi_ctrl)).hw).ops).soft_reset).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw));
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_ctrl_set_vid_engine_state\0".as_ptr()) as *const u8), (4120 as i32), ((-1i128) as i32), (*(dsi_ctrl)).cell_index, state, ((skip_op) as i32), (3235823343 as u32));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Set video engine state:%d, skip_op:%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), state, ((skip_op) as i32));
        dsi_ctrl_update_state(dsi_ctrl, (((2 as i32)) as u32), state);
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_ulps(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        if enable {
            rc = dsi_enable_ulps(dsi_ctrl);
        } else {
            rc = dsi_disable_ulps(dsi_ctrl);
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Ulps state change(%d) failed, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((enable) as i32), rc);
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ULPS state = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((enable) as i32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_clamp_state(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool, mut ulps_enabled: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(dsi_ctrl).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(((((*(dsi_ctrl)).hw).ops).clamp_enable).is_some()))) || ((!(((((*(dsi_ctrl)).hw).ops).clamp_disable).is_some())))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: No clamp control for DSI controller\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return (0 as i32);
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_enable_io_clamp(dsi_ctrl, enable, ulps_enabled);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to enable IO clamp\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            break '__lbl_error;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Clamp state = %d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), ((enable) as i32));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_clock_source(mut dsi_ctrl: *mut dsi_ctrl, mut source_clks: *mut dsi_clk_link_set) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(dsi_ctrl).is_null()))) || ((!(!(source_clks).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
        rc = dsi_clk_update_parent(source_clks, (((&raw mut ((*(dsi_ctrl)).clk_info).rcg_clks)) as *mut dsi_clk_link_set));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to update link clk parent, rc=%d\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), rc);
            dsi_clk_update_parent((((&raw mut ((*(dsi_ctrl)).clk_info).pll_op_clks)) as *mut dsi_clk_link_set), (((&raw mut ((*(dsi_ctrl)).clk_info).rcg_clks)) as *mut dsi_clk_link_set));
            break '__lbl_error;
        }
        (((*(dsi_ctrl)).clk_info).pll_op_clks).byte_clk = (*(source_clks)).byte_clk;
        (((*(dsi_ctrl)).clk_info).pll_op_clks).pixel_clk = (*(source_clks)).pixel_clk;
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Source clocks are updated\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
    } // label: error
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_setup_misr(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool, mut frame_count: u32) -> i32 {
    if (!(!(dsi_ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(dsi_ctrl)).hw).ops).setup_misr).is_some())) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    (*(dsi_ctrl)).misr_enable = enable;
    (((((*(dsi_ctrl)).hw).ops).setup_misr).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).host_config).panel_mode, enable, frame_count);
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 4280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_collect_misr(mut dsi_ctrl: *mut dsi_ctrl) -> u32 {
    let mut misr: u32 = 0 as u32;
    if (((!(!(dsi_ctrl).is_null()))) || ((!(((((*(dsi_ctrl)).hw).ops).collect_misr).is_some())))) {
        return (0 as u32);
    }
    misr = (((((*(dsi_ctrl)).hw).ops).collect_misr).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), ((*(dsi_ctrl)).host_config).panel_mode);
    if (!((misr) != 0)) {
        misr = (*(dsi_ctrl)).misr_cache;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: cached misr = %x, final = %x\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }), (*(dsi_ctrl)).misr_cache, misr);
    return misr;
}

// source line 4298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_mask_error_status_interrupts(mut dsi_ctrl: *mut dsi_ctrl, mut idx: u32, mut mask_enable: bool) {
    if (((((!(!(dsi_ctrl).is_null()))) || ((!(((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).is_some()))))) || ((!(((((*(dsi_ctrl)).hw).ops).clear_error_status).is_some())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid params\n\0".as_ptr()) as *const u8), (if !(dsi_ctrl).is_null() { (*(dsi_ctrl)).name } else { ((b"inv\0".as_ptr()) as *const u8) }));
        return;
    }
    if (((((idx) as u64)) & ((32 as u64)))) != 0 {
        (((((*(dsi_ctrl)).hw).ops).error_intr_ctrl).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (!(mask_enable)));
        (((((*(dsi_ctrl)).hw).ops).clear_error_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((32 as i32)) as u64));
    } else {
        (((((*(dsi_ctrl)).hw).ops).mask_error_intr).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), idx, mask_enable);
        (((((*(dsi_ctrl)).hw).ops).clear_error_status).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((32 as i32)) as u64));
    }
}

// source line 4336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_irq_update(mut dsi_ctrl: *mut dsi_ctrl, mut enable: bool) {
    if (!(!(dsi_ctrl).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    if enable {
        dsi_ctrl_enable_status_interrupt(dsi_ctrl, (((10 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_event_cb_info));
    } else {
        dsi_ctrl_disable_status_interrupt(dsi_ctrl, (((10 as i32)) as u32));
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
}

// source line 4357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_wait4dynamic_refresh_done(mut ctrl: *mut dsi_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(ctrl).is_null())) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
    if ((((*(ctrl)).hw).ops).wait4dynamic_refresh_done).is_some() {
        rc = (((((*(ctrl)).hw).ops).wait4dynamic_refresh_done).unwrap_unchecked())((((&raw mut (*(ctrl)).hw)) as *mut dsi_ctrl_hw));
    }
    mutex_unlock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 4376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_set_lp2_load(mut ctrl: *mut dsi_ctrl, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(ctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    rc = dsi_pwr_set_lp2_load((((&raw mut ((*(ctrl)).pwr_info).host_pwr)) as *mut dsi_regulator_info), enable);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set lp2 load rc = %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 4397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_drv_register() {
    __platform_driver_register((((&raw mut (dsi_ctrl_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 4405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_ctrl_drv_unregister() {
    platform_driver_unregister((((&raw mut (dsi_ctrl_driver))) as *mut platform_driver));
}

