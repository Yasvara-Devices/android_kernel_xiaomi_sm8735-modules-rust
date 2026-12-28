// ===========================================================================
// LAYER 1: Module Core Logic — dp_debug
// Source: qcom/opensource/display-drivers/msm/dp/dp_debug.c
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
    pub static dp_debug_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_info);
__init } };
    pub static edid_modes_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_edid_modes);
__init.write = Some(dp_debug_write_edid_modes);
__init } };
    pub static edid_modes_mst_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_edid_modes_mst);
__init.write = Some(dp_debug_write_edid_modes_mst);
__init } };
    pub static mst_conn_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_mst_conn_info);
__init } };
    pub static mst_con_id_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_mst_con_id);
__init.write = Some(dp_debug_write_mst_con_id);
__init } };
    pub static mst_con_add_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_mst_con_add);
__init } };
    pub static mst_con_remove_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_mst_con_remove);
__init } };
    pub static hpd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_hpd);
__init } };
    pub static edid_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_edid);
__init } };
    pub static dpcd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_dpcd);
__init.read = Some(dp_debug_read_dpcd);
__init } };
    pub static crc_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_crc);
__init } };
    pub static connected_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_connected);
__init } };
    pub static bw_code_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_bw_code_read);
__init.write = Some(dp_debug_bw_code_write);
__init } };
    pub static exe_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_exe_mode);
__init } };
    pub static tpg_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_tpg_read);
__init.write = Some(dp_debug_tpg_write);
__init } };
    pub static hdr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_hdr);
__init } };
    pub static hdr_mst_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(dp_debug_read_hdr_mst);
__init } };
    pub static sim_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_sim);
__init } };
    pub static attention_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_attention);
__init } };
    pub static dump_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_dump);
__init.read = Some(dp_debug_read_dump);
__init } };
    pub static mst_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_mst_mode_write);
__init.read = Some(dp_debug_mst_mode_read);
__init } };
    pub static mst_sideband_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_mst_sideband_mode_write);
__init } };
    pub static max_pclk_khz_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_max_pclk_khz_write);
__init.read = Some(dp_debug_max_pclk_khz_read);
__init } };
    pub static hdcp_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_write_hdcp);
__init.read = Some(dp_debug_read_hdcp);
__init } };
    pub static mmrm_clk_cb_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_debug_mmrm_clk_cb_write);
__init } };
}
use __globals::dp_debug_fops;
use __globals::edid_modes_fops;
use __globals::edid_modes_mst_fops;
use __globals::mst_conn_info_fops;
use __globals::mst_con_id_fops;
use __globals::mst_con_add_fops;
use __globals::mst_con_remove_fops;
use __globals::hpd_fops;
use __globals::edid_fops;
use __globals::dpcd_fops;
use __globals::crc_fops;
use __globals::connected_fops;
use __globals::bw_code_fops;
use __globals::exe_mode_fops;
use __globals::tpg_fops;
use __globals::hdr_fops;
use __globals::hdr_mst_fops;
use __globals::sim_fops;
use __globals::attention_fops;
use __globals::dump_fops;
use __globals::mst_mode_fops;
use __globals::mst_sideband_mode_fops;
use __globals::max_pclk_khz_fops;
use __globals::hdcp_fops;
use __globals::mmrm_clk_cb_fops;

// source line 63
unsafe extern "C" fn dp_debug_sim_hpd_cb(mut arg: *mut core::ffi::c_void, mut hpd: bool, mut hpd_irq: bool) -> i32 {
    let mut debug: *mut dp_debug_private = ((arg) as *mut dp_debug_private);
    let mut vdo: i32 = (0 as i32);
    if hpd_irq {
        { let __old = vdo; let __nv = (__old | ((((128 as u64)) as i32))); vdo = __nv; __nv };
        if hpd {
            { let __old = vdo; let __nv = (__old | ((((256 as u64)) as i32))); vdo = __nv; __nv };
        }
        return (((*((*(debug)).hpd)).simulate_attention).unwrap_unchecked())((*(debug)).hpd, vdo);
    } else {
        return (((*((*(debug)).hpd)).simulate_connect).unwrap_unchecked())((*(debug)).hpd, hpd);
    }
    0 as i32
}

// source line 80
unsafe extern "C" fn dp_debug_attach_sim_bridge(mut debug: *mut dp_debug_private) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!((*(debug)).sim_bridge).is_null())) {
        ret = dp_sim_create_bridge((*(debug)).dev, (((&raw mut (*(debug)).sim_bridge)) as *mut *mut dp_aux_bridge));
        if (ret) != 0 {
            return ret;
        }
        if ((*((*(debug)).sim_bridge)).register_hpd).is_some() {
            (((*((*(debug)).sim_bridge)).register_hpd).unwrap_unchecked())((*(debug)).sim_bridge, Some(dp_debug_sim_hpd_cb), ((debug) as *mut core::ffi::c_void));
        }
    }
    dp_sim_update_port_num((*(debug)).sim_bridge, (((1 as i32)) as u32));
    return (0 as i32);
}

// source line 99
unsafe extern "C" fn dp_debug_enable_sim_mode(mut debug: *mut dp_debug_private, mut mode_mask: u32) {
    if (((((*(debug)).sim_mode) & (mode_mask))) == (mode_mask)) {
        return;
    }
    if (dp_debug_attach_sim_bridge(debug)) != 0 {
        return;
    }
    if (!(((*(debug)).sim_mode) != 0)) {
        (((*((*(debug)).aux)).set_sim_mode).unwrap_unchecked())((*(debug)).aux, (*(debug)).sim_bridge);
    }
    { let __lp = ((&raw mut (*(debug)).sim_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | (mode_mask)); *__lp = __nv; __nv };
    dp_sim_set_sim_mode((*(debug)).sim_bridge, (*(debug)).sim_mode);
}

// source line 119
unsafe extern "C" fn dp_debug_disable_sim_mode(mut debug: *mut dp_debug_private, mut mode_mask: u32) {
    if (!(((((*(debug)).sim_mode) & (mode_mask))) != 0)) {
        return;
    }
    { let __lp = ((&raw mut (*(debug)).sim_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(mode_mask)))); *__lp = __nv; __nv };
    dp_sim_set_sim_mode((*(debug)).sim_bridge, (*(debug)).sim_mode);
    dp_sim_update_port_num((*(debug)).sim_bridge, (0 as u32));
    if (!(((*(debug)).sim_mode) != 0)) {
        (((*((*(debug)).aux)).set_sim_mode).unwrap_unchecked())((*(debug)).aux, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_bridge));
    }
}

// source line 137
unsafe extern "C" fn dp_debug_write_edid(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut edid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut char_to_nib: i32 = 0 as i32;
    let mut edid_size: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut edid_buf_index: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut __UNIQUE_ID_x__719: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__720: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut t: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut d: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        char_to_nib = (2 as i32);
        edid_size = (0 as u64);
        size = (0 as u64);
        edid_buf_index = (0 as u64);
        rc = ((count) as i64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if ((*(ppos))) != 0 {
            break '__lbl_bail;
        }
        size = { let mut __UNIQUE_ID_x__719: u64 = count;
let mut __UNIQUE_ID_y__720: u64 = (((1024 as i32)) as u64);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), size)) != 0 {
            break '__lbl_bail;
        }
        edid_size = { let __a: u64 = size; let __b: u64 = ((char_to_nib) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        buf_t = buf;
        size = edid_size;
        edid = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!(edid).is_null())) {
            break '__lbl_bail;
        }
        '__kf_loop_1: while ({ let __old = size; let __nv = (__old).wrapping_sub(1); size = __nv; __old }) != 0 {
            memcpy((((((&raw mut (t))) as *mut u8)) as *mut core::ffi::c_void), ((buf_t) as *const core::ffi::c_void), (((1u64)).wrapping_mul(((char_to_nib) as u64))));
            (*((((&raw mut (t))) as *mut u8)).wrapping_offset((char_to_nib) as isize)) = (0 as u8);
            if (kstrtoint((((((&raw mut (t))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (d))) as *mut i32))) != 0 {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_bail;
            }
            (*(edid).wrapping_offset(({ let __old = edid_buf_index; let __nv = (__old).wrapping_add(1); edid_buf_index = __nv; __old }) as isize)) = ((d) as u8);
            { let __old = buf_t; let __nv = __old.wrapping_offset((char_to_nib) as isize); buf_t = __nv; __nv };
        }
        dp_debug_enable_sim_mode(debug, (((1 as i32)) as u32));
        dp_mst_clear_edid_cache((((*(debug)).display) as *mut core::ffi::c_void));
        dp_sim_update_port_edid((*(debug)).sim_bridge, (((*(debug)).mst_edid_idx) as i32), ((edid) as *const u8), ((edid_size) as u32));
    } // label: bail
    kfree(((buf) as *const core::ffi::c_void));
    kfree(((edid) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return rc;
    0 as i64
}

// source line 202
unsafe extern "C" fn dp_debug_write_dpcd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dpcd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut char_to_nib: i32 = 0 as i32;
    let mut dpcd_size: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut dpcd_buf_index: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut offset_ch: [u8; 5] = core::mem::zeroed::<[u8; 5]>();
    let mut offset: u32 = 0 as u32;
    let mut data_len: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__721: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__722: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut t: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut d: i32 = 0 as i32;
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        dpcd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        char_to_nib = (2 as i32);
        dpcd_size = (0 as u64);
        size = (0 as u64);
        dpcd_buf_index = (0 as u64);
        rc = ((count) as i64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if ((*(ppos))) != 0 {
            break '__lbl_bail;
        }
        size = { let mut __UNIQUE_ID_x__721: u64 = count;
let mut __UNIQUE_ID_y__722: u64 = (((2048 as i32)) as u64);
(if ((__UNIQUE_ID_x__721) < (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
        if ((size) < ((((4 as i32)) as u64))) {
            break '__lbl_bail;
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), size)) != 0 {
            break '__lbl_bail;
        }
        memcpy((((((&raw mut (offset_ch))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), (((4 as i32)) as u64));
        (*((((&raw mut (offset_ch))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
        if (kstrtoint((((((&raw mut (offset_ch))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((((&raw mut (offset))) as *mut u32)) as *mut i32))) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]offset kstrtoint error\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]offset kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_bail;
        }
        (*(debug)).dpcd_offset = offset;
        { let __old = size; let __nv = __old.wrapping_sub((((4 as i32)) as u64)); size = __nv; __nv };
        if ((size) < (((char_to_nib) as u64))) {
            break '__lbl_bail;
        }
        dpcd_size = { let __a: u64 = size; let __b: u64 = ((char_to_nib) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        data_len = ((dpcd_size) as u32);
        buf_t = (buf).wrapping_offset(((4 as i32)) as isize);
        dpcd = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(dpcd_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(dpcd_size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if ((((dpcd) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        '__kf_loop_1: while ({ let __old = dpcd_size; let __nv = (__old).wrapping_sub(1); dpcd_size = __nv; __old }) != 0 {
            memcpy((((((&raw mut (t))) as *mut u8)) as *mut core::ffi::c_void), ((buf_t) as *const core::ffi::c_void), (((1u64)).wrapping_mul(((char_to_nib) as u64))));
            (*((((&raw mut (t))) as *mut u8)).wrapping_offset((char_to_nib) as isize)) = (0 as u8);
            if (kstrtoint((((((&raw mut (t))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (d))) as *mut i32))) != 0 {
                {
                    {
                        ipc_logging_context__3 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_bail;
            }
            (*(dpcd).wrapping_offset(({ let __old = dpcd_buf_index; let __nv = (__old).wrapping_add(1); dpcd_buf_index = __nv; __old }) as isize)) = ((d) as u8);
            { let __old = buf_t; let __nv = __old.wrapping_offset((char_to_nib) as isize); buf_t = __nv; __nv };
        }
        if ((((offset) <= ((((514 as i32)) as u32)))) && (((((((offset) as u64)).wrapping_add(dpcd_buf_index))) > ((((514 as i32)) as u64))))) {
            dp_debug_enable_sim_mode(debug, (((10 as i32)) as u32));
        } else {
            dp_debug_enable_sim_mode(debug, (((2 as i32)) as u32));
        }
        dp_sim_write_dpcd_reg((*(debug)).sim_bridge, ((dpcd) as *const u8), ((dpcd_buf_index) as u32), offset);
        (*(debug)).dpcd_size = ((dpcd_buf_index) as u32);
    } // label: bail
    kfree(((buf) as *const core::ffi::c_void));
    kfree(((dpcd) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return rc;
    0 as i64
}

// source line 300
unsafe extern "C" fn dp_debug_read_dpcd(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: i32 = 0 as i32;
    let mut offset: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut dpcd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__723: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__724: u64 = 0 as u64;
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        buf_size = (4096 as i32);
        offset = (0 as u32);
        len = (0 as u32);
        if (((!(!(debug).is_null()))) || ((!(!((*(debug)).aux).is_null())))) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        dpcd = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!(dpcd).is_null())) {
            break '__lbl_bail;
        }
        if ((*(debug)).dp_debug).sim_mode {
            dp_sim_read_dpcd_reg((*(debug)).sim_bridge, dpcd, (*(debug)).dpcd_size, (*(debug)).dpcd_offset);
        } else {
            if ((*(debug)).dpcd_offset) != 0 {
                (*(debug)).dpcd_size = (((1 as i32)) as u32);
                if ((drm_dp_dpcd_read((*((*(debug)).aux)).drm_aux, (*(debug)).dpcd_offset, ((dpcd) as *mut core::ffi::c_void), (((*(debug)).dpcd_size) as u64))) != ((((1 as i32)) as i64))) {
                    break '__lbl_bail;
                }
            } else {
                (*(debug)).dpcd_size = (((20u64)) as u32);
                memcpy(((dpcd) as *mut core::ffi::c_void), (((((&raw mut (*((*(debug)).panel)).dpcd)) as *mut u8)) as *const core::ffi::c_void), (((*(debug)).dpcd_size) as u64));
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"%04x: \0".as_ptr()) as *const u8), (*(debug)).dpcd_offset)) as u32)); len = __nv; __nv };
        '__kf_loop_1: while ((offset) < ((*(debug)).dpcd_size)) {
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"%02x \0".as_ptr()) as *const u8), (((*(dpcd).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize))) as i32))) as u32)); len = __nv; __nv };
        }
        kfree(((dpcd) as *const core::ffi::c_void));
        len = (({ let mut __UNIQUE_ID_x__723: u64 = count;
let mut __UNIQUE_ID_y__724: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__723) < (__UNIQUE_ID_y__724)) { __UNIQUE_ID_x__723 } else { __UNIQUE_ID_y__724 }) }) as u32);
        if (!((copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
            { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 362
unsafe extern "C" fn dp_debug_read_crc(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: i32 = 0 as i32;
    let mut len: u32 = 0 as u32;
    let mut src_crc: [u16; 3] = core::mem::zeroed::<[u16; 3]>();
    let mut sink_crc: [u16; 3] = core::mem::zeroed::<[u16; 3]>();
    let mut misr40: dp_misr40_data = core::mem::zeroed::<dp_misr40_data>();
    let mut retries: u32 = 0 as u32;
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__725: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__726: u64 = 0 as u64;
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        buf_size = (4096 as i32);
        len = (0 as u32);
        src_crc = { let mut __init: [u16; 3] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
        sink_crc = { let mut __init: [u16; 3] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
        misr40 = { let mut __init: dp_misr40_data = core::mem::zeroed();
__init };
        retries = (((2 as i32)) as u32);
        if (((!(!(debug).is_null()))) || ((!(!((*(debug)).aux).is_null())))) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if (((!(!((*(debug)).panel).is_null()))) || ((!(!((*(debug)).ctrl).is_null())))) {
            break '__lbl_bail;
        }
        if (*((*(debug)).panel)).mst_state {
            drm_conn = drm_connector_lookup((*((*((*(debug)).connector)))).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), (*(debug)).mst_con_id);
            if (!(!(drm_conn).is_null())) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_crc\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id) };
                }
                break '__lbl_bail;
            }
            sde_conn = { {
}
(((((((drm_conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
            drm_connector_put(drm_conn);
            if (!(!(panel).is_null())) {
                break '__lbl_bail;
            }
        } else {
            panel = (*(debug)).panel;
        }
        if (!((*(panel)).pclk_on)) {
            break '__lbl_bail;
        }
        (((*(panel)).get_sink_crc).unwrap_unchecked())(panel, (((&raw mut (sink_crc))) as *mut u16));
        if (!(((((((((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)))).wrapping_add((((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)))) != 0)) {
            (((*(panel)).sink_crc_enable).unwrap_unchecked())(panel, ((1 as i32)) != 0);
            mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
            msleep((((30 as i32)) as u32));
            mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
            (((*(panel)).get_sink_crc).unwrap_unchecked())(panel, (((&raw mut (sink_crc))) as *mut u16));
        }
        (((*(panel)).get_src_crc).unwrap_unchecked())(panel, (((&raw mut (src_crc))) as *mut u16));
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"FRAME_CRC:\nSource vs Sink\n\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"CRC_R: %04X %04X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (src_crc))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"CRC_G: %04X %04X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (src_crc))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"CRC_B: %04X %04X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (src_crc))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (sink_crc))) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32))) as u32)); len = __nv; __nv };
        (((*((*(debug)).ctrl)).setup_misr).unwrap_unchecked())((*(debug)).ctrl);
        '__kf_loop_1: while ({ let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old }) != 0 {
            mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
            msleep((((30 as i32)) as u32));
            mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
            rc = (((*((*(debug)).ctrl)).read_misr).unwrap_unchecked())((*(debug)).ctrl, (((&raw mut (misr40))) as *mut dp_misr40_data));
            if ((rc) != (((11 as i32)).wrapping_neg())) {
                break '__kf_loop_1;
            }
        }
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"\nMISR40:\nCTLR vs PHY\n\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"Lane%d %08X%08X %08X%08X\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (misr40).ctrl_misr)) as *mut u32)).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize)), (*((((&raw mut (misr40).ctrl_misr)) as *mut u32)).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize)), (*((((&raw mut (misr40).phy_misr)) as *mut u32)).wrapping_offset(((((2 as i32)).wrapping_mul(i))) as isize)), (*((((&raw mut (misr40).phy_misr)) as *mut u32)).wrapping_offset(((((((2 as i32)).wrapping_mul(i))).wrapping_add((1 as i32)))) as isize)))) as u32)); len = __nv; __nv };
            }
        }
        len = (({ let mut __UNIQUE_ID_x__725: u64 = count;
let mut __UNIQUE_ID_y__726: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__725) < (__UNIQUE_ID_y__726)) { __UNIQUE_ID_x__725 } else { __UNIQUE_ID_y__726 }) }) as u32);
        if (!((copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
            { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 461
unsafe extern "C" fn dp_debug_write_hpd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut hpd_data_mask: i32 = 0 as i32;
    let mut hpd: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__727: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__728: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        hpd_data_mask = (7 as i32);
        hpd = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__727: u64 = count;
let mut __UNIQUE_ID_y__728: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__727) < (__UNIQUE_ID_y__728)) { __UNIQUE_ID_x__727 } else { __UNIQUE_ID_y__728 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (hpd))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        { let __old = hpd; let __nv = (__old & (hpd_data_mask)); hpd = __nv; __nv };
        (*(debug)).hotplug = (!((!((((((hpd) as u64)) & ((1 as u64)))) != 0))));
        ((*(debug)).dp_debug).psm_enabled = (!((!((((((hpd) as u64)) & ((2 as u64)))) != 0))));
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[i][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(debug)).hotplug) as i32)) != 0 { ((b"[CONNECT]\0".as_ptr()) as *mut u8) } else { ((b"[DISCONNECT]\0".as_ptr()) as *mut u8) }));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(debug)).hotplug) as i32)) != 0 { ((b"[CONNECT]\0".as_ptr()) as *mut u8) } else { ((b"[DISCONNECT]\0".as_ptr()) as *mut u8) })) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]%s\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_hpd\0".as_ptr()) as *const u8), (*(get_current())).pid, (if ((((*(debug)).hotplug) as i32)) != 0 { ((b"[CONNECT]\0".as_ptr()) as *mut u8) } else { ((b"[DISCONNECT]\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
        (((*((*(debug)).hpd)).simulate_connect).unwrap_unchecked())((*(debug)).hpd, (*(debug)).hotplug);
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 503
unsafe extern "C" fn dp_debug_write_edid_modes(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut hdisplay: i32 = 0 as i32;
    let mut vdisplay: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut aspect_ratio: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__729: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__730: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_clear: {
            debug = (((*(file)).private_data) as *mut dp_debug_private);
            len = (0 as u64);
            hdisplay = (0 as i32);
            vdisplay = (0 as i32);
            vrefresh = (0 as i32);
            if (!(!(debug).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                break '__lbl_end;
            }
            panel = (*(debug)).panel;
            len = { let mut __UNIQUE_ID_x__729: u64 = count;
let mut __UNIQUE_ID_y__730: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__729) < (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) };
            if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
                break '__lbl_clear;
            }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
            if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d %d %d %d\0".as_ptr()) as *const u8), (((&raw mut (hdisplay))) as *mut i32), (((&raw mut (vdisplay))) as *mut i32), (((&raw mut (vrefresh))) as *mut i32), (((&raw mut (aspect_ratio))) as *mut i32))) != ((4 as i32))) {
                break '__lbl_clear;
            }
            if (((((!((hdisplay) != 0))) || ((!((vdisplay) != 0))))) || ((!((vrefresh) != 0)))) {
                break '__lbl_clear;
            }
            (*(panel)).mode_override = ((1 as i32)) != 0;
            (*(panel)).hdisplay = hdisplay;
            (*(panel)).vdisplay = vdisplay;
            (*(panel)).vrefresh = vrefresh;
            (*(panel)).aspect_ratio = aspect_ratio;
            break '__lbl_end;
        } // label: clear
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]clearing debug modes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clearing debug modes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        (*(panel)).mode_override = ((0 as i32)) != 0;
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 547
unsafe extern "C" fn dp_debug_write_edid_modes_mst(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut buf: [u8; 512] = core::mem::zeroed::<[u8; 512]>();
    let mut read_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u64 = 0 as u64;
    let mut hdisplay: i32 = 0 as i32;
    let mut vdisplay: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut aspect_ratio: i32 = 0 as i32;
    let mut con_id: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut debug_en: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__731: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__732: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
        len = (0 as u64);
        hdisplay = (0 as i32);
        vdisplay = (0 as i32);
        vrefresh = (0 as i32);
        aspect_ratio = (0 as i32);
        con_id = (0 as i32);
        offset = (0 as i32);
        debug_en = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if ((*(ppos))) != 0 {
            break '__lbl_end;
        }
        len = { let mut __UNIQUE_ID_x__731: u64 = count;
let mut __UNIQUE_ID_y__732: u64 = (((511 as i32)) as u64);
(if ((__UNIQUE_ID_x__731) < (__UNIQUE_ID_y__732)) { __UNIQUE_ID_x__731 } else { __UNIQUE_ID_y__732 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        read_buf = (((&raw mut (buf))) as *mut u8);
        '__kf_loop_1: while ((sscanf(((read_buf) as *const u8), ((b"%d %d %d %d %d %d%n\0".as_ptr()) as *const u8), (((&raw mut (debug_en))) as *mut i32), (((&raw mut (con_id))) as *mut i32), (((&raw mut (hdisplay))) as *mut i32), (((&raw mut (vdisplay))) as *mut i32), (((&raw mut (vrefresh))) as *mut i32), (((&raw mut (aspect_ratio))) as *mut i32), (((&raw mut (offset))) as *mut i32))) == ((6 as i32))) {
            connector = drm_connector_lookup((*((*((*(debug)).connector)))).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), ((con_id) as u32));
            if !(connector).is_null() {
                sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
                if ((!(panel).is_null()) && (!((*(sde_conn)).mst_port).is_null())) {
                    (*(panel)).mode_override = (debug_en) != 0;
                    (*(panel)).hdisplay = hdisplay;
                    (*(panel)).vdisplay = vdisplay;
                    (*(panel)).vrefresh = vrefresh;
                    (*(panel)).aspect_ratio = aspect_ratio;
                } else {
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector id %d is not mst\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector id %d is not mst\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_edid_modes_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                    }
                }
                drm_connector_put(connector);
            } else {
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid connector id %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector id %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_edid_modes_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                }
            }
            { let __old = read_buf; let __nv = __old.wrapping_offset((offset) as isize); read_buf = __nv; __nv };
        }
    } // label: end
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return ((len) as i64);
    0 as i64
}

// source line 605
unsafe extern "C" fn dp_debug_write_mst_con_id(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut mst_port: *mut drm_dp_mst_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_mst_port);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut con_id: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__733: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__734: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_clear: {
            '__lbl_out: {
                debug = (((*(file)).private_data) as *mut dp_debug_private);
                len = (0 as u64);
                con_id = (0 as i32);
                if (!(!(debug).is_null())) {
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
                if ((*(ppos))) != 0 {
                    break '__lbl_end;
                }
                len = { let mut __UNIQUE_ID_x__733: u64 = count;
let mut __UNIQUE_ID_y__734: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__733) < (__UNIQUE_ID_y__734)) { __UNIQUE_ID_x__733 } else { __UNIQUE_ID_y__734 }) };
                if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
                    break '__lbl_clear;
                }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
                if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d %d\0".as_ptr()) as *const u8), (((&raw mut (con_id))) as *mut i32), (((&raw mut (status))) as *mut i32))) != ((2 as i32))) {
                    break '__lbl_end;
                }
                if (!((con_id) != 0)) {
                    break '__lbl_clear;
                }
                connector = drm_connector_lookup((*((*((*(debug)).connector)))).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), ((con_id) as u32));
                if (!(!(connector).is_null())) {
                    {
                        {
                            ipc_logging_context = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid connector id %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector id %u\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_mst_con_id\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                    }
                    break '__lbl_end;
                }
                sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                if (((!(!((*(sde_conn)).drv_panel).is_null()))) || ((!(!((*(sde_conn)).mst_port).is_null())))) {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid connector state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid connector state %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_mst_con_id\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                    }
                    break '__lbl_out;
                }
                (*(debug)).mst_con_id = ((con_id) as u32);
                if ((status) == ((3 as i32))) {
                    break '__lbl_out;
                }
                if ((status) == ((1 as i32))) {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[i][%-4d]plug mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]plug mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                        } else {
                            { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]plug mst connector %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_mst_con_id\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                        }
                    }
                } else {
                    if ((status) == ((2 as i32))) {
                        {
                            ipc_logging_context__3 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__3, ((b"[i][%-4d]unplug mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]unplug mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                            } else {
                                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]unplug mst connector %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_write_mst_con_id\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
                            }
                        }
                    }
                }
                mst_port = (((*(sde_conn)).mst_port) as *mut drm_dp_mst_port);
                dp_panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
                if (!(!(dp_panel).is_null())) {
                    break '__lbl_out;
                }
                if ((*(debug)).dp_debug).sim_mode {
                    dp_sim_update_port_status((*(debug)).sim_bridge, (((*(mst_port)).port_num) as i32), ((status) as u32));
                } else {
                    (*(dp_panel)).mst_hide = ((status) == ((2 as i32)));
                }
                drm_kms_helper_hotplug_event((*(connector)).dev);
            } // label: out
            drm_connector_put(connector);
            break '__lbl_end;
        } // label: clear
        {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[d][%-4d]clearing mst_con_id\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]clearing mst_con_id\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        (*(debug)).mst_con_id = (0 as u32);
    } // label: end
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return ((len) as i64);
    0 as i64
}

// source line 685
unsafe extern "C" fn dp_debug_write_mst_con_add(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut dp_en: i32 = 0 as i32;
    let mut hpd_high: i32 = 0 as i32;
    let mut hpd_irq: i32 = 0 as i32;
    let mut vdo: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__735: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__736: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        dp_en = (((8 as u64)) as i32);
        hpd_high = (((128 as u64)) as i32);
        hpd_irq = (((256 as u64)) as i32);
        vdo = ((((dp_en) | (hpd_high))) | (hpd_irq));
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__735: u64 = count;
let mut __UNIQUE_ID_y__736: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__735) < (__UNIQUE_ID_y__736)) { __UNIQUE_ID_x__735 } else { __UNIQUE_ID_y__736 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        ((*(debug)).dp_debug).mst_sim_add_con = ((1 as i32)) != 0;
        (((*((*(debug)).hpd)).simulate_attention).unwrap_unchecked())((*(debug)).hpd, vdo);
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 711
unsafe extern "C" fn dp_debug_write_mst_con_remove(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut con_id: i32 = 0 as i32;
    let mut in_list: bool = false;
    let mut dp_en: i32 = 0 as i32;
    let mut hpd_high: i32 = 0 as i32;
    let mut hpd_irq: i32 = 0 as i32;
    let mut vdo: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__737: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__738: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        con_id = (0 as i32);
        in_list = ((0 as i32)) != 0;
        dp_en = (((8 as u64)) as i32);
        hpd_high = (((128 as u64)) as i32);
        hpd_irq = (((256 as u64)) as i32);
        vdo = ((((dp_en) | (hpd_high))) | (hpd_irq));
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__737: u64 = count;
let mut __UNIQUE_ID_y__738: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__737) < (__UNIQUE_ID_y__738)) { __UNIQUE_ID_x__737 } else { __UNIQUE_ID_y__738 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (con_id))) as *mut i32))) != ((1 as i32))) {
            len = (0 as u64);
            break '__lbl_end;
        }
        if (!((con_id) != 0)) {
            break '__lbl_end;
        }
        drm_connector_list_iter_begin((*((*((*(debug)).connector)))).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
            if ((((*(connector)).base).id) == (((con_id) as u32))) {
                in_list = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        if (!(in_list)) {
            __drm_err(((b"invalid connector id %u\n\0".as_ptr()) as *const u8), con_id);
            break '__lbl_end;
        }
        ((*(debug)).dp_debug).mst_sim_remove_con = ((1 as i32)) != 0;
        ((*(debug)).dp_debug).mst_sim_remove_con_id = con_id;
        (((*((*(debug)).hpd)).simulate_attention).unwrap_unchecked())((*(debug)).hpd, vdo);
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 766
unsafe extern "C" fn dp_debug_mmrm_clk_cb_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = (0 as u64);
    let mut mmrm_cb_data: dss_clk_mmrm_cb = core::mem::zeroed::<dss_clk_mmrm_cb>();
    let mut notifier_data: mmrm_client_notifier_data = core::mem::zeroed::<mmrm_client_notifier_data>();
    let mut dp_display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut cb_type: i32 = 0 as i32;
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    dp_display = (*(debug)).display;
    len = { let mut __UNIQUE_ID_x__739: u64 = count;
let mut __UNIQUE_ID_y__740: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__739) < (__UNIQUE_ID_y__740)) { __UNIQUE_ID_x__739 } else { __UNIQUE_ID_y__740 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
        return (0 as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (cb_type))) as *mut i32))) != ((0 as i32))) {
        return (0 as i64);
    }
    if ((cb_type) != ((1 as i32))) {
        return (0 as i64);
    }
    (notifier_data).cb_type = (((1 as i32)) as u32);
    (mmrm_cb_data).phandle = ((dp_display) as *mut core::ffi::c_void);
    (notifier_data).pvt_data = (((((&raw mut (mmrm_cb_data))) as *mut dss_clk_mmrm_cb)) as *mut core::ffi::c_void);
    dp_display_mmrm_callback((((&raw mut (notifier_data))) as *mut mmrm_client_notifier_data));
    return ((len) as i64);
}

// source line 804
unsafe extern "C" fn dp_debug_bw_code_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = (0 as u64);
    let mut max_bw_code: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = { let mut __UNIQUE_ID_x__741: u64 = count;
let mut __UNIQUE_ID_y__742: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__741) < (__UNIQUE_ID_y__742)) { __UNIQUE_ID_x__741 } else { __UNIQUE_ID_y__742 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
        return (0 as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((((&raw mut (max_bw_code))) as *mut u32)) as *mut i32))) != ((0 as i32))) {
        return (0 as i64);
    }
    if (!(is_link_rate_valid(max_bw_code))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Unsupported bw code %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_bw_code);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unsupported bw code %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_bw_code_write\0".as_ptr()) as *const u8), (*(get_current())).pid, max_bw_code) };
        }
        return ((len) as i64);
    }
    (*((*(debug)).panel)).max_bw_code = max_bw_code;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]max_bw_code: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_bw_code);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max_bw_code: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_bw_code);
            } else {
                (0 as i32);
            }
        }
    }
    return ((len) as i64);
}

// source line 838
unsafe extern "C" fn dp_debug_mst_mode_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut len: i64 = ((scnprintf((((&raw mut (buf))) as *mut u8), (64u64), ((b"mst_mode = %d, mst_state = %d\n\0".as_ptr()) as *const u8), (((*((*(debug)).parser)).has_mst) as i32), (((*((*(debug)).panel)).mst_state) as i32))) as i64);
    return simple_read_from_buffer(((user_buff) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
}

// source line 853
unsafe extern "C" fn dp_debug_mst_mode_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = (0 as u64);
    let mut mst_mode: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = { let mut __UNIQUE_ID_x__743: u64 = count;
let mut __UNIQUE_ID_y__744: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__743) < (__UNIQUE_ID_y__744)) { __UNIQUE_ID_x__743 } else { __UNIQUE_ID_y__744 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
        return (0 as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((((&raw mut (mst_mode))) as *mut u32)) as *mut i32))) != ((0 as i32))) {
        return (0 as i64);
    }
    (*((*(debug)).parser)).has_mst = ((if (mst_mode) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]mst_enable: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_mode);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_enable: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_mode);
            } else {
                (0 as i32);
            }
        }
    }
    return ((len) as i64);
}

// source line 882
unsafe extern "C" fn dp_debug_max_pclk_khz_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = (0 as u64);
    let mut max_pclk: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = { let mut __UNIQUE_ID_x__745: u64 = count;
let mut __UNIQUE_ID_y__746: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__745) < (__UNIQUE_ID_y__746)) { __UNIQUE_ID_x__745 } else { __UNIQUE_ID_y__746 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
        return (0 as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
    if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((((&raw mut (max_pclk))) as *mut u32)) as *mut i32))) != ((0 as i32))) {
        return (0 as i64);
    }
    if ((max_pclk) > ((*((*(debug)).parser)).max_pclk_khz)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]requested: %d, max_pclk_khz:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_pclk, (*((*(debug)).parser)).max_pclk_khz);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]requested: %d, max_pclk_khz:%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_max_pclk_khz_write\0".as_ptr()) as *const u8), (*(get_current())).pid, max_pclk, (*((*(debug)).parser)).max_pclk_khz) };
    } else {
        ((*(debug)).dp_debug).max_pclk_khz = max_pclk;
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]max_pclk_khz: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_pclk);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]max_pclk_khz: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, max_pclk);
            } else {
                (0 as i32);
            }
        }
    }
    return ((len) as i64);
}

// source line 916
unsafe extern "C" fn dp_debug_max_pclk_khz_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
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
    if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"max_pclk_khz = %d, org: %d\n\0".as_ptr()) as *const u8), ((*(debug)).dp_debug).max_pclk_khz, (*((*(debug)).parser)).max_pclk_khz)) as u32)); len = __nv; __nv };
    len = (({ let mut __UNIQUE_ID_x__747: u64 = count;
let mut __UNIQUE_ID_y__748: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__747) < (__UNIQUE_ID_y__748)) { __UNIQUE_ID_x__747 } else { __UNIQUE_ID_y__748 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 949
unsafe extern "C" fn dp_debug_mst_sideband_mode_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut mst_sideband_mode: i32 = 0 as i32;
    let mut mst_port_cnt: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__749: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__750: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        mst_sideband_mode = (0 as i32);
        mst_port_cnt = (0 as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        len = { let mut __UNIQUE_ID_x__749: u64 = count;
let mut __UNIQUE_ID_y__750: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__749) < (__UNIQUE_ID_y__750)) { __UNIQUE_ID_x__749 } else { __UNIQUE_ID_y__750 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d %u\0".as_ptr()) as *const u8), (((&raw mut (mst_sideband_mode))) as *mut i32), (((&raw mut (mst_port_cnt))) as *mut u32))) != ((2 as i32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_debug_mst_sideband_mode_write\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_bail;
        }
        if (!((mst_port_cnt) != 0)) {
            mst_port_cnt = (((1 as i32)) as u32);
        }
        (*(debug)).mst_edid_idx = (0 as u32);
        if (mst_sideband_mode) != 0 {
            dp_debug_disable_sim_mode(debug, (((16 as i32)) as u32));
        } else {
            dp_debug_enable_sim_mode(debug, (((16 as i32)) as u32));
        }
        dp_sim_update_port_num((*(debug)).sim_bridge, mst_port_cnt);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((!((mst_sideband_mode) != 0))) as u8);
        dp_sim_write_dpcd_reg((*(debug)).sim_bridge, (((((&raw mut (buf))) as *mut u8)) as *const u8), (((1 as i32)) as u32), (((33 as i32)) as u32));
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]mst_sideband_mode: %d port_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_sideband_mode, mst_port_cnt);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_sideband_mode: %d port_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_sideband_mode, mst_port_cnt);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return ((count) as i64);
    0 as i64
}

// source line 1000
unsafe extern "C" fn dp_debug_tpg_write(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut tpg_pattern: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__751: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__752: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        tpg_pattern = (0 as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__751: u64 = count;
let mut __UNIQUE_ID_y__752: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__751) < (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_bail;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tpg_pattern))) as *mut u32)) as *mut i32))) != ((0 as i32))) {
            break '__lbl_bail;
        }
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]tpg_pattern: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, tpg_pattern);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]tpg_pattern: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, tpg_pattern);
                } else {
                    (0 as i32);
                }
            }
        }
        if ((tpg_pattern) == (((*(debug)).dp_debug).tpg_pattern)) {
            break '__lbl_bail;
        }
        if !((*(debug)).panel).is_null() {
            (((*((*(debug)).panel)).tpg_config).unwrap_unchecked())((*(debug)).panel, tpg_pattern);
        }
        ((*(debug)).dp_debug).tpg_pattern = tpg_pattern;
    } // label: bail
    return ((len) as i64);
    0 as i64
}

// source line 1037
unsafe extern "C" fn dp_debug_write_exe_mode(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__753: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__754: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__753: u64 = count;
let mut __UNIQUE_ID_y__754: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__753) < (__UNIQUE_ID_y__754)) { __UNIQUE_ID_x__753 } else { __UNIQUE_ID_y__754 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%3s\0".as_ptr()) as *const u8), (((&raw mut (*(debug)).exe_mode)) as *mut u8))) != ((1 as i32))) {
            break '__lbl_end;
        }
        if (((((strcmp((((((&raw mut (*(debug)).exe_mode)) as *mut u8)) as *const u8), ((b"hw\0".as_ptr()) as *const u8))) != 0) && ((strcmp((((((&raw mut (*(debug)).exe_mode)) as *mut u8)) as *const u8), ((b"sw\0".as_ptr()) as *const u8))) != 0))) && ((strcmp((((((&raw mut (*(debug)).exe_mode)) as *mut u8)) as *const u8), ((b"all\0".as_ptr()) as *const u8))) != 0)) {
            break '__lbl_end;
        }
        (((*((*(debug)).catalog)).set_exe_mode).unwrap_unchecked())((*(debug)).catalog, (((&raw mut (*(debug)).exe_mode)) as *mut u8));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1069
unsafe extern "C" fn dp_debug_read_connected(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((((&raw mut (buf))) as *mut u8), (((8 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*((*(debug)).hpd)).hpd_high) as i32))) as u32)); len = __nv; __nv };
    len = (({ let mut __UNIQUE_ID_x__755: u64 = count;
let mut __UNIQUE_ID_y__756: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__755) < (__UNIQUE_ID_y__756)) { __UNIQUE_ID_x__755 } else { __UNIQUE_ID_y__756 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1092
unsafe extern "C" fn dp_debug_write_hdcp(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut hdcp: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__757: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__758: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        hdcp = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__757: u64 = count;
let mut __UNIQUE_ID_y__758: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__757) < (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (hdcp))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        ((*(debug)).dp_debug).hdcp_disabled = (!((hdcp) != 0));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1121
unsafe extern "C" fn dp_debug_read_hdcp(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = (((128u64)) as u32);
    len = (({ let mut __UNIQUE_ID_x__759: u64 = count;
let mut __UNIQUE_ID_y__760: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__759) < (__UNIQUE_ID_y__760)) { __UNIQUE_ID_x__759 } else { __UNIQUE_ID_y__760 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut ((*(debug)).dp_debug).hdcp_status)) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1143
unsafe extern "C" fn dp_debug_check_buffer_overflow(mut rc: i32, mut max_size: *mut i32, mut len: *mut i32) -> i32 {
    if ((rc) >= ((*(max_size)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]buffer overflow\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]buffer overflow\n\0".as_ptr()) as *const u8), ((b"dp_debug_check_buffer_overflow\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = (len) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(rc); *__lp = __nv; __nv };
    (*(max_size)) = (((4096 as i32)).wrapping_sub((*(len))));
    return (0 as i32);
}

// source line 1155
unsafe extern "C" fn dp_debug_read_edid_modes(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__761: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__762: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u32);
        ret = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        rc = (0 as i32);
        if (!(!(debug).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_edid_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        connector = (*((*(debug)).connector));
        if (!(!(connector).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_edid_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((*(ppos))) != 0 {
            break '__lbl_error;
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
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        mutex_lock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        {
            mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                ret = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"%s %d %d %d %d %d 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).name)) as *mut u8), drm_mode_vrefresh(((mode) as *const drm_display_mode)), (*(mode)).picture_aspect_ratio, (((*(mode)).htotal) as i32), (((*(mode)).vtotal) as i32), (*(mode)).clock, (*(mode)).flags)) as u32);
                if (dp_debug_check_buffer_overflow(((ret) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        len = (({ let mut __UNIQUE_ID_x__761: u64 = count;
let mut __UNIQUE_ID_y__762: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__761) < (__UNIQUE_ID_y__762)) { __UNIQUE_ID_x__761 } else { __UNIQUE_ID_y__762 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    return ((rc) as i64);
    0 as i64
}

// source line 1214
unsafe extern "C" fn dp_debug_read_edid_modes_mst(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__763: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__764: u64 = 0 as u64;
    '__lbl_clean: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u32);
        ret = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        if (!(!(debug).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_edid_modes_mst\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        connector = drm_connector_lookup((*((*((*(debug)).connector)))).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), (*(debug)).mst_con_id);
        if (!(!(connector).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_edid_modes_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id) };
            }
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
            break '__lbl_clean;
        }
        mutex_lock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        {
            mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                ret = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"%s %d %d %d %d %d 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).name)) as *mut u8), drm_mode_vrefresh(((mode) as *const drm_display_mode)), (*(mode)).picture_aspect_ratio, (((*(mode)).htotal) as i32), (((*(mode)).vtotal) as i32), (*(mode)).clock, (*(mode)).flags)) as u32);
                if (dp_debug_check_buffer_overflow(((ret) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        len = (({ let mut __UNIQUE_ID_x__763: u64 = count;
let mut __UNIQUE_ID_y__764: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__763) < (__UNIQUE_ID_y__764)) { __UNIQUE_ID_x__763 } else { __UNIQUE_ID_y__764 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            len = ((((14 as i32)).wrapping_neg()) as u32);
            break '__lbl_clean;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: clean
    kfree(((buf) as *const core::ffi::c_void));
    drm_connector_put(connector);
    return ((len) as i64);
    0 as i64
}

// source line 1267
unsafe extern "C" fn dp_debug_read_mst_con_id(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__765: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__766: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u32);
        ret = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        rc = (0 as i32);
        if (!(!(debug).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_mst_con_id\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((*(ppos))) != 0 {
            break '__lbl_error;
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
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = ((snprintf(buf, ((max_size) as u64), ((b"%u\n\0".as_ptr()) as *const u8), (*(debug)).mst_con_id)) as u32);
        { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
        len = (({ let mut __UNIQUE_ID_x__765: u64 = count;
let mut __UNIQUE_ID_y__766: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__765) < (__UNIQUE_ID_y__766)) { __UNIQUE_ID_x__765 } else { __UNIQUE_ID_y__766 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    return ((rc) as i64);
    0 as i64
}

// source line 1308
unsafe extern "C" fn dp_debug_read_mst_conn_info(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__767: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__768: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u32);
        ret = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        rc = (0 as i32);
        if (!(!(debug).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_mst_conn_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((*(ppos))) != 0 {
            break '__lbl_error;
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
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        drm_connector_list_iter_begin((*((*((*(debug)).connector)))).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
            sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            display = (((*(sde_conn)).display) as *mut dp_display);
            if (((!(!((*(sde_conn)).mst_port).is_null()))) || ((((*(display)).base_connector) != ((*((*(debug)).connector)))))) {
                continue '__kf_loop_1;
            }
            ret = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"conn name:%s, conn id:%d state:%d\n\0".as_ptr()) as *const u8), (*(connector)).name, ((*(connector)).base).id, (*(connector)).status)) as u32);
            if (dp_debug_check_buffer_overflow(((ret) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                break '__kf_loop_1;
            }
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        len = (({ let mut __UNIQUE_ID_x__767: u64 = count;
let mut __UNIQUE_ID_y__768: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__767) < (__UNIQUE_ID_y__768)) { __UNIQUE_ID_x__767 } else { __UNIQUE_ID_y__768 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    return ((rc) as i64);
    0 as i64
}

// source line 1366
unsafe extern "C" fn dp_debug_read_info(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut rc: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__769: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__770: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u32);
        rc = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        if (!(!(debug).is_null())) {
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
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tstate=0x%x\n\0".as_ptr()) as *const u8), (*((*(debug)).aux)).state)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tlink_rate=%u\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).link_info).rate)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tnum_lanes=%u\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).link_info).num_lanes)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tresolution=%dx%d@%dHz\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).h_active, ((*((*(debug)).panel)).pinfo).v_active, ((*((*(debug)).panel)).pinfo).refresh_rate)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tpclock=%dKHz\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).pixel_clk_khz)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tbpp=%d\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).bpp)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\ttest_req=%s\n\0".as_ptr()) as *const u8), dp_link_get_test_name((*((*(debug)).link)).sink_request))) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tlane_count=%d\n\0".as_ptr()) as *const u8), ((*((*(debug)).link)).link_params).lane_count)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tbw_code=%d\n\0".as_ptr()) as *const u8), ((*((*(debug)).link)).link_params).bw_code)) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tv_level=%d\n\0".as_ptr()) as *const u8), ((((*((*(debug)).link)).phy_params).v_level) as i32))) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tp_level=%d\n\0".as_ptr()) as *const u8), ((((*((*(debug)).link)).phy_params).p_level) as i32))) as u32);
        if (dp_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        len = (({ let mut __UNIQUE_ID_x__769: u64 = count;
let mut __UNIQUE_ID_y__770: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__769) < (__UNIQUE_ID_y__770)) { __UNIQUE_ID_x__769 } else { __UNIQUE_ID_y__770 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 1454
unsafe extern "C" fn dp_debug_bw_code_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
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
    if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"max_bw_code = %d\n\0".as_ptr()) as *const u8), (*((*(debug)).panel)).max_bw_code)) as u32)); len = __nv; __nv };
    len = (({ let mut __UNIQUE_ID_x__771: u64 = count;
let mut __UNIQUE_ID_y__772: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__771) < (__UNIQUE_ID_y__772)) { __UNIQUE_ID_x__771 } else { __UNIQUE_ID_y__772 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 1485
unsafe extern "C" fn dp_debug_tpg_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((((&raw mut (buf))) as *mut u8), (((8 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*(debug)).dp_debug).tpg_pattern)) as u32)); len = __nv; __nv };
    len = (({ let mut __UNIQUE_ID_x__773: u64 = count;
let mut __UNIQUE_ID_y__774: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__773) < (__UNIQUE_ID_y__774)) { __UNIQUE_ID_x__773 } else { __UNIQUE_ID_y__774 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1508
unsafe extern "C" fn dp_debug_print_hdr_params_to_buf(mut connector: *mut drm_connector, mut buf: *mut u8, mut size: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut hdr: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut rowsize: u32 = 0 as u32;
    let mut rem: u32 = 0 as u32;
    let mut dhdr: *mut sde_connector_dyn_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_dyn_hdr_metadata);
    let mut __UNIQUE_ID_x__775: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__776: u32 = 0 as u32;
    '__lbl_error: {
        len = (0 as u32);
        max_size = size;
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        hdr = (((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"============SINK HDR PARAMETERS===========\n\0".as_ptr()) as *const u8));
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"eotf = %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_eotf);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"type_one = %d\n\0".as_ptr()) as *const u8), (((*(c_conn)).hdr_metadata_type_one) as i32));
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"hdr_plus_app_ver = %d\n\0".as_ptr()) as *const u8), (((*(c_conn)).hdr_plus_app_ver) as i32));
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"max_luminance = %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_max_luminance);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"avg_luminance = %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_avg_luminance);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"min_luminance = %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_min_luminance);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"============VIDEO HDR PARAMETERS===========\n\0".as_ptr()) as *const u8));
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"hdr_state = %d\n\0".as_ptr()) as *const u8), (*(hdr)).hdr_state);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"hdr_supported = %d\n\0".as_ptr()) as *const u8), (*(hdr)).hdr_supported);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"eotf = %d\n\0".as_ptr()) as *const u8), (*(hdr)).eotf);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"white_point_x = %d\n\0".as_ptr()) as *const u8), (*(hdr)).white_point_x);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"white_point_y = %d\n\0".as_ptr()) as *const u8), (*(hdr)).white_point_y);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"max_luminance = %d\n\0".as_ptr()) as *const u8), (*(hdr)).max_luminance);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"min_luminance = %d\n\0".as_ptr()) as *const u8), (*(hdr)).min_luminance);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"max_content_light_level = %d\n\0".as_ptr()) as *const u8), (*(hdr)).max_content_light_level);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"min_content_light_level = %d\n\0".as_ptr()) as *const u8), (*(hdr)).max_average_light_level);
        if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((3 as i32)) as u32)))) { break '__kf_loop_1; }
                rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"primaries_x[%d] = %d\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(hdr)).display_primaries_x)) as *mut u32)).wrapping_offset((i) as isize)));
                if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                    break '__lbl_error;
                }
                rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"primaries_y[%d] = %d\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(hdr)).display_primaries_y)) as *mut u32)).wrapping_offset((i) as isize)));
                if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                    break '__lbl_error;
                }
            }
        }
        if ((((*(hdr)).hdr_plus_payload) != 0) && (((*(hdr)).hdr_plus_payload_size) != 0)) {
            rowsize = (((16 as i32)) as u32);
            dhdr = (((&raw mut (*(c_state)).dyn_hdr_meta)) as *mut sde_connector_dyn_hdr_metadata);
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add(rowsize); i = __nv; __nv }; }
                    if !(((i) < ((((*(dhdr)).dynamic_hdr_payload_size) as u32)))) { break '__kf_loop_2; }
                    rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"DHDR: \0".as_ptr()) as *const u8));
                    if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                        break '__lbl_error;
                    }
                    rem = (((((*(dhdr)).dynamic_hdr_payload_size) as u32)).wrapping_sub(i));
                    rc = hex_dump_to_buffer((((((((((&raw mut (*(dhdr)).dynamic_hdr_payload)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8)) as *const core::ffi::c_void), (({ let mut __UNIQUE_ID_x__775: u32 = rowsize;
let mut __UNIQUE_ID_y__776: u32 = rem;
{
    {
    }
}
(if ((__UNIQUE_ID_x__775) < (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) }) as u64), ((rowsize) as i32), (1 as i32), (buf).wrapping_offset((len) as isize), ((max_size) as u64), ((0 as i32)) != 0);
                    if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                        break '__lbl_error;
                    }
                    rc = snprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\n\0".as_ptr()) as *const u8));
                    if (dp_debug_check_buffer_overflow(rc, (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                        break '__lbl_error;
                    }
                }
            }
        }
        return ((len) as i32);
    } // label: error
    return ((75 as i32)).wrapping_neg();
    0 as i32
}

// source line 1652
unsafe extern "C" fn dp_debug_read_hdr(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut max_size: u32 = (((4096 as i32)) as u32);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    if (!(!(debug).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    connector = (*((*(debug)).connector));
    if (!(!(connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    len = ((dp_debug_print_hdr_params_to_buf(connector, buf, max_size)) as u32);
    if ((len) == (((((75 as i32)).wrapping_neg()) as u32))) {
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    }
    len = (({ let mut __UNIQUE_ID_x__778: u64 = count;
let mut __UNIQUE_ID_y__779: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__778) < (__UNIQUE_ID_y__779)) { __UNIQUE_ID_x__778 } else { __UNIQUE_ID_y__779 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 1697
unsafe extern "C" fn dp_debug_read_hdr_mst(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (((*(file)).private_data) as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut max_size: u32 = (((4096 as i32)) as u32);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut in_list: bool = ((0 as i32)) != 0;
    if (!(!(debug).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_hdr_mst\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    drm_connector_list_iter_begin((*((*((*(debug)).connector)))).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        if ((((*(connector)).base).id) == ((*(debug)).mst_con_id)) {
            in_list = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    if (!(in_list)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector %u not in mst list\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_hdr_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).mst_con_id) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(connector).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), ((b"dp_debug_read_hdr_mst\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    len = ((dp_debug_print_hdr_params_to_buf(connector, buf, max_size)) as u32);
    if ((len) == (((((75 as i32)).wrapping_neg()) as u32))) {
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    }
    len = (({ let mut __UNIQUE_ID_x__780: u64 = count;
let mut __UNIQUE_ID_y__781: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__780) < (__UNIQUE_ID_y__781)) { __UNIQUE_ID_x__780 } else { __UNIQUE_ID_y__781 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 1756
unsafe extern "C" fn dp_debug_set_sim_mode(mut debug: *mut dp_debug_private, mut sim: bool) {
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_display);
    let mut panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    if sim {
        ((*(debug)).dp_debug).sim_mode = ((1 as i32)) != 0;
        dp_debug_enable_sim_mode(debug, (((31 as i32)) as u32));
    } else {
        if (*(debug)).hotplug {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[w][%-4d]sim mode off before hotplug disconnect\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]sim mode off before hotplug disconnect\n\0".as_ptr()) as *const u8), ((b"dp_debug_set_sim_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            (((*((*(debug)).hpd)).simulate_connect).unwrap_unchecked())((*(debug)).hpd, ((0 as i32)) != 0);
            (*(debug)).hotplug = ((0 as i32)) != 0;
        }
        (((*((*(debug)).aux)).abort).unwrap_unchecked())((*(debug)).aux, ((1 as i32)) != 0);
        (((*((*(debug)).ctrl)).abort).unwrap_unchecked())((*(debug)).ctrl, ((1 as i32)) != 0);
        ((*(debug)).dp_debug).sim_mode = ((0 as i32)) != 0;
        (*(debug)).mst_edid_idx = (0 as u32);
        dp_debug_disable_sim_mode(debug, (((31 as i32)) as u32));
    }
    drm_connector_list_iter_begin((*((*((*(debug)).connector)))).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); connector = __v; __v }).is_null() {
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        display = (((*(sde_conn)).display) as *mut dp_display);
        if (((*(display)).base_connector) == ((*((*(debug)).connector)))) {
            panel = (((*(sde_conn)).drv_panel) as *mut dp_panel);
            if !(panel).is_null() {
                (*(panel)).mode_override = ((0 as i32)) != 0;
                (*(panel)).mst_hide = ((0 as i32)) != 0;
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((sim) as i32)) != 0 { ((b"[ON]\0".as_ptr()) as *mut u8) } else { ((b"[OFF]\0".as_ptr()) as *mut u8) }));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((sim) as i32)) != 0 { ((b"[ON]\0".as_ptr()) as *mut u8) } else { ((b"[OFF]\0".as_ptr()) as *mut u8) })) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]%s\n\0".as_ptr()) as *const u8), ((b"dp_debug_set_sim_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((sim) as i32)) != 0 { ((b"[ON]\0".as_ptr()) as *mut u8) } else { ((b"[OFF]\0".as_ptr()) as *mut u8) })) };
            }
        }
    }
}

// source line 1805
unsafe extern "C" fn dp_debug_write_sim(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut sim: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__782: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__783: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        len = { let mut __UNIQUE_ID_x__782: u64 = count;
let mut __UNIQUE_ID_y__783: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__782) < (__UNIQUE_ID_y__783)) { __UNIQUE_ID_x__782 } else { __UNIQUE_ID_y__783 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (sim))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        dp_debug_set_sim_mode(debug, (sim) != 0);
    } // label: end
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return ((len) as i64);
    0 as i64
}

// source line 1837
unsafe extern "C" fn dp_debug_write_attention(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut vdo: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__784: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__785: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__784: u64 = count;
let mut __UNIQUE_ID_y__785: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__784) < (__UNIQUE_ID_y__785)) { __UNIQUE_ID_x__784 } else { __UNIQUE_ID_y__785 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (vdo))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        (((*((*(debug)).hpd)).simulate_attention).unwrap_unchecked())((*(debug)).hpd, vdo);
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1866
unsafe extern "C" fn dp_debug_write_dump(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__786: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__787: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        len = (0 as u64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__786: u64 = count;
let mut __UNIQUE_ID_y__787: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__786) < (__UNIQUE_ID_y__787)) { __UNIQUE_ID_x__786 } else { __UNIQUE_ID_y__787 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%31s\0".as_ptr()) as *const u8), (((&raw mut (*(debug)).reg_dump)) as *mut u8))) != ((1 as i32))) {
            break '__lbl_end;
        }
        if (!((strcmp((((((&raw mut (*(debug)).reg_dump)) as *mut u8)) as *const u8), ((b"qfprom_physical\0".as_ptr()) as *const u8))) != 0)) {
            sized_strscpy((((&raw mut (*(debug)).reg_dump)) as *mut u8), ((b"clear\0".as_ptr()) as *const u8), (32 as u64));
        }
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1896
unsafe extern "C" fn dp_debug_read_dump(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut prefix: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut __UNIQUE_ID_x__788: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__789: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        debug = (((*(file)).private_data) as *mut dp_debug_private);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        if (((!((*((*(debug)).hpd)).hpd_high))) || ((!((strlen((((((&raw mut (*(debug)).reg_dump)) as *mut u8)) as *const u8))) != 0)))) {
            break '__lbl_end;
        }
        rc = (((*((*(debug)).catalog)).get_reg_dump).unwrap_unchecked())((*(debug)).catalog, (((&raw mut (*(debug)).reg_dump)) as *mut u8), (((&raw mut (buf))) as *mut *mut u8), (((&raw mut (len))) as *mut u32));
        if (rc) != 0 {
            break '__lbl_end;
        }
        snprintf((((&raw mut (prefix))) as *mut u8), (32u64), ((b"%s: \0".as_ptr()) as *const u8), (((&raw mut (*(debug)).reg_dump)) as *mut u8));
        print_hex_dump_debug((((((&raw mut (prefix))) as *mut u8)) as *const u8), (0 as i32), (16 as i32), (4 as i32), ((buf) as *const core::ffi::c_void), ((len) as u64), ((0 as i32)) != 0);
        len = (({ let mut __UNIQUE_ID_x__788: u64 = count;
let mut __UNIQUE_ID_y__789: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__788) < (__UNIQUE_ID_y__789)) { __UNIQUE_ID_x__788 } else { __UNIQUE_ID_y__789 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 2066
unsafe extern "C" fn dp_debug_init_mst(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"mst_con_id\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_con_id_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create mst_con_id failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create mst_con_id failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"mst_con_info\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_conn_info_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create mst_conn_info failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create mst_conn_info failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"mst_con_add\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_con_add_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        __drm_err(((b"[%s] debugfs create mst_con_add failed, rc=%d\n\0".as_ptr()) as *const u8), (*(debug)).name, rc);
        return rc;
    }
    file = debugfs_create_file_full(((b"mst_con_remove\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_con_remove_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        __drm_err(((b"[%s] debugfs create mst_con_remove failed, rc=%d\n\0".as_ptr()) as *const u8), (*(debug)).name, rc);
        return rc;
    }
    file = debugfs_create_file_full(((b"mst_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_mode_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs mst_mode failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs mst_mode failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"mst_sideband_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mst_sideband_mode_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs mst_sideband_mode failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs mst_sideband_mode failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_mst\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    debugfs_create_u32(((b"mst_edid_idx\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*(debug)).mst_edid_idx)) as *mut u32));
    return rc;
}

// source line 2130
unsafe extern "C" fn dp_debug_init_link(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"max_bw_code\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (bw_code_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs max_bw_code failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs max_bw_code failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_link\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"max_pclk_khz\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (max_pclk_khz_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs max_pclk_khz failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs max_pclk_khz failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_link\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    debugfs_create_u32(((b"max_lclk_khz\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).parser)).max_lclk_khz)) as *mut u32));
    debugfs_create_u32(((b"lane_count\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).panel)).lane_count)) as *mut u32));
    debugfs_create_u32(((b"link_bw_code\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).panel)).link_bw_code)) as *mut u32));
    debugfs_create_u32(((b"max_bpp\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).panel)).max_supported_bpp)) as *mut u32));
    file = debugfs_create_file_full(((b"mmrm_clk_cb\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (mmrm_clk_cb_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs mmrm_clk_cb failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs mmrm_clk_cb failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_link\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    return rc;
}

// source line 2172
unsafe extern "C" fn dp_debug_init_hdcp(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    debugfs_create_bool(((b"hdcp_wait_sink_sync\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).hdcp_wait_sink_sync)) as *mut bool));
    debugfs_create_bool(((b"force_encryption\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).force_encryption)) as *mut bool));
    return rc;
}

// source line 2184
unsafe extern "C" fn dp_debug_init_sink_caps(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"edid_modes\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (edid_modes_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create edid_modes failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create edid_modes failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"edid_modes_mst\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (edid_modes_mst_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create edid_modes_mst failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create edid_modes_mst failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"edid\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (edid_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs edid failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs edid failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"dpcd\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dpcd_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs dpcd failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs dpcd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"crc\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (crc_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs crc failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"drm_dp\0".as_ptr()) as *mut u8), rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs crc failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"drm_dp\0".as_ptr()) as *mut u8), rc) };
        }
        return rc;
    }
    return rc;
}

// source line 2236
unsafe extern "C" fn dp_debug_init_status(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"dp_debug\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dp_debug_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create file failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create file failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"connected\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (connected_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs connected failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs connected failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"hdr\0".as_ptr()) as *const u8), (((256 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdr_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs hdr failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs hdr failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"hdr_mst\0".as_ptr()) as *const u8), (((256 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdr_mst_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs hdr_mst failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs hdr_mst failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"hdcp\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdcp_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs hdcp failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs hdcp failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    return rc;
}

// source line 2287
unsafe extern "C" fn dp_debug_init_sim(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"hpd\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hpd_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs hpd failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs hpd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sim\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"sim\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs sim failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs sim failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sim\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"attention\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (attention_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs attention failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs attention failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_sim\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    debugfs_create_bool(((b"skip_uevent\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).skip_uevent)) as *mut bool));
    debugfs_create_bool(((b"force_multi_func\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).hpd)).force_multi_func)) as *mut bool));
    debugfs_create_bool(((b"read_edid_error\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).read_edid_error)) as *mut bool));
    return rc;
}

// source line 2327
unsafe extern "C" fn dp_debug_init_dsc_fec(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    debugfs_create_bool(((b"dsc_feature_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).parser)).dsc_feature_enable)) as *mut bool));
    debugfs_create_bool(((b"fec_feature_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).parser)).fec_feature_enable)) as *mut bool));
    return rc;
}

// source line 2339
unsafe extern "C" fn dp_debug_init_tpg(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"tpg_ctrl\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (tpg_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs tpg failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs tpg failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_tpg\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    return rc;
}

// source line 2356
unsafe extern "C" fn dp_debug_init_reg_dump(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"exe_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (exe_mode_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs register failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs register failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    file = debugfs_create_file_full(((b"dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dump_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs dump failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs dump failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        }
        return rc;
    }
    return rc;
}

// source line 2383
unsafe extern "C" fn dp_debug_init_feature_toggle(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    debugfs_create_bool(((b"ssc_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).pll)).ssc_en)) as *mut bool));
    debugfs_create_bool(((b"widebus_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).parser)).has_widebus)) as *mut bool));
    return rc;
}

// source line 2395
unsafe extern "C" fn dp_debug_init_configs(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    debugfs_create_ulong(((b"connect_notification_delay_ms\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).connect_notification_delay_ms)) as *mut u64));
    ((*(debug)).dp_debug).connect_notification_delay_ms = (((150 as i32)) as u64);
    debugfs_create_u32(((b"disconnect_delay_ms\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).dp_debug).disconnect_delay_ms)) as *mut u32));
    ((*(debug)).dp_debug).disconnect_delay_ms = (0 as u32);
    return rc;
}

// source line 2414
unsafe extern "C" fn dp_debug_init_fifo_error(mut debug: *mut dp_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    debugfs_create_bool(((b"fifo_error_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut (*((*(debug)).parser)).fifo_error_enable)) as *mut bool));
    return rc;
}

// source line 2423
unsafe extern "C" fn dp_debug_init(mut dp_debug: *mut dp_debug) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        '__lbl_error_remove_dir: {
            rc = (0 as i32);
            debug = { {
}
(((((((dp_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_debug_private) };
            (*(debug)).name = ((of_get_property((((*((*(debug)).dev)).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
            if (!(!((*(debug)).name).is_null())) {
                (*(debug)).name = ((b"drm_dp\0".as_ptr()) as *const u8);
            }
            dir = debugfs_create_dir((*(debug)).name, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                if (!(!(dir).is_null())) {
                    rc = ((22 as i32)).wrapping_neg();
                } else {
                    rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                }
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
                }
                break '__lbl_error;
            }
            (*(debug)).root = dir;
            rc = dp_debug_init_status(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_sink_caps(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_mst(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_link(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_hdcp(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_sim(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_dsc_fec(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_tpg(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_reg_dump(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_feature_toggle(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_configs(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = dp_debug_init_fifo_error(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            return (0 as i32);
        } // label: error_remove_dir
        debugfs_remove(dir);
    } // label: error
    return rc;
    0 as i32
}

// source line 2509
unsafe extern "C" fn dp_debug_abort(mut dp_debug: *mut dp_debug) {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    if (!(!(dp_debug).is_null())) {
        return;
    }
    debug = { {
}
(((((((dp_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_debug_private) };
    mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
    (*(debug)).hotplug = ((0 as i32)) != 0;
    dp_debug_set_sim_mode(debug, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
}

// source line 2525
unsafe extern "C" fn dp_debug_set_mst_con(mut dp_debug: *mut dp_debug, mut con_id: i32) {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    if (!(!(dp_debug).is_null())) {
        return;
    }
    debug = { {
}
(((((((dp_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_debug_private) };
    mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
    (*(debug)).mst_con_id = ((con_id) as u32);
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]Selecting mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Selecting mst connector %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Selecting mst connector %d\n\0".as_ptr()) as *const u8), ((b"dp_debug_set_mst_con\0".as_ptr()) as *const u8), (*(get_current())).pid, con_id) };
            }
        }
    }
}

// source line 2539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_debug_get(mut r#in: *mut dp_debug_in) -> *mut dp_debug {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    let mut dp_debug: *mut dp_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        if (((((((((((((!(!((*(r#in)).dev).is_null()))) || ((!(!((*(r#in)).panel).is_null()))))) || ((!(!((*(r#in)).hpd).is_null()))))) || ((!(!((*(r#in)).link).is_null()))))) || ((!(!((*(r#in)).catalog).is_null()))))) || ((!(!((*(r#in)).ctrl).is_null()))))) || ((!(!((*(r#in)).pll).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_debug_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        debug = ((devm_kzalloc((*(r#in)).dev, (408u64), (3264 as u32))) as *mut dp_debug_private);
        if (!(!(debug).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(debug)).hpd = (*(r#in)).hpd;
        (*(debug)).link = (*(r#in)).link;
        (*(debug)).panel = (*(r#in)).panel;
        (*(debug)).aux = (*(r#in)).aux;
        (*(debug)).dev = (*(r#in)).dev;
        (*(debug)).connector = (*(r#in)).connector;
        (*(debug)).catalog = (*(r#in)).catalog;
        (*(debug)).parser = (*(r#in)).parser;
        (*(debug)).ctrl = (*(r#in)).ctrl;
        (*(debug)).pll = (*(r#in)).pll;
        (*(debug)).display = (*(r#in)).display;
        dp_debug = (((&raw mut (*(debug)).dp_debug)) as *mut dp_debug);
        {
            __mutex_init((((&raw mut (*(debug)).lock)) as *mut mutex), ((b"&debug->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        rc = dp_debug_init(dp_debug);
        if (rc) != 0 {
            devm_kfree((*(r#in)).dev, ((debug) as *const core::ffi::c_void));
            break '__lbl_error;
        }
        (*((*(debug)).aux)).access_lock = (((&raw mut (*(debug)).lock)) as *mut mutex);
        (*(dp_debug)).abort = Some(dp_debug_abort);
        (*(dp_debug)).set_mst_con = Some(dp_debug_set_mst_con);
        (*(dp_debug)).max_pclk_khz = (*((*(debug)).parser)).max_pclk_khz;
        return dp_debug;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_debug);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug)
}

// source line 2591
unsafe extern "C" fn dp_debug_deinit(mut dp_debug: *mut dp_debug) -> i32 {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    if (!(!(dp_debug).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    debug = { {
}
(((((((dp_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_debug_private) };
    debugfs_remove((*(debug)).root);
    if !((*(debug)).sim_bridge).is_null() {
        dp_sim_destroy_bridge((*(debug)).sim_bridge);
    }
    return (0 as i32);
}

// source line 2608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_debug_put(mut dp_debug: *mut dp_debug) {
    let mut debug: *mut dp_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_debug_private);
    if (!(!(dp_debug).is_null())) {
        return;
    }
    debug = { {
}
(((((((dp_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((160 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_debug_private) };
    dp_debug_deinit(dp_debug);
    mutex_destroy((((&raw mut (*(debug)).lock)) as *mut mutex));
    devm_kfree((*(debug)).dev, ((debug) as *const core::ffi::c_void));
}

