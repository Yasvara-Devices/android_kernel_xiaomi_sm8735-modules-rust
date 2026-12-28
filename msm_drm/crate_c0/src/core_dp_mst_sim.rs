// ===========================================================================
// LAYER 1: Module Core Logic — dp_mst_sim
// Source: qcom/opensource/display-drivers/msm/dp/dp_mst_sim.c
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
    pub static output_port: dp_mst_sim_port = unsafe { { let mut __init: dp_mst_sim_port = core::mem::zeroed();
__init.input = ((0 as i32)) != 0;
__init.mcs = ((0 as i32)) != 0;
__init.ddps = ((1 as i32)) != 0;
__init.pdt = (((3 as i32)) as u8);
__init.ldps = ((0 as i32)) != 0;
__init.dpcd_rev = (((18 as i32)) as u8);
__init.peer_guid[0] = (0 as u8);
__init.peer_guid[1] = (0 as u8);
__init.peer_guid[2] = (0 as u8);
__init.peer_guid[3] = (0 as u8);
__init.peer_guid[4] = (0 as u8);
__init.peer_guid[5] = (0 as u8);
__init.peer_guid[6] = (0 as u8);
__init.peer_guid[7] = (0 as u8);
__init.peer_guid[8] = (0 as u8);
__init.peer_guid[9] = (0 as u8);
__init.peer_guid[10] = (0 as u8);
__init.peer_guid[11] = (0 as u8);
__init.peer_guid[12] = (0 as u8);
__init.peer_guid[13] = (0 as u8);
__init.peer_guid[14] = (0 as u8);
__init.peer_guid[15] = (0 as u8);
__init.num_sdp_streams = (0 as u8);
__init.num_sdp_stream_sinks = (0 as u8);
__init.full_pbn = (((2520 as i32)) as u16);
__init.avail_pbn = (((2520 as i32)) as u16);
__init.edid = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init.edid_size = (0 as u32);
__init } };
    pub static sim_edid_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_edid);
__init } };
    pub static sim_mst_hpd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_mst_hpd);
__init } };
    pub static sim_dpcd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_dpcd);
__init.read = Some(dp_sim_debug_read_dpcd);
__init } };
    pub static sim_hpd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_hpd);
__init } };
    pub static sim_skip_link_training_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_skip_link_training);
__init } };
    pub static sim_skip_edid_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_skip_edid);
__init } };
    pub static sim_skip_dpcd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_skip_dpcd);
__init } };
    pub static sim_skip_config_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_skip_config);
__init } };
    pub static sim_mst_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(dp_sim_debug_write_mst_mode);
__init } };
}
use __globals::output_port;
use __globals::sim_edid_fops;
use __globals::sim_mst_hpd_fops;
use __globals::sim_dpcd_fops;
use __globals::sim_hpd_fops;
use __globals::sim_skip_link_training_fops;
use __globals::sim_skip_edid_fops;
use __globals::sim_skip_dpcd_fops;
use __globals::sim_skip_config_fops;
use __globals::sim_mst_mode_fops;

// source line 95
unsafe extern "C" fn dp_sim_register_hpd(mut bridge: *mut dp_aux_bridge, mut hpd_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, bool, bool) -> i32>, mut dev: *mut core::ffi::c_void) -> i32 {
    let mut sim_dev: *mut dp_sim_device = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
    (*(sim_dev)).host_dev = dev;
    (*(sim_dev)).hpd_cb = hpd_cb;
    if (*(sim_dev)).skip_hpd {
        ((hpd_cb).unwrap_unchecked())(dev, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 109
unsafe extern "C" fn dp_sim_read_dpcd(mut sim_dev: *mut dp_sim_device, mut addr: u32) -> u8 {
    let mut reg: *mut dp_sim_dpcd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_dpcd_reg);
    if ((addr) < ((((2048 as i32)) as u32))) {
        return (*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset((addr) as isize));
    } else {
        {
            reg = { {
}
((((((((*((((&raw mut (*(sim_dev)).dpcd_reg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_sim_dpcd_reg = { {
}
(((((((((*(reg)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) }; reg = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(reg)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sim_dev)).dpcd_reg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(reg)).addr) == (addr)) {
                    return (*(reg)).val;
                }
            }
        }
    }
    return (0 as u8);
}

// source line 126
unsafe extern "C" fn dp_sim_write_dpcd(mut sim_dev: *mut dp_sim_device, mut addr: u32, mut val: u8) {
    let mut dpcd_reg: *mut dp_sim_dpcd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_dpcd_reg);
    if ((addr) < ((((2048 as i32)) as u32))) {
        (*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset((addr) as isize)) = val;
    } else {
        {
            dpcd_reg = { {
}
((((((((*((((&raw mut (*(sim_dev)).dpcd_reg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut dp_sim_dpcd_reg = { {
}
(((((((((*(dpcd_reg)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) }; dpcd_reg = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(dpcd_reg)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sim_dev)).dpcd_reg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(dpcd_reg)).addr) == (addr)) {
                    (*(dpcd_reg)).val = val;
                    return;
                }
            }
        }
        dpcd_reg = ((devm_kzalloc((*(sim_dev)).dev, (24u64), (3264 as u32))) as *mut dp_sim_dpcd_reg);
        if (!(!(dpcd_reg).is_null())) {
            return;
        }
        (*(dpcd_reg)).addr = addr;
        (*(dpcd_reg)).val = val;
        list_add_tail((((&raw mut (*(dpcd_reg)).head)) as *mut list_head), (((&raw mut (*(sim_dev)).dpcd_reg_list)) as *mut list_head));
    }
}

// source line 152
unsafe extern "C" fn dp_sim_read_dpcd_regs(mut sim_dev: *mut dp_sim_device, mut buf: *mut u8, mut size: u32, mut offset: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    if ((((offset).wrapping_add(size))) <= ((((2048 as i32)) as u32))) {
        memcpy(((buf) as *mut core::ffi::c_void), (((((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset((offset) as isize))) as *mut u8)) as *const core::ffi::c_void), ((size) as u64));
    } else {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (size))) { break '__kf_loop_1; }
                (*(buf).wrapping_offset((i) as isize)) = dp_sim_read_dpcd(sim_dev, ((offset).wrapping_add(i)));
            }
        }
    }
    return ((size) as i32);
}

// source line 167
unsafe extern "C" fn dp_sim_read_edid(mut sim_dev: *mut dp_sim_device, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut buf: *mut u8 = (((*(msg)).buffer) as *mut u8);
    let mut addr: u32 = 0 as u32;
    if (((!(((*(sim_dev)).port_num) != 0))) || ((!(((*(msg)).size) != 0)))) {
        return (0 as i32);
    }
    if ((((((*(msg)).request) as i32)) & ((1 as i32)))) != 0 {
        addr = (((((*(sim_dev)).edid_seg_int) << (((8 as i32)) as u32))).wrapping_add((*(sim_dev)).edid_addr));
        if ((((((addr) as u64)).wrapping_add((*(msg)).size))) <= (((((*((*(sim_dev)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size) as u64))) {
            memcpy((*(msg)).buffer, ((((((((*((*(sim_dev)).ports).wrapping_offset(((0 as i32)) as isize))).edid).wrapping_offset((addr) as isize))) as *const u8)) as *const core::ffi::c_void), (*(msg)).size);
        } else {
            if ((addr) < (((*((*(sim_dev)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size)) {
                memcpy((*(msg)).buffer, ((((((((*((*(sim_dev)).ports).wrapping_offset(((0 as i32)) as isize))).edid).wrapping_offset((addr) as isize))) as *const u8)) as *const core::ffi::c_void), ((((((*((*(sim_dev)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size).wrapping_sub(addr))) as u64));
            }
        }
        { let __lp = ((&raw mut (*(sim_dev)).edid_addr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(msg)).size) as u32)); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(sim_dev)).edid_addr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((255 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        if (((*(msg)).address) == ((((48 as i32)) as u32))) {
            (*(sim_dev)).edid_seg = (((*(buf).wrapping_offset(((0 as i32)) as isize))) as u32);
        } else {
            if (((*(msg)).address) == ((((80 as i32)) as u32))) {
                (*(sim_dev)).edid_seg_int = (*(sim_dev)).edid_seg;
                (*(sim_dev)).edid_addr = (((*(buf).wrapping_offset(((0 as i32)) as isize))) as u32);
                (*(sim_dev)).edid_seg = (0 as u32);
            }
        }
    }
    return (((*(msg)).size) as i32);
}

// source line 200
unsafe extern "C" fn dp_sim_link_training(mut sim_dev: *mut dp_sim_device, mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) -> i32 {
    let mut link_status: *mut u8 = (((*(msg)).buffer) as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((((*(msg)).request) as i32)) == ((9 as i32)))) && ((((*(msg)).address) == ((((514 as i32)) as u32))))) {
        if ((*(sim_dev)).link_training_remain) != 0 {
            { let __lp = ((&raw mut (*(sim_dev)).link_training_remain)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            ret = (((((*(drm_aux)).transfer).unwrap_unchecked())(drm_aux, msg)) as i32);
            if ((ret) >= ((0 as i32))) {
                { let __lp = (((link_status).wrapping_offset(((2 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((128 as i32)))) as u8))); *__lp = __nv; __nv };
            }
            return ret;
        }
        memcpy((*(msg)).buffer, (((((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((*(msg)).address) as isize))) as *mut u8)) as *const core::ffi::c_void), (*(msg)).size);
        if (*(sim_dev)).link_training_mismatch {
            (*(link_status).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            (*(link_status).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
        }
        return (((*(msg)).size) as i32);
    }
    if (((((*(msg)).request) as i32)) == ((8 as i32))) {
        if (((*(msg)).address) == ((((259 as i32)) as u32))) {
            let mut mask: u8 = (((27 as i32)) as u8);
            (*(sim_dev)).link_training_mismatch = ((0 as i32)) != 0;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sim_dev)).link_training_lane_cnt))) { break '__kf_loop_1; }
                    if (((((((*(link_status).wrapping_offset((i) as isize))) as i32)) & (((mask) as i32)))) != ((((((*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((((259 as i32)).wrapping_add(i))) as isize))) as i32)) & (((mask) as i32))))) {
                        (*(sim_dev)).link_training_mismatch = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        } else {
            if (((*(msg)).address) == ((((258 as i32)) as u32))) {
                (*(sim_dev)).link_training_remain = (*(sim_dev)).link_training_cnt;
            } else {
                if (((*(msg)).address) == ((((256 as i32)) as u32))) {
                    (*(sim_dev)).link_training_lane_cnt = (((((((*(link_status).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((31 as i32)))) as u32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 267
unsafe extern "C" fn dp_sim_transfer(mut bridge: *mut dp_aux_bridge, mut drm_aux: *mut drm_dp_aux, mut msg: *mut drm_dp_aux_msg) -> i64 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
        mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
        if ((((((*(sim_dev)).skip_link_training) as i32)) != 0) && ((!(((((*(sim_dev)).sim_mode) & ((((8 as i32)) as u32)))) != 0)))) {
            ret = dp_sim_link_training(sim_dev, drm_aux, msg);
            if (ret) != 0 {
                break '__lbl_end;
            }
        }
        if ((((((*(sim_dev)).sim_mode) & ((((16 as i32)) as u32)))) != 0) || (((((*(sim_dev)).skip_mst) as i32)) != 0)) {
            ret = dp_mst_sim_transfer(((*(sim_dev)).bridge).mst_ctx, msg);
            if ((ret) >= ((0 as i32))) {
                ret = (((*(msg)).size) as i32);
                break '__lbl_end;
            }
        }
        if (((((*(msg)).request) as i32)) == ((8 as i32))) {
            (*(sim_dev)).dpcd_write_addr = (*(msg)).address;
            (*(sim_dev)).dpcd_write_size = (((*(msg)).size) as u32);
        }
        if ((((((((*(sim_dev)).sim_mode) & ((((1 as i32)) as u32)))) != 0) || (((((*(sim_dev)).skip_edid) as i32)) != 0))) && (((((((*(msg)).request) as i32)) & ((4 as i32)))) != 0)) {
            ret = dp_sim_read_edid(sim_dev, msg);
        } else {
            if ((((((((*(sim_dev)).sim_mode) & ((((2 as i32)) as u32)))) != 0) || (((((*(sim_dev)).skip_dpcd) as i32)) != 0))) && ((((((*(msg)).request) as i32)) == ((9 as i32))))) {
                ret = dp_sim_read_dpcd_regs(sim_dev, (((*(msg)).buffer) as *mut u8), (((*(msg)).size) as u32), (*(msg)).address);
            } else {
                if ((((((((*(sim_dev)).sim_mode) & ((((4 as i32)) as u32)))) != 0) || (((((*(sim_dev)).skip_config) as i32)) != 0))) && ((((((*(msg)).request) as i32)) == ((8 as i32))))) {
                    ret = (((*(msg)).size) as i32);
                } else {
                    ret = (((((*(drm_aux)).transfer).unwrap_unchecked())(drm_aux, msg)) as i32);
                }
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return ((ret) as i64);
    0 as i64
}

// source line 318
unsafe extern "C" fn dp_sim_host_hpd_irq(mut host_dev: *mut core::ffi::c_void) {
    let mut sim_dev: *mut dp_sim_device = ((host_dev) as *mut dp_sim_device);
    if ((*(sim_dev)).hpd_cb).is_some() {
        (((*(sim_dev)).hpd_cb).unwrap_unchecked())((*(sim_dev)).host_dev, ((1 as i32)) != 0, ((1 as i32)) != 0);
    }
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_set_sim_mode(mut bridge: *mut dp_aux_bridge, mut sim_mode: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
    mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    (*(sim_dev)).sim_mode = sim_mode;
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_update_port_num(mut bridge: *mut dp_aux_bridge, mut port_num: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut ports: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut i: u32 = 0 as u32;
    let mut rc: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
            return ((22 as i32)).wrapping_neg();
        }
        sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[i][%-4d]Update port count from %d to %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).port_num, port_num);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]Update port count from %d to %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).port_num, port_num) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]Update port count from %d to %d\n\0".as_ptr()) as *const u8), ((b"dp_sim_update_port_num\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).port_num, port_num) };
                }
            }
        }
        mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
        if ((port_num) > ((*(sim_dev)).port_num)) {
            ports = ((devm_kzalloc((*(sim_dev)).dev, ((((port_num) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut dp_mst_sim_port);
            if (!(!(ports).is_null())) {
                rc = ((((12 as i32)).wrapping_neg()) as u32);
                break '__lbl_bail;
            }
            memcpy(((ports) as *mut core::ffi::c_void), (((*(sim_dev)).ports) as *const core::ffi::c_void), (((((*(sim_dev)).port_num) as u64)).wrapping_mul((48u64))));
            if !((*(sim_dev)).ports).is_null() {
                devm_kfree((*(sim_dev)).dev, (((*(sim_dev)).ports) as *const core::ffi::c_void));
            }
            (*(sim_dev)).ports = ports;
            {
                i = (*(sim_dev)).port_num;
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (port_num))) { break '__kf_loop_1; }
                    memcpy(((((((ports).wrapping_offset((i) as isize))) as *mut dp_mst_sim_port)) as *mut core::ffi::c_void), (((((&raw const (output_port))) as *const dp_mst_sim_port)) as *const core::ffi::c_void), (48u64));
                    (*((((&raw mut ((*(ports).wrapping_offset((i) as isize))).peer_guid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((i) as u8);
                }
            }
        }
        (*(sim_dev)).port_num = port_num;
        rc = ((dp_mst_sim_update(((*(sim_dev)).bridge).mst_ctx, port_num, (*(sim_dev)).ports)) as u32);
        if (rc) != 0 {
            break '__lbl_bail;
        }
        (*(sim_dev)).current_port_num = port_num;
    } // label: bail
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return ((rc) as i32);
    0 as i32
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_update_port_status(mut bridge: *mut dp_aux_bridge, mut port: i32, mut status: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut rc: i32 = 0 as i32;
    '__lbl_bail: {
        if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
            return ((22 as i32)).wrapping_neg();
        }
        sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
        mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
        if ((((port) < ((0 as i32)))) || (((((port) as u32)) >= ((*(sim_dev)).current_port_num)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ((*((*(sim_dev)).ports).wrapping_offset((port) as isize))).pdt = (((if ((status) == ((((1 as i32)) as u32))) { (3 as i32) } else { (0 as i32) })) as u8);
        rc = dp_mst_sim_update(((*(sim_dev)).bridge).mst_ctx, (*(sim_dev)).current_port_num, (*(sim_dev)).ports);
    } // label: bail
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_update_port_edid(mut bridge: *mut dp_aux_bridge, mut port: i32, mut edid: *const u8, mut size: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut sim_port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut rc: i32 = 0 as i32;
    '__lbl_bail: {
        if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
            return ((22 as i32)).wrapping_neg();
        }
        sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
        mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
        if ((((port) < ((0 as i32)))) || (((((port) as u32)) >= ((*(sim_dev)).current_port_num)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        sim_port = (((((*(sim_dev)).ports).wrapping_offset((port) as isize))) as *mut dp_mst_sim_port);
        if ((size) != ((*(sim_port)).edid_size)) {
            if !((*(sim_port)).edid).is_null() {
                devm_kfree((*(sim_dev)).dev, (((((*(sim_port)).edid) as *mut u8)) as *const core::ffi::c_void));
            }
            (*(sim_port)).edid = ((devm_kzalloc((*(sim_dev)).dev, ((size) as u64), (3264 as u32))) as *const u8);
            if (!(!((*(sim_port)).edid).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(sim_port)).edid_size = size;
        }
        memcpy((((((*(sim_port)).edid) as *mut u8)) as *mut core::ffi::c_void), ((edid) as *const core::ffi::c_void), ((size) as u64));
        rc = dp_mst_sim_update(((*(sim_dev)).bridge).mst_ctx, (*(sim_dev)).current_port_num, (*(sim_dev)).ports);
    } // label: bail
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_write_dpcd_reg(mut bridge: *mut dp_aux_bridge, mut dpcd: *const u8, mut size: u32, mut offset: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut i: i32 = 0 as i32;
    if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
    mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (size))) { break '__kf_loop_1; }
            dp_sim_write_dpcd(sim_dev, ((offset).wrapping_add(((i) as u32))), (*(dpcd).wrapping_offset((i) as isize)));
        }
    }
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_read_dpcd_reg(mut bridge: *mut dp_aux_bridge, mut dpcd: *mut u8, mut size: u32, mut offset: u32) -> i32 {
    let mut sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut rc: i32 = 0 as i32;
    if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
    mutex_lock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    rc = dp_sim_read_dpcd_regs(sim_dev, dpcd, size, offset);
    mutex_unlock((((&raw mut (*(sim_dev)).lock)) as *mut mutex));
    return rc;
}

// source line 498
unsafe extern "C" fn dp_sim_update_dtd(mut edid: *mut edid, mut mode: *mut drm_display_mode) {
    let mut dtd: *mut detailed_timing = (((((((&raw mut (*(edid)).detailed_timings)) as *mut detailed_timing)).wrapping_offset(((0 as i32)) as isize))) as *mut detailed_timing);
    let mut pd: *mut detailed_pixel_timing = (((&raw mut (*(((&raw mut (*(dtd)).data)) as *mut __anon_rec_10bb453f038e)).pixel_data)) as *mut detailed_pixel_timing);
    let mut h_blank: u32 = (((((((*(mode)).htotal) as i32)).wrapping_sub((((*(mode)).hdisplay) as i32)))) as u32);
    let mut v_blank: u32 = (((((((*(mode)).vtotal) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) as u32);
    let mut h_img: u32 = (0 as u32);
    let mut v_img: u32 = (0 as u32);
    core::ptr::write_unaligned(((&raw mut (*(dtd)).pixel_clock)) as *mut u16, (({ let __a: i32 = (*(mode)).clock; let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hactive_lo)) as *mut u8, (((((((*(mode)).hdisplay) as i32)) & ((255 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hblank_lo)) as *mut u8, ((((h_blank) & ((((255 as i32)) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hactive_hblank_hi)) as *mut u8, ((((((((h_blank) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) | ((((((((((((*(mode)).hdisplay) as i32)) >> (((8 as i32)) as u32))) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).vactive_lo)) as *mut u8, (((((((*(mode)).vdisplay) as i32)) & ((255 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).vblank_lo)) as *mut u8, ((((v_blank) & ((((255 as i32)) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).vactive_vblank_hi)) as *mut u8, ((((((((v_blank) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) | ((((((((((((*(mode)).vdisplay) as i32)) >> (((8 as i32)) as u32))) & ((15 as i32)))) << (((4 as i32)) as u32))) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_offset_lo)) as *mut u8, (((((((((*(mode)).hsync_start) as i32)).wrapping_sub((((*(mode)).hdisplay) as i32)))) & ((255 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_pulse_width_lo)) as *mut u8, (((((((((*(mode)).hsync_end) as i32)).wrapping_sub((((*(mode)).hsync_start) as i32)))) & ((255 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).vsync_offset_pulse_width_lo)) as *mut u8, (((((((((((((*(mode)).vsync_start) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) & ((15 as i32)))) << (((4 as i32)) as u32))) | ((((((((*(mode)).vsync_end) as i32)).wrapping_sub((((*(mode)).vsync_start) as i32)))) & ((15 as i32)))))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hsync_vsync_offset_pulse_width_hi)) as *mut u8, (((((((((((((((((((*(mode)).hsync_start) as i32)).wrapping_sub((((*(mode)).hdisplay) as i32)))) >> (((8 as i32)) as u32))) & ((3 as i32)))) << (((6 as i32)) as u32))) | ((((((((((((*(mode)).hsync_end) as i32)).wrapping_sub((((*(mode)).hsync_start) as i32)))) >> (((8 as i32)) as u32))) & ((3 as i32)))) << (((4 as i32)) as u32))))) | ((((((((((((*(mode)).vsync_start) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) >> (((4 as i32)) as u32))) & ((3 as i32)))) << (((2 as i32)) as u32))))) | ((((((((((*(mode)).vsync_end) as i32)).wrapping_sub((((*(mode)).vsync_start) as i32)))) >> (((4 as i32)) as u32))) & ((3 as i32)))))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).width_mm_lo)) as *mut u8, ((((h_img) & ((((255 as i32)) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).height_mm_lo)) as *mut u8, ((((v_img) & ((((255 as i32)) as u32)))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).width_height_mm_hi)) as *mut u8, ((((((((((h_img) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))) << (((4 as i32)) as u32))) | (((((v_img) >> (((8 as i32)) as u32))) & ((((15 as i32)) as u32)))))) as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).hborder)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).vborder)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(pd)).misc)) as *mut u8, (0 as u8));
}

// source line 543
unsafe extern "C" fn dp_sim_update_checksum(mut edid: *mut edid) {
    let mut data: *mut u8 = ((edid) as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut sum: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((127 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __old = sum; let __nv = __old.wrapping_add((((*(data).wrapping_offset((i) as isize))) as u32)); sum = __nv; __nv };
        }
    }
    core::ptr::write_unaligned(((&raw mut (*(edid)).checksum)) as *mut u8, (((((((256 as i32)) as u32)).wrapping_sub(((sum) & ((((255 as i32)) as u32)))))) as u8));
}

// source line 554
unsafe extern "C" fn dp_sim_parse_edid_from_node(mut sim_dev: *mut dp_sim_device, mut index: i32, mut node: *mut device_node) -> i32 {
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut mode_buf: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut h_front_porch: u16 = 0 as u16;
    let mut h_pulse_width: u16 = 0 as u16;
    let mut h_back_porch: u16 = 0 as u16;
    let mut v_front_porch: u16 = 0 as u16;
    let mut v_pulse_width: u16 = 0 as u16;
    let mut v_back_porch: u16 = 0 as u16;
    let mut h_active_high: bool = false;
    let mut v_active_high: bool = false;
    let mut flags: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut edid: *mut edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    let mut edid_buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_fail: {
        mode = (((&raw mut (mode_buf))) as *mut drm_display_mode);
        flags = (0 as u32);
        edid_buf = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init[6] = (((255 as i32)) as u8);
__init[7] = (0 as u8);
__init[8] = (((68 as i32)) as u8);
__init[9] = (((109 as i32)) as u8);
__init[10] = (((1 as i32)) as u8);
__init[11] = (0 as u8);
__init[12] = (((1 as i32)) as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init[16] = (((27 as i32)) as u8);
__init[17] = (((16 as i32)) as u8);
__init[18] = (((1 as i32)) as u8);
__init[19] = (((3 as i32)) as u8);
__init[20] = (((128 as i32)) as u8);
__init[21] = (((80 as i32)) as u8);
__init[22] = (((45 as i32)) as u8);
__init[23] = (((120 as i32)) as u8);
__init[24] = (((10 as i32)) as u8);
__init[25] = (((13 as i32)) as u8);
__init[26] = (((201 as i32)) as u8);
__init[27] = (((160 as i32)) as u8);
__init[28] = (((87 as i32)) as u8);
__init[29] = (((71 as i32)) as u8);
__init[30] = (((152 as i32)) as u8);
__init[31] = (((39 as i32)) as u8);
__init[32] = (((18 as i32)) as u8);
__init[33] = (((72 as i32)) as u8);
__init[34] = (((76 as i32)) as u8);
__init[35] = (0 as u8);
__init[36] = (0 as u8);
__init[37] = (0 as u8);
__init[38] = (((1 as i32)) as u8);
__init[39] = (((1 as i32)) as u8);
__init[40] = (((1 as i32)) as u8);
__init[41] = (((1 as i32)) as u8);
__init[42] = (((1 as i32)) as u8);
__init[43] = (((1 as i32)) as u8);
__init[44] = (((1 as i32)) as u8);
__init[45] = (((1 as i32)) as u8);
__init[46] = (((1 as i32)) as u8);
__init[47] = (((1 as i32)) as u8);
__init[48] = (((1 as i32)) as u8);
__init[49] = (((1 as i32)) as u8);
__init[50] = (((1 as i32)) as u8);
__init[51] = (((1 as i32)) as u8);
__init[52] = (((1 as i32)) as u8);
__init[53] = (((1 as i32)) as u8);
__init };
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-h-active\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).hdisplay)) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read h-active, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read h-active, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-h-front-porch\0".as_ptr()) as *const u8), (((&raw mut (h_front_porch))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to read h-front-porch, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read h-front-porch, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-h-pulse-width\0".as_ptr()) as *const u8), (((&raw mut (h_pulse_width))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]failed to read h-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read h-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-h-back-porch\0".as_ptr()) as *const u8), (((&raw mut (h_back_porch))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]failed to read h-back-porch, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read h-back-porch, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        h_active_high = of_property_read_bool(((node) as *const device_node), ((b"qcom,mode-h-active-high\0".as_ptr()) as *const u8));
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-v-active\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).vdisplay)) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]failed to read v-active, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read v-active, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-v-front-porch\0".as_ptr()) as *const u8), (((&raw mut (v_front_porch))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__5 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d]failed to read v-front-porch, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read v-front-porch, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-v-pulse-width\0".as_ptr()) as *const u8), (((&raw mut (v_pulse_width))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__6 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d]failed to read v-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read v-pulse-width, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        rc = of_property_read_u16(((node) as *const device_node), ((b"qcom,mode-v-back-porch\0".as_ptr()) as *const u8), (((&raw mut (v_back_porch))) as *mut u16));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__7 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__7, ((b"[e][%-4d]failed to read v-back-porch, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read v-back-porch, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        v_active_high = of_property_read_bool(((node) as *const device_node), ((b"qcom,mode-v-active-high\0".as_ptr()) as *const u8));
        rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,mode-clock-in-khz\0".as_ptr()) as *const u8), (((((&raw mut (*(mode)).clock)) as *mut i32)) as *mut u32));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__8 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__8, ((b"[e][%-4d]failed to read clock, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read clock, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse_edid_from_node\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_fail;
        }
        (*(mode)).hsync_start = (((((((*(mode)).hdisplay) as i32)).wrapping_add(((h_front_porch) as i32)))) as u16);
        (*(mode)).hsync_end = (((((((*(mode)).hsync_start) as i32)).wrapping_add(((h_pulse_width) as i32)))) as u16);
        (*(mode)).htotal = (((((((*(mode)).hsync_end) as i32)).wrapping_add(((h_back_porch) as i32)))) as u16);
        (*(mode)).vsync_start = (((((((*(mode)).vdisplay) as i32)).wrapping_add(((v_front_porch) as i32)))) as u16);
        (*(mode)).vsync_end = (((((((*(mode)).vsync_start) as i32)).wrapping_add(((v_pulse_width) as i32)))) as u16);
        (*(mode)).vtotal = (((((((*(mode)).vsync_end) as i32)).wrapping_add(((v_back_porch) as i32)))) as u16);
        if h_active_high {
            { let __old = flags; let __nv = (__old | ((((1 as i32)) as u32))); flags = __nv; __nv };
        } else {
            { let __old = flags; let __nv = (__old | ((((2 as i32)) as u32))); flags = __nv; __nv };
        }
        if v_active_high {
            { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
        } else {
            { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
        }
        (*(mode)).flags = flags;
        edid = ((devm_kzalloc((*(sim_dev)).dev, (128u64), (3264 as u32))) as *mut edid);
        if (!(!(edid).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        memcpy(((edid) as *mut core::ffi::c_void), (((((&raw mut (edid_buf))) as *const u8)) as *const core::ffi::c_void), (128u64));
        dp_sim_update_dtd(edid, mode);
        dp_sim_update_checksum(edid);
        port = (((((*(sim_dev)).ports).wrapping_offset((index) as isize))) as *mut dp_mst_sim_port);
        memcpy(((port) as *mut core::ffi::c_void), (((((&raw const (output_port))) as *const dp_mst_sim_port)) as *const core::ffi::c_void), (48u64));
        (*((((&raw mut (*(port)).peer_guid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((index) as u8);
        if !((*(port)).edid).is_null() {
            devm_kfree((*(sim_dev)).dev, (((((*(port)).edid) as *mut u8)) as *const core::ffi::c_void));
        }
        (*(port)).edid = ((((edid) as *mut u8)) as *const u8);
        (*(port)).edid_size = (((128u64)) as u32);
    } // label: fail
    return rc;
    0 as i32
}

// source line 684
unsafe extern "C" fn dp_sim_parse_edid_from_data(mut sim_dev: *mut dp_sim_device, mut index: i32, mut data: *const u8, mut len: i32) -> i32 {
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut edid_data: *mut u8 = ((devm_kzalloc((*(sim_dev)).dev, ((len) as u64), (3264 as u32))) as *mut u8);
    if (!(!(edid_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((edid_data) as *mut core::ffi::c_void), ((data) as *const core::ffi::c_void), ((len) as u64));
    port = (((((*(sim_dev)).ports).wrapping_offset((index) as isize))) as *mut dp_mst_sim_port);
    memcpy(((port) as *mut core::ffi::c_void), (((((&raw const (output_port))) as *const dp_mst_sim_port)) as *const core::ffi::c_void), (48u64));
    (*((((&raw mut (*(port)).peer_guid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((index) as u8);
    if !((*(port)).edid).is_null() {
        devm_kfree((*(sim_dev)).dev, (((((*(port)).edid) as *mut u8)) as *const core::ffi::c_void));
    }
    (*(port)).edid = ((edid_data) as *const u8);
    (*(port)).edid_size = ((len) as u32);
    return (0 as i32);
}

// source line 709
unsafe extern "C" fn dp_sim_parse_edid(mut sim_dev: *mut dp_sim_device) -> i32 {
    let mut ports: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut of_node: *mut device_node = ((*(sim_dev)).bridge).of_node;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = 0 as i32;
    let mut port_num: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    port_num = of_get_child_count(((of_node) as *const device_node));
    if (!((port_num) != 0)) {
        port_num = (1 as i32);
    }
    if ((port_num) >= ((15 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ports = ((devm_kzalloc((*(sim_dev)).dev, ((((port_num) as u64)).wrapping_mul((48u64))), (3264 as u32))) as *mut dp_mst_sim_port);
    if (!(!(ports).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(sim_dev)).ports = ports;
    (*(sim_dev)).port_num = ((port_num) as u32);
    (*(sim_dev)).current_port_num = ((port_num) as u32);
    i = (0 as i32);
    {
        node = of_get_next_child(((of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((of_node) as *const device_node), node); node = __v; __v }; }
            if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            data = ((of_get_property(((node) as *const device_node), ((b"qcom,edid\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u8);
            if !(data).is_null() {
                rc = dp_sim_parse_edid_from_data(sim_dev, i, data, len);
            } else {
                rc = dp_sim_parse_edid_from_node(sim_dev, i, node);
            }
            if (rc) != 0 {
                return rc;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    if ((i) == ((0 as i32))) {
        memcpy(((ports) as *mut core::ffi::c_void), (((((&raw const (output_port))) as *const dp_mst_sim_port)) as *const core::ffi::c_void), (48u64));
    }
    return (0 as i32);
}

// source line 757
unsafe extern "C" fn dp_sim_parse_dpcd(mut sim_dev: *mut dp_sim_device) -> i32 {
    let mut node: *mut device_node = ((*(sim_dev)).bridge).of_node;
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut arr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut rc: i32 = of_property_read_u32(((node) as *const device_node), ((b"qcom,dpcd-max-rate\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = ((val) as u8);
    }
    rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,dpcd-max-lane\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = ((val) as u8);
    }
    rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,dpcd-mst\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((33 as i32)) as isize)) = ((val) as u8);
    }
    arr = ((of_get_property(((node) as *const device_node), ((b"qcom,dpcd-regs\0".as_ptr()) as *const u8), (((((&raw mut (val))) as *mut u32)) as *mut i32))) as *const u32);
    if !(arr).is_null() {
        { let __old = val; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; val = __nv; __nv };
        { let __old = val; let __nv = (__old & ((((!((1 as i32)))) as u32))); val = __nv; __nv };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u32)); i = __nv; __nv }; }
                if !(((i) < (val))) { break '__kf_loop_1; }
                dp_sim_write_dpcd(sim_dev, __fswab32((*(arr).wrapping_offset((i) as isize))), ((__fswab32((*(arr).wrapping_offset((((i).wrapping_add((((1 as i32)) as u32)))) as isize)))) as u8));
            }
        }
    }
    rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,voltage-swing\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_2; }
                { let __lp = ((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((((((259 as i32)) as u32)).wrapping_add(i))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((val) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((((((518 as i32)) as u32)).wrapping_add({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((((((i) & ((((1 as i32)) as u32)))) << (((2 as i32)) as u32))) as u32))) as u8))); *__lp = __nv; __nv };
            }
        }
    }
    rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,pre-emphasis\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_3; }
                { let __lp = ((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((((((259 as i32)) as u32)).wrapping_add(i))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((val) << (((3 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((((((518 as i32)) as u32)).wrapping_add({ let __a: u32 = i; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((val) & ((((3 as i32)) as u32)))) << ((((((((i) & ((((1 as i32)) as u32)))) << (((2 as i32)) as u32))).wrapping_add((((2 as i32)) as u32)))) as u32))) as u8))); *__lp = __nv; __nv };
            }
        }
    }
    rc = of_property_read_u32(((node) as *const device_node), ((b"qcom,link-training-cnt\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (!((rc) != 0)) {
        (*(sim_dev)).link_training_cnt = val;
    } else {
        (*(sim_dev)).link_training_cnt = (0 as u32);
    }
    return (0 as i32);
}

// source line 813
unsafe extern "C" fn dp_sim_parse_misc(mut sim_dev: *mut dp_sim_device) -> i32 {
    let mut node: *mut device_node = ((*(sim_dev)).bridge).of_node;
    (*(sim_dev)).skip_edid = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-edid\0".as_ptr()) as *const u8));
    (*(sim_dev)).skip_dpcd = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-dpcd-read\0".as_ptr()) as *const u8));
    (*(sim_dev)).skip_link_training = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-link-training\0".as_ptr()) as *const u8));
    (*(sim_dev)).skip_config = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-dpcd-write\0".as_ptr()) as *const u8));
    (*(sim_dev)).skip_hpd = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-hpd\0".as_ptr()) as *const u8));
    (*(sim_dev)).skip_mst = of_property_read_bool(((node) as *const device_node), ((b"qcom,skip-mst\0".as_ptr()) as *const u8));
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]skip: edid=%d dpcd=%d LT=%d config=%d hpd=%d mst=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(sim_dev)).skip_edid) as i32), (((*(sim_dev)).skip_dpcd) as i32), (((*(sim_dev)).skip_link_training) as i32), (((*(sim_dev)).skip_config) as i32), (((*(sim_dev)).skip_hpd) as i32), (((*(sim_dev)).skip_mst) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]skip: edid=%d dpcd=%d LT=%d config=%d hpd=%d mst=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(sim_dev)).skip_edid) as i32), (((*(sim_dev)).skip_dpcd) as i32), (((*(sim_dev)).skip_link_training) as i32), (((*(sim_dev)).skip_config) as i32), (((*(sim_dev)).skip_hpd) as i32), (((*(sim_dev)).skip_mst) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 846
unsafe extern "C" fn dp_sim_debug_write_edid(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut entry: *mut dp_sim_debug_edid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_debug_edid_entry);
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut port: *mut dp_mst_sim_port = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_mst_sim_port);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut char_to_nib: i32 = 0 as i32;
    let mut edid_size: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut edid_buf_index: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut __UNIQUE_ID_x__719: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__720: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut t: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut d: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        entry = (((*(file)).private_data) as *mut dp_sim_debug_edid_entry);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        char_to_nib = (2 as i32);
        edid_size = (0 as u64);
        size = (0 as u64);
        edid_buf_index = (0 as u64);
        rc = ((count) as i64);
        if (!(!(entry).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        debug = (*(entry)).sim_dev;
        if (((!(!(debug).is_null()))) || ((((*(entry)).index) >= ((*(debug)).port_num)))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        port = (((((*(debug)).ports).wrapping_offset(((*(entry)).index) as isize))) as *mut dp_mst_sim_port);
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
        if ((edid_size) != ((((*(port)).edid_size) as u64))) {
            if !((*(port)).edid).is_null() {
                devm_kfree((*(debug)).dev, (((((*(port)).edid) as *mut u8)) as *const core::ffi::c_void));
            }
            (*(port)).edid = ((devm_kzalloc((*(debug)).dev, edid_size, (3264 as u32))) as *const u8);
            if (!(!((*(port)).edid).is_null())) {
                rc = ((((12 as i32)).wrapping_neg()) as i64);
                break '__lbl_bail;
            }
            (*(port)).edid_size = ((edid_size) as u32);
        }
        '__kf_loop_1: while ({ let __old = edid_size; let __nv = (__old).wrapping_sub(1); edid_size = __nv; __old }) != 0 {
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_bail;
            }
            if ((!((*(port)).edid).is_null()) && (((edid_buf_index) < ((((*(port)).edid_size) as u64))))) {
                (*((((*(port)).edid) as *mut u8)).wrapping_offset(({ let __old = edid_buf_index; let __nv = (__old).wrapping_add(1); edid_buf_index = __nv; __old }) as isize)) = ((d) as u8);
            }
            { let __old = buf_t; let __nv = __old.wrapping_offset((char_to_nib) as isize); buf_t = __nv; __nv };
        }
        if (*(debug)).skip_mst {
            dp_mst_sim_update(((*(debug)).bridge).mst_ctx, (*(debug)).port_num, (*(debug)).ports);
        }
        (*(debug)).skip_edid = ((1 as i32)) != 0;
    } // label: bail
    kfree(((buf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return rc;
    0 as i64
}

// source line 930
unsafe extern "C" fn dp_sim_debug_write_dpcd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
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
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut t: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut d: i32 = 0 as i32;
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]offset kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_bail;
        }
        if ((offset) == ((((65535 as i32)) as u32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]clearing dpcd\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]clearing dpcd\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            memset((((((&raw mut (*(debug)).dpcd_reg)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (2048u64));
            break '__lbl_bail;
        }
        { let __old = size; let __nv = __old.wrapping_sub((((4 as i32)) as u64)); size = __nv; __nv };
        if ((size) == ((0 as u64))) {
            break '__lbl_bail;
        }
        dpcd_size = { let __a: u64 = size; let __b: u64 = ((char_to_nib) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        data_len = ((dpcd_size) as u32);
        buf_t = (buf).wrapping_offset(((4 as i32)) as isize);
        dpcd_buf_index = ((offset) as u64);
        '__kf_loop_1: while ({ let __old = dpcd_size; let __nv = (__old).wrapping_sub(1); dpcd_size = __nv; __old }) != 0 {
            memcpy((((((&raw mut (t))) as *mut u8)) as *mut core::ffi::c_void), ((buf_t) as *const core::ffi::c_void), (((1u64)).wrapping_mul(((char_to_nib) as u64))));
            (*((((&raw mut (t))) as *mut u8)).wrapping_offset((char_to_nib) as isize)) = (0 as u8);
            if (kstrtoint((((((&raw mut (t))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (d))) as *mut i32))) != 0 {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                break '__lbl_bail;
            }
            dp_sim_write_dpcd(debug, ((dpcd_buf_index) as u32), ((d) as u8));
            { let __old = dpcd_buf_index; let __nv = (__old).wrapping_add(1); dpcd_buf_index = __nv; __old };
            { let __old = buf_t; let __nv = __old.wrapping_offset((char_to_nib) as isize); buf_t = __nv; __nv };
        }
        (*(debug)).skip_dpcd = ((1 as i32)) != 0;
        (*(debug)).skip_config = ((1 as i32)) != 0;
    } // label: bail
    kfree(((buf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return rc;
    0 as i64
}

// source line 1015
unsafe extern "C" fn dp_sim_debug_read_dpcd(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (((*(file)).private_data) as *mut dp_sim_device);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: i32 = (4096 as i32);
    let mut offset: u32 = (0 as u32);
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
    { let __old = len; let __nv = __old.wrapping_add(((snprintf(buf, ((buf_size) as u64), ((b"0x%x\0".as_ptr()) as *const u8), (*(debug)).dpcd_write_addr)) as u32)); len = __nv; __nv };
    '__kf_loop_1: while ((1 as i32)) != 0 {
        if (((((((*(debug)).dpcd_write_addr).wrapping_add(offset))) >= (((buf_size) as u32)))) || (((offset) >= ((*(debug)).dpcd_write_size)))) {
            break '__kf_loop_1;
        }
        { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), ((((((buf_size) as u32)).wrapping_sub(len))) as u64), ((b"0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(debug)).dpcd_reg)) as *mut u8)).wrapping_offset(((((*(debug)).dpcd_write_addr).wrapping_add({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }))) as isize))) as i32))) as u32)); len = __nv; __nv };
    }
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    len = (({ let mut __UNIQUE_ID_x__723: u64 = count;
let mut __UNIQUE_ID_y__724: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__723) < (__UNIQUE_ID_y__724)) { __UNIQUE_ID_x__723 } else { __UNIQUE_ID_y__724 }) }) as u32);
    if (!((copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 1055
unsafe extern "C" fn dp_sim_debug_write_hpd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut hpd: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__725: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__726: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
        hpd = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__725: u64 = count;
let mut __UNIQUE_ID_y__726: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__725) < (__UNIQUE_ID_y__726)) { __UNIQUE_ID_x__725 } else { __UNIQUE_ID_y__726 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (hpd))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if ((*(debug)).hpd_cb).is_some() {
            (((*(debug)).hpd_cb).unwrap_unchecked())((*(debug)).host_dev, (!((!((hpd) != 0)))), ((0 as i32)) != 0);
        }
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1087
unsafe extern "C" fn dp_sim_debug_write_skip_link_training(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut skip_lk: i32 = 0 as i32;
    let mut lk_cnt: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__727: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__728: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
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
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d %u\0".as_ptr()) as *const u8), (((&raw mut (skip_lk))) as *mut i32), (((&raw mut (lk_cnt))) as *mut i32))) != ((2 as i32))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_skip_link_training\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        (*(debug)).skip_link_training = (!((!((skip_lk) != 0))));
        (*(debug)).link_training_cnt = ((lk_cnt) as u32);
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1120
unsafe extern "C" fn dp_sim_debug_write_skip_edid(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut val: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__729: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__730: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
        val = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__729: u64 = count;
let mut __UNIQUE_ID_y__730: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__729) < (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        (*(debug)).skip_edid = (!((!((val) != 0))));
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1150
unsafe extern "C" fn dp_sim_debug_write_skip_dpcd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut val: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__731: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__732: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
        val = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__731: u64 = count;
let mut __UNIQUE_ID_y__732: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__731) < (__UNIQUE_ID_y__732)) { __UNIQUE_ID_x__731 } else { __UNIQUE_ID_y__732 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        (*(debug)).skip_dpcd = (!((!((val) != 0))));
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1180
unsafe extern "C" fn dp_sim_debug_write_skip_config(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut val: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__733: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__734: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
        val = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__733: u64 = count;
let mut __UNIQUE_ID_y__734: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__733) < (__UNIQUE_ID_y__734)) { __UNIQUE_ID_x__733 } else { __UNIQUE_ID_y__734 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        (*(debug)).skip_config = (!((!((val) != 0))));
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1210
unsafe extern "C" fn dp_sim_debug_write_mst_hpd(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut entry: *mut dp_sim_debug_edid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_debug_edid_entry);
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut hpd: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__735: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__736: u64 = 0 as u64;
    '__lbl_end: {
        entry = (((*(file)).private_data) as *mut dp_sim_debug_edid_entry);
        len = (0 as u64);
        hpd = (0 as i32);
        if (!(!(entry).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        debug = (*(entry)).sim_dev;
        if (((!(!(debug).is_null()))) || ((((*(entry)).index) >= ((*(debug)).port_num)))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__735: u64 = count;
let mut __UNIQUE_ID_y__736: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__735) < (__UNIQUE_ID_y__736)) { __UNIQUE_ID_x__735 } else { __UNIQUE_ID_y__736 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (hpd))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        dp_sim_update_port_status((((&raw mut (*(debug)).bridge)) as *mut dp_aux_bridge), (((*(entry)).index) as i32), (((if (hpd) != 0 { (1 as i32) } else { (2 as i32) })) as u32));
        mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 1259
unsafe extern "C" fn dp_sim_debug_write_mst_mode(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut buf: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut len: u64 = 0 as u64;
    let mut mst_sideband_mode: i32 = 0 as i32;
    let mut mst_port_cnt: u32 = 0 as u32;
    let mut mst_old_port_cnt: u32 = 0 as u32;
    let mut edid_entry: *mut dp_sim_debug_edid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_debug_edid_entry);
    let mut edid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut rc: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__737: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__738: u64 = 0 as u64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut dp_sim_device);
        len = (0 as u64);
        mst_sideband_mode = (0 as i32);
        mst_port_cnt = (0 as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        len = { let mut __UNIQUE_ID_x__737: u64 = count;
let mut __UNIQUE_ID_y__738: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__737) < (__UNIQUE_ID_y__738)) { __UNIQUE_ID_x__737 } else { __UNIQUE_ID_y__738 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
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
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_mst_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((mst_port_cnt) >= ((((8 as i32)) as u32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]port cnt:%d exceeding max:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_port_cnt, (8 as i32));
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]port cnt:%d exceeding max:%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_write_mst_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_port_cnt, (8 as i32)) };
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if (!((mst_port_cnt) != 0)) {
            mst_port_cnt = (((1 as i32)) as u32);
        }
        (*(debug)).skip_mst = (!((mst_sideband_mode) != 0));
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]mst_sideband_mode: %d port_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_sideband_mode, mst_port_cnt);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]mst_sideband_mode: %d port_cnt:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, mst_sideband_mode, mst_port_cnt);
                } else {
                    (0 as i32);
                }
            }
        }
        mst_old_port_cnt = (*(debug)).port_num;
        rc = ((dp_sim_update_port_num((((&raw mut (*(debug)).bridge)) as *mut dp_aux_bridge), mst_port_cnt)) as u32);
        if (rc) != 0 {
            break '__lbl_bail;
        }
        dp_sim_write_dpcd(debug, (((33 as i32)) as u32), (((*(debug)).skip_mst) as u8));
        {
            i = mst_old_port_cnt;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (mst_port_cnt))) { break '__kf_loop_1; }
                edid_entry = ((devm_kzalloc((*(debug)).dev, (16u64), (3264 as u32))) as *mut dp_sim_debug_edid_entry);
                if (!(!(edid_entry).is_null())) {
                    continue '__kf_loop_1;
                }
                (*(edid_entry)).index = i;
                (*(edid_entry)).sim_dev = debug;
                scnprintf((((&raw mut (buf))) as *mut u8), (16u64), ((b"edid-%d\0".as_ptr()) as *const u8), i);
                debugfs_create_file_full((((((&raw mut (buf))) as *mut u8)) as *const u8), (((292 as i32)) as u16), (*(debug)).debugfs_edid_dir, ((edid_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_edid_fops))) as *const file_operations));
                scnprintf((((&raw mut (buf))) as *mut u8), (16u64), ((b"hpd-%d\0".as_ptr()) as *const u8), i);
                debugfs_create_file_full((((((&raw mut (buf))) as *mut u8)) as *const u8), (((292 as i32)) as u16), (*(debug)).debugfs_edid_dir, ((edid_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_mst_hpd_fops))) as *const file_operations));
                if (!((((*((*(debug)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size) != 0)) {
                    continue '__kf_loop_1;
                }
                edid = ((devm_kzalloc((*(debug)).dev, ((((*((*(debug)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size) as u64), (3264 as u32))) as *mut u8);
                if (!(!(edid).is_null())) {
                    rc = ((((12 as i32)).wrapping_neg()) as u32);
                    break '__lbl_bail;
                }
                memcpy(((edid) as *mut core::ffi::c_void), ((((*((*(debug)).ports).wrapping_offset(((0 as i32)) as isize))).edid) as *const core::ffi::c_void), ((((*((*(debug)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size) as u64));
                ((*((*(debug)).ports).wrapping_offset((i) as isize))).edid = ((edid) as *const u8);
                ((*((*(debug)).ports).wrapping_offset((i) as isize))).edid_size = ((*((*(debug)).ports).wrapping_offset(((0 as i32)) as isize))).edid_size;
            }
        }
        rc = ((count) as u32);
    } // label: bail
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return ((rc) as i64);
    0 as i64
}

// source line 1390
unsafe extern "C" fn dp_sim_debug_init(mut sim_dev: *mut dp_sim_device) -> i32 {
    let mut edid_entry: *mut dp_sim_debug_edid_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_debug_edid_entry);
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut edid_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__10: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        '__lbl_error_remove_dir: {
            rc = (0 as i32);
            if (!(!((*(sim_dev)).label).is_null())) {
                return (0 as i32);
            }
            dir = debugfs_create_dir((*(sim_dev)).label, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error;
            }
            edid_dir = debugfs_create_dir(((b"mst_edid\0".as_ptr()) as *const u8), dir);
            if IS_ERR_OR_NULL(((edid_dir) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((edid_dir) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__1 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sim_dev)).port_num))) { break '__kf_loop_1; }
                    edid_entry = ((devm_kzalloc((*(sim_dev)).dev, (16u64), (3264 as u32))) as *mut dp_sim_debug_edid_entry);
                    (*(edid_entry)).index = ((i) as u32);
                    (*(edid_entry)).sim_dev = sim_dev;
                    scnprintf((((&raw mut (name))) as *mut u8), (16u64), ((b"edid-%d\0".as_ptr()) as *const u8), i);
                    file = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((292 as i32)) as u16), edid_dir, ((edid_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_edid_fops))) as *const file_operations));
                    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                        {
                            {
                                ipc_logging_context__2 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d][%s] debugfs create edid failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create edid failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                        }
                        break '__lbl_error_remove_dir;
                    }
                    scnprintf((((&raw mut (name))) as *mut u8), (16u64), ((b"hpd-%d\0".as_ptr()) as *const u8), i);
                    file = debugfs_create_file_full((((((&raw mut (name))) as *mut u8)) as *const u8), (((292 as i32)) as u16), edid_dir, ((edid_entry) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_mst_hpd_fops))) as *const file_operations));
                    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d][%s] debugfs create hpd failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create hpd failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                        }
                        break '__lbl_error_remove_dir;
                    }
                }
            }
            file = debugfs_create_symlink(((b"edid\0".as_ptr()) as *const u8), dir, ((b"./mst_edid/edid-0\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d][%s] debugfs create edid link failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create edid link failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"dpcd\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_dpcd_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__5 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__5, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"hpd\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_hpd_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__6 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__6, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"skip_link_training\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_skip_link_training_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__7 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__7, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"skip_edid\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_skip_edid_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__8 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__8, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"skip_dpcd_read\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_skip_dpcd_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__9 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__9, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"skip_dpcd_write\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_skip_config_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__10 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__10, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            file = debugfs_create_file_full(((b"mst_sideband_mode\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((sim_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sim_mst_mode_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
                {
                    {
                        ipc_logging_context__11 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__11, ((b"[e][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d][%s] debugfs create failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"dp_sim_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(sim_dev)).label, rc) };
                }
                break '__lbl_error_remove_dir;
            }
            (*(sim_dev)).debugfs_dir = dir;
            (*(sim_dev)).debugfs_edid_dir = edid_dir;
            return (0 as i32);
        } // label: error_remove_dir
        debugfs_remove(dir);
    } // label: error
    return rc;
    0 as i32
}

// source line 1550
unsafe extern "C" fn dp_sim_parse(mut sim_dev: *mut dp_sim_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    (*(sim_dev)).label = ((of_get_property(((((*(sim_dev)).bridge).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    rc = dp_sim_parse_dpcd(sim_dev);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to parse DPCD nodes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse DPCD nodes\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    rc = dp_sim_parse_edid(sim_dev);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to parse EDID nodes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse EDID nodes\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    rc = dp_sim_parse_misc(sim_dev);
    if (rc) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to parse misc nodes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to parse misc nodes\n\0".as_ptr()) as *const u8), ((b"dp_sim_parse\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return rc;
    }
    return (0 as i32);
}

// source line 1578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_create_bridge(mut dev: *mut device, mut bridge: *mut *mut dp_aux_bridge) -> i32 {
    let mut dp_sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut cfg: dp_mst_sim_cfg = core::mem::zeroed::<dp_mst_sim_cfg>();
    let mut ret: i32 = 0 as i32;
    dp_sim_dev = ((devm_kzalloc(dev, (2264u64), (3264 as u32))) as *mut dp_sim_device);
    if (!(!(dp_sim_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(dp_sim_dev)).dev = dev;
    ((*(dp_sim_dev)).bridge).of_node = (*(dev)).of_node;
    ((*(dp_sim_dev)).bridge).register_hpd = Some(dp_sim_register_hpd);
    ((*(dp_sim_dev)).bridge).transfer = Some(dp_sim_transfer);
    ((*(dp_sim_dev)).bridge).dev_priv = ((dp_sim_dev) as *mut core::ffi::c_void);
    ((*(dp_sim_dev)).bridge).flag = ((((-2147483646i128) as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(dp_sim_dev)).dpcd_reg_list)) as *mut list_head));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(dp_sim_dev)).lock)) as *mut mutex), ((b"&dp_sim_dev->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    memset((((((&raw mut (cfg))) as *mut dp_mst_sim_cfg)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (cfg).host_dev = ((dp_sim_dev) as *mut core::ffi::c_void);
    (cfg).host_hpd_irq = Some(dp_sim_host_hpd_irq);
    ret = dp_mst_sim_create((((((&raw mut (cfg))) as *mut dp_mst_sim_cfg)) as *const dp_mst_sim_cfg), (((&raw mut ((*(dp_sim_dev)).bridge).mst_ctx)) as *mut *mut core::ffi::c_void));
    if (ret) != 0 {
        devm_kfree(dev, ((dp_sim_dev) as *const core::ffi::c_void));
        return ret;
    }
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((18 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((20 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((196 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((512 as i32)) as isize)) = (((1 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((514 as i32)) as isize)) = (((119 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((515 as i32)) as isize)) = (((119 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((516 as i32)) as isize)) = (((1 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((517 as i32)) as isize)) = (((3 as i32)) as u8);
    (*((((&raw mut (*(dp_sim_dev)).dpcd_reg)) as *mut u8)).wrapping_offset(((704 as i32)) as isize)) = (((3 as i32)) as u8);
    (*(dp_sim_dev)).skip_link_training = ((1 as i32)) != 0;
    (*(dp_sim_dev)).link_training_cnt = ((((1 as i32)).wrapping_neg()) as u32);
    (*(bridge)) = (((&raw mut (*(dp_sim_dev)).bridge)) as *mut dp_aux_bridge);
    return (0 as i32);
}

// source line 1626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_destroy_bridge(mut bridge: *mut dp_aux_bridge) -> i32 {
    let mut dp_sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut reg: *mut dp_sim_dpcd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_dpcd_reg);
    let mut p: *mut dp_sim_dpcd_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_dpcd_reg);
    if (((!(!(bridge).is_null()))) || ((!(((((*(bridge)).flag) & (((((-2147483648i128) as i32)) as u32)))) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    dp_sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
    dp_mst_sim_destroy(((*(dp_sim_dev)).bridge).mst_ctx);
    {
        { { let __v: *mut dp_sim_dpcd_reg = { {
}
((((((((*((((&raw mut (*(dp_sim_dev)).dpcd_reg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) }; reg = __v; __v }; { let __v: *mut dp_sim_dpcd_reg = { {
}
(((((((((*(reg)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) }; p = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut dp_sim_dpcd_reg = p; reg = __v; __v }; { let __v: *mut dp_sim_dpcd_reg = { {
}
(((((((((*(p)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_dpcd_reg) }; p = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(reg)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(dp_sim_dev)).dpcd_reg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(reg)).head)) as *mut list_head));
            devm_kfree((*(dp_sim_dev)).dev, ((reg) as *const core::ffi::c_void));
        }
    }
    if !((*(dp_sim_dev)).ports).is_null() {
        devm_kfree((*(dp_sim_dev)).dev, (((*(dp_sim_dev)).ports) as *const core::ffi::c_void));
    }
    devm_kfree((*(dp_sim_dev)).dev, ((dp_sim_dev) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 1651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_probe(mut pdev: *mut platform_device) -> i32 {
    let mut dp_sim_dev: *mut dp_sim_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sim_device);
    let mut bridge: *mut dp_aux_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_aux_bridge);
    let mut ret: i32 = 0 as i32;
    '__lbl_fail: {
        ret = dp_sim_create_bridge((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (bridge))) as *mut *mut dp_aux_bridge));
        if (ret) != 0 {
            return ret;
        }
        dp_sim_dev = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_sim_device) };
        ret = dp_sim_parse(dp_sim_dev);
        if (ret) != 0 {
            break '__lbl_fail;
        }
        if (*(dp_sim_dev)).skip_hpd {
            { let __lp = ((&raw mut ((*(dp_sim_dev)).bridge).flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        }
        ret = dp_mst_sim_update(((*(dp_sim_dev)).bridge).mst_ctx, (*(dp_sim_dev)).port_num, (*(dp_sim_dev)).ports);
        if (ret) != 0 {
            break '__lbl_fail;
        }
        ret = dp_sim_debug_init(dp_sim_dev);
        if (ret) != 0 {
            break '__lbl_fail;
        }
        ret = dp_aux_add_bridge((((&raw mut (*(dp_sim_dev)).bridge)) as *mut dp_aux_bridge));
        if (ret) != 0 {
            break '__lbl_fail;
        }
        platform_set_drvdata(pdev, ((dp_sim_dev) as *mut core::ffi::c_void));
        return (0 as i32);
    } // label: fail
    dp_sim_destroy_bridge(bridge);
    return ret;
    0 as i32
}

// source line 1692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_sim_remove(mut pdev: *mut platform_device) -> i32 {
    let mut dp_sim_dev: *mut dp_sim_device = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dp_sim_device);
    if (!(!(dp_sim_dev).is_null())) {
        return (0 as i32);
    }
    debugfs_remove((*(dp_sim_dev)).debugfs_dir);
    dp_sim_destroy_bridge((((&raw mut (*(dp_sim_dev)).bridge)) as *mut dp_aux_bridge));
    return (0 as i32);
}

