// ===========================================================================
// LAYER 1: Module Core Logic — sde_cesta
// Source: qcom/opensource/display-drivers/msm/sde_cesta.c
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
    pub static mut cesta_list: [*mut sde_cesta; 1] = unsafe { { let mut __init: [*mut sde_cesta; 1] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
__init } };
    pub static debugfs_status_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_status_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static sde_cesta_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(sde_cesta_bind);
__init.unbind = Some(sde_cesta_unbind);
__init } };
    pub static dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 101u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 101u8;
__init[0].compatible[11] = 115u8;
__init[0].compatible[12] = 116u8;
__init[0].compatible[13] = 97u8;
__init } };
    pub static mut sde_cesta_platform_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(sde_cesta_probe);
__init.remove = Some(sde_cesta_remove);
__init.driver.name = ((b"sde_cesta\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cesta_list;
use __globals::debugfs_status_fops;
use __globals::sde_cesta_comp_ops;
use __globals::dt_match;
use __globals::sde_cesta_platform_driver;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_is_enabled(mut cesta_index: u32) -> bool {
    if ((cesta_index) >= ((((1 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    return ((if !((*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize))).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_get_phandle(mut cesta_index: u32) -> *mut sde_power_handle {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if ((((cesta_index) >= ((((1 as i32)) as u32)))) || ((!(sde_cesta_is_enabled(cesta_index))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    return (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_update_perf_config(mut cesta_index: u32, mut cfg: *mut sde_cesta_perf_cfg) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return;
    }
    if (!(!(cfg).is_null())) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid config\n\0".as_ptr()) as *const u8), ((b"sde_cesta_update_perf_config\0".as_ptr()) as *const u8), (56 as i32)) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    memcpy((((((&raw mut (*(cesta)).perf_cfg)) as *mut sde_cesta_perf_cfg)) as *mut core::ffi::c_void), ((cfg) as *const core::ffi::c_void), (32u64));
}

// source line 64
unsafe extern "C" fn _sde_cesta_get_core_clk(mut cesta: *mut sde_cesta) -> *mut clk {
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut core_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut i: i32 = 0 as i32;
    phandle = (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle);
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((b"core_clk\0".as_ptr()) as *const u8))) != 0)) {
                core_clk = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk;
                break '__kf_loop_1;
            }
        }
    }
    return core_clk;
}

// source line 84
unsafe extern "C" fn _sde_cesta_log_status(mut cesta: *mut sde_cesta) {
    let mut client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut status: sde_cesta_scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
    let mut pwr_event: u32 = 0 as u32;
    let mut pwr_ctrl_status: u32 = 0 as u32;
    if (((((!((((*(cesta)).hw_ops).get_status).is_some()))) || ((!((((*(cesta)).hw_ops).get_pwr_event).is_some()))))) || ((!((((*(cesta)).hw_ops).get_rscc_pwr_ctrl_status).is_some())))) {
        return;
    }
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    {
        client = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; client = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ((((*(cesta)).hw_ops).get_status).unwrap_unchecked())(cesta, (*(client)).client_index, (((&raw mut (status))) as *mut sde_cesta_scc_status));
            (0 as i32);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cesta_log_status\0".as_ptr()) as *const u8), (102 as i32), ((-1i128) as i32), (*(client)).client_index, (status).frame_region, (status).sch_handshake, (status).fsm_state, (status).flush_missed_counter, (3235823343 as u32));
        }
    }
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    pwr_event = ((((*(cesta)).hw_ops).get_pwr_event).unwrap_unchecked())(cesta);
    pwr_ctrl_status = ((((*(cesta)).hw_ops).get_rscc_pwr_ctrl_status).unwrap_unchecked())(cesta);
    (0 as i32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cesta_log_status\0".as_ptr()) as *const u8), (110 as i32), ((-1i128) as i32), pwr_event, pwr_ctrl_status, (3235823343 as u32));
}

// source line 113
unsafe extern "C" fn _sde_cesta_check_mode2_entry_status(mut cesta_index: u32) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut pwr_ctrl_status: i32 = 0 as i32;
    let mut trial: i32 = (0 as i32);
    let mut max_trials: i32 = (10 as i32);
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    if (!((((*(cesta)).hw_ops).get_rscc_pwr_ctrl_status).is_some())) {
        return (0 as i32);
    }
    '__kf_loop_1: while ((trial) < (max_trials)) {
        pwr_ctrl_status = ((((((*(cesta)).hw_ops).get_rscc_pwr_ctrl_status).unwrap_unchecked())(cesta)) as i32);
        if (((((pwr_ctrl_status) as u64)) & ((4096 as u64)))) != 0 {
            break '__kf_loop_1;
        }
        udelay((((50 as i32)) as u64));
        { let __old = trial; let __nv = (__old).wrapping_add(1); trial = __nv; __old };
    }
    if ((trial) == (max_trials)) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]cesata:%d mode2 entry failed, trial:%d, status:0x%x\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_check_mode2_entry_status\0".as_ptr()) as *const u8), (140 as i32), cesta_index, trial, pwr_ctrl_status) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cesta_check_mode2_entry_status\0".as_ptr()) as *const u8), (141 as i32), ((-1i128) as i32), cesta_index, trial, pwr_ctrl_status, (60333 as i32), (3235823343 as u32));
        _sde_cesta_log_status(cesta);
        return ((16 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cesta_check_mode2_entry_status\0".as_ptr()) as *const u8), (146 as i32), ((-1i128) as i32), cesta_index, trial, pwr_ctrl_status, (3235823343 as u32));
    _sde_cesta_log_status(cesta);
    return (0 as i32);
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_force_db_update(mut client: *mut sde_cesta_client, mut en_auto_active: bool, mut req_mode: u32, mut en_hw_sleep: bool, mut en_clk_gate: bool, mut cmd_mode: bool) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param, client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_force_db_update\0".as_ptr()) as *const u8), (160 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_force_db_update\0".as_ptr()) as *const u8), (167 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, ((en_auto_active) as i32), req_mode, ((en_hw_sleep) as i32), ((en_clk_gate) as i32), (*(cesta)).mdp_clk_gate_disable_cnt, ((cmd_mode) as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    if (((*(cesta)).hw_ops).force_db_update).is_some() {
        ((((*(cesta)).hw_ops).force_db_update).unwrap_unchecked())(cesta, (*(client)).client_index, en_auto_active, req_mode, en_hw_sleep, en_clk_gate, cmd_mode);
    }
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
}

// source line 177
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_reset_ctrl(mut client: *mut sde_cesta_client, mut en: bool) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param, client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_reset_ctrl\0".as_ptr()) as *const u8), (183 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_reset_ctrl\0".as_ptr()) as *const u8), (189 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, ((en) as i32), (3235823343 as u32));
    if (((*(cesta)).hw_ops).reset_ctrl).is_some() {
        ((((*(cesta)).hw_ops).reset_ctrl).unwrap_unchecked())(cesta, (*(client)).client_index, en);
    }
}

// source line 194
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_override_ctrl(mut client: *mut sde_cesta_client, mut force_flags: u32) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param, client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_override_ctrl\0".as_ptr()) as *const u8), (200 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_override_ctrl\0".as_ptr()) as *const u8), (206 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, force_flags, (3235823343 as u32));
    if (((*(cesta)).hw_ops).override_ctrl_setup).is_some() {
        ((((*(cesta)).hw_ops).override_ctrl_setup).unwrap_unchecked())(cesta, (*(client)).client_index, force_flags);
    }
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_splash_release(mut cesta_index: u32) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut core_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    core_clk = _sde_cesta_get_core_clk(cesta);
    if (!(!(core_clk).is_null())) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]core_clk not found\n\0".as_ptr()) as *const u8), ((b"sde_cesta_splash_release\0".as_ptr()) as *const u8), (223 as i32)) };
        return;
    }
    clk_set_rate(core_clk, (((19200000 as i32)) as u64));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_splash_release\0".as_ptr()) as *const u8), (229 as i32), ((-1i128) as i32), cesta_index, (3235823343 as u32));
}

// source line 232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_ctrl_setup(mut client: *mut sde_cesta_client, mut cfg: *mut sde_cesta_ctrl_cfg) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param, client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_ctrl_setup\0".as_ptr()) as *const u8), (238 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    if (((*(cesta)).hw_ops).ctrl_setup).is_some() {
        ((((*(cesta)).hw_ops).ctrl_setup).unwrap_unchecked())(cesta, (*(client)).client_index, cfg);
    }
    if !(cfg).is_null() {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_ctrl_setup\0".as_ptr()) as *const u8), (250 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, (((*(cfg)).enable) as i32), (*(cfg)).intf, (((*(cfg)).wb) as i32), (((*(cfg)).dual_dsi) as i32), (((*(cfg)).avr_enable) as i32), (((*(cfg)).auto_active_on_panic) as i32), (*(cfg)).req_mode, (((*(cfg)).hw_sleep_enable) as i32), (3235823343 as u32));
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_ctrl_setup\0".as_ptr()) as *const u8), (252 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, (3235823343 as u32));
    }
}

// source line 255
unsafe extern "C" fn _sde_cesta_is_update_required(mut client: *mut sde_cesta_client, mut params: *mut sde_cesta_params) -> bool {
    let mut client_data: *mut sde_cesta_client_data = (((&raw mut (*(client)).hw)) as *mut sde_cesta_client_data);
    if (((((!((*(client)).enabled))) && (((((*(params)).enable) as i32)) != 0))) || (((((((*(client)).enabled) as i32)) != 0) && ((!((*(params)).enable)))))) {
        return ((1 as i32)) != 0;
    } else {
        if ((((((*(params)).data).core_clk_rate_ab) != ((*(client_data)).core_clk_rate_ab))) || (((((*(params)).data).core_clk_rate_ib) != ((*(client_data)).core_clk_rate_ib)))) {
            return ((1 as i32)) != 0;
        } else {
            if ((((*(params)).data).bw_ab) != ((*(client_data)).bw_ab)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_clk_bw_check(mut client: *mut sde_cesta_client, mut params: *mut sde_cesta_params) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut c: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut client_data: *mut sde_cesta_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client_data);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut bw_ab: u64 = 0 as u64;
    let mut bw_ib: u64 = 0 as u64;
    let mut core_clk_ab: u64 = 0 as u64;
    let mut core_clk_ib: u64 = 0 as u64;
    let mut core_clk_rate: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__751: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__752: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__754: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__755: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__757: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__758: u64 = 0 as u64;
    '__lbl_end: {
        bw_ib = (0 as u64);
        ret = (0 as i32);
        if (((((!(!(client).is_null()))) || ((!(!(params).is_null()))))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
            (0 as i32);
            return (0 as i32);
        }
        cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
        mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
        if (!(_sde_cesta_is_update_required(client, params))) {
            break '__lbl_end;
        }
        bw_ab = ((*(params)).data).bw_ab;
        core_clk_ab = ((*(params)).data).core_clk_rate_ab;
        core_clk_ib = ((*(params)).data).core_clk_rate_ib;
        {
            c = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(c)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; c = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(c)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((!((*(c)).enabled))) || (((c) == (client)))) {
                    continue '__kf_loop_1;
                }
                client_data = (((&raw mut (*(c)).hw)) as *mut sde_cesta_client_data);
                { let __old = bw_ab; let __nv = __old.wrapping_add((*(client_data)).bw_ab); bw_ab = __nv; __nv };
                { let __old = core_clk_ab; let __nv = __old.wrapping_add((*(client_data)).core_clk_rate_ab); core_clk_ab = __nv; __nv };
                core_clk_ib = { let mut __UNIQUE_ID_x__751: u64 = core_clk_ib;
let mut __UNIQUE_ID_y__752: u64 = (*(client_data)).core_clk_rate_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__751) > (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
            }
        }
        if (((((*(cesta)).perf_cfg).num_ddr_channels) != 0) && ((((*(cesta)).perf_cfg).dram_efficiency) != 0)) {
            bw_ib = div_u64(((div_u64(bw_ab, ((*(cesta)).perf_cfg).num_ddr_channels)).wrapping_mul((((100 as i32)) as u64))), ((*(cesta)).perf_cfg).dram_efficiency);
        }
        if (({ let mut __UNIQUE_ID_x__754: u64 = bw_ab;
let mut __UNIQUE_ID_y__755: u64 = bw_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__754) > (__UNIQUE_ID_y__755)) { __UNIQUE_ID_x__754 } else { __UNIQUE_ID_y__755 }) }) > (((((*(cesta)).perf_cfg).max_bw_kbps).wrapping_mul((1000 as u64))))) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]client:%d/%d, BW exceeded - ab:%llu, ib:%llu, c_ab:%llu, max_kbps:%llu\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_check\0".as_ptr()) as *const u8), (319 as i32), (*(client)).client_index, (*(client)).scc_index, bw_ab, bw_ib, ((*(params)).data).bw_ab, ((*(cesta)).perf_cfg).max_bw_kbps) };
            ret = ((7 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        core_clk_rate = { let mut __UNIQUE_ID_x__757: u64 = core_clk_ab;
let mut __UNIQUE_ID_y__758: u64 = core_clk_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__757) > (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
        if ((core_clk_rate) > (((*(cesta)).perf_cfg).max_core_clk_rate)) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]client:%d/%d, Clk exceeded - ab:%llu, ib:%llu, c_ab:%llu, c_ib:%llu, max:%llu\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_check\0".as_ptr()) as *const u8), (331 as i32), (*(client)).client_index, (*(client)).scc_index, core_clk_ab, core_clk_ib, ((*(params)).data).core_clk_rate_ab, ((*(params)).data).core_clk_rate_ib, ((*(cesta)).perf_cfg).max_core_clk_rate) };
            ret = ((7 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mp = (((&raw mut ((*(cesta)).phandle).mp)) as *mut dss_module_power);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_2; }
                if ((((*((*(mp)).clk_config).wrapping_offset((i) as isize))).r#type) != ((((2 as i32)) as u32))) {
                    continue '__kf_loop_2;
                }
                core_clk_rate = ((clk_round_rate(((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk, core_clk_rate)) as u64);
                ret = sde_power_clk_set_rate((((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle), (((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8), core_clk_rate, (((1 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]client:%d/%d, cannot reserve core clk rate:%llu, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_check\0".as_ptr()) as *const u8), (348 as i32), (*(client)).client_index, (*(client)).scc_index, core_clk_rate, ret) };
                    ret = ((7 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    if (ret) != 0 {
        {
            c = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(c)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; c = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(c)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                client_data = (((&raw mut (*(c)).hw)) as *mut sde_cesta_client_data);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_clk_bw_check\0".as_ptr()) as *const u8), (360 as i32), ((-1i128) as i32), (*(c)).client_index, (*(c)).scc_index, (((*(c)).enabled) as i32), (((*(c)).pwr_st_override) as i32), (*(client_data)).core_clk_rate_ab, (*(client_data)).core_clk_rate_ib, (*(client_data)).bw_ab, (*(client_data)).bw_ib, (60333 as i32), (3235823343 as u32));
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]client:%d/%d, en:%d, ab:%llu, ib:%llu, c_ab:%llu, c_ib:%llu\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_check\0".as_ptr()) as *const u8), (367 as i32), (*(c)).client_index, (*(c)).scc_index, (((*(c)).enabled) as i32), (*(client_data)).bw_ab, (*(client_data)).bw_ib, (*(client_data)).core_clk_rate_ab, (*(client_data)).core_clk_rate_ib) };
            }
        }
    }
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 375
unsafe extern "C" fn _sde_cesta_clk_bw_vote(mut client: *mut sde_cesta_client, mut pwr_st_override: bool, mut clk_ab: u64, mut clk_ib: u64, mut bw_ab: u64, mut bw_ib: u64) {
    let mut cesta: *mut sde_cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut core_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut idle_bw_ab: u64 = (0 as u64);
    let mut idle_bw_ib: u64 = (0 as u64);
    let mut idle_clk_ab: u64 = (0 as u64);
    let mut idle_clk_ib: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    mp = (((&raw mut ((*(cesta)).phandle).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((b"core_clk\0".as_ptr()) as *const u8))) != 0)) {
                core_clk = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk;
                break '__kf_loop_1;
            }
        }
    }
    if (((!(!(core_clk).is_null()))) || ((!(!((*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset(((*(client)).scc_index) as isize))).is_null())))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]core clk / bus handle not found - client:%d, scc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (394 as i32), (*(client)).client_index, (*(client)).scc_index) };
        return;
    }
    if (((clk_ab) != 0) || ((clk_ib) != 0)) {
        clk_ab = ((clk_round_rate(core_clk, clk_ab)) as u64);
        clk_ib = ((clk_round_rate(core_clk, clk_ib)) as u64);
    }
    if pwr_st_override {
        idle_bw_ab = bw_ab;
        idle_bw_ib = bw_ib;
        idle_clk_ab = clk_ab;
        idle_clk_ib = clk_ib;
    } else {
        idle_clk_ab = (0 as u64);
        idle_clk_ib = (*(client)).base_freq;
    }
    ret = qcom_clk_crmb_set_rate(core_clk, (0 as u32), (*(client)).scc_index, (0 as u32), (0 as u32), ((idle_clk_ab) as u32), ((idle_clk_ib) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]clk active vote failed - ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (423 as i32), ret) };
    }
    ret = qcom_clk_crmb_set_rate(core_clk, (0 as u32), (*(client)).scc_index, (0 as u32), (((1 as i32)) as u32), ((clk_ab) as u32), ((clk_ib) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]clk active vote failed - ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (428 as i32), ret) };
    }
    icc_set_tag((*((((&raw mut (*(cesta)).bus_hdl_idle)) as *mut *mut icc_path)).wrapping_offset(((*(client)).scc_index) as isize)), (((1 as i32)) as u32));
    ret = icc_set_bw((*((((&raw mut (*(cesta)).bus_hdl_idle)) as *mut *mut icc_path)).wrapping_offset(((*(client)).scc_index) as isize)), (({ let __a: u64 = idle_bw_ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = idle_bw_ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]bw idle vote failed - ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (435 as i32), ret) };
    }
    icc_set_tag((*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset(((*(client)).scc_index) as isize)), (((2 as i32)) as u32));
    ret = icc_set_bw((*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset(((*(client)).scc_index) as isize)), (({ let __a: u64 = bw_ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = bw_ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]bw active vote failed - ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (440 as i32), ret) };
    }
    ret = crm_write_pwr_states((*(cesta)).crm_dev, (*(client)).scc_index);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]crm_write_pwr_states failed - ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (445 as i32), ret) };
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_cesta_clk_bw_vote\0".as_ptr()) as *const u8), (448 as i32), ((-1i128) as i32), (*(client)).scc_index, clk_ab, clk_ib, idle_clk_ab, idle_clk_ib, bw_ab, bw_ib, idle_bw_ab, idle_bw_ib, (3235823343 as u32));
}

// source line 451
unsafe extern "C" fn sde_cesta_clk_bw_update_helper(mut client: *mut sde_cesta_client, mut params: *mut sde_cesta_params, mut client_data: *mut sde_cesta_client_data) {
    if (((((!(!(client).is_null()))) || ((!(!(params).is_null()))))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid values - client:%d, param:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_update_helper\0".as_ptr()) as *const u8), (456 as i32), (((!((!(!(client).is_null()))))) as i32), (((!((!(!(params).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if (((((*(client)).vote_state) == ((((1 as i32)) as u32)))) || ((((((*(client)).vote_state) == ((((2 as i32)) as u32)))) && ((!((*(params)).enable)))))) {
        _sde_cesta_clk_bw_vote(client, (*(client)).pwr_st_override, ((*(params)).data).core_clk_rate_ab, ((*(params)).data).core_clk_rate_ib, ((*(params)).data).bw_ab, ((*(params)).data).bw_ib);
    } else {
        if ((((((*(params)).post_commit) as i32)) != 0) && ((((((((*(client)).vote_state) == ((((3 as i32)) as u32)))) || ((((*(client)).vote_state) == ((((4 as i32)) as u32)))))) || ((((*(client)).vote_state) == ((((2 as i32)) as u32))))))) {
            (*(client)).pwr_st_override = ((1 as i32)) != 0;
            _sde_cesta_clk_bw_vote(client, (*(client)).pwr_st_override, (*(client_data)).core_clk_rate_ab, (*(client_data)).core_clk_rate_ib, (*(client_data)).bw_ab, (*(client_data)).bw_ib);
        } else {
            if (((*(client)).vote_state) == ((((4 as i32)) as u32))) {
                _sde_cesta_clk_bw_vote(client, (*(client)).pwr_st_override, ((*(params)).data).core_clk_rate_ab, ((*(params)).data).core_clk_rate_ib, (*(client_data)).bw_ab, (*(client_data)).bw_ib);
            } else {
                if (((*(client)).vote_state) == ((((3 as i32)) as u32))) {
                    _sde_cesta_clk_bw_vote(client, (*(client)).pwr_st_override, (*(client_data)).core_clk_rate_ab, (*(client_data)).core_clk_rate_ib, ((*(params)).data).bw_ab, ((*(params)).data).bw_ib);
                }
            }
        }
    }
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_clk_bw_update(mut client: *mut sde_cesta_client, mut params: *mut sde_cesta_params) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut c: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut client_data: *mut sde_cesta_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client_data);
    let mut hw_data: *mut sde_cesta_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client_data);
    let mut bw_ab: u64 = 0 as u64;
    let mut bw_ib: u64 = 0 as u64;
    let mut params_max: u64 = 0 as u64;
    let mut client_max: u64 = 0 as u64;
    let mut clk_vote: u32 = 0 as u32;
    let mut bw_vote: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__760: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__761: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__763: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__764: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__766: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__767: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__769: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__770: u64 = 0 as u64;
    '__lbl_end: {
        '__lbl_skip_calc: {
            bw_ab = (0 as u64);
            bw_ib = (0 as u64);
            clk_vote = (0 as u32);
            bw_vote = (0 as u32);
            if (((((!(!(client).is_null()))) || ((!(!(params).is_null()))))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid values - client:%d, param:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_clk_bw_update\0".as_ptr()) as *const u8), (510 as i32), (((!((!(!(client).is_null()))))) as i32), (((!((!(!(params).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return;
            }
            cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
            mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
            client_data = (((&raw mut (*(client)).hw)) as *mut sde_cesta_client_data);
            if (*(params)).post_commit {
                if (((((((*(client)).vote_state) == ((((3 as i32)) as u32)))) || ((((*(client)).vote_state) == ((((4 as i32)) as u32)))))) || ((((*(client)).vote_state) == ((((2 as i32)) as u32))))) {
                    break '__lbl_skip_calc;
                } else {
                    break '__lbl_end;
                }
            }
            if (!(_sde_cesta_is_update_required(client, params))) {
                if ((((((((*(client)).pwr_st_override) as i32)) != 0) && ((!((*(params)).pwr_st_override))))) || (((((*(params)).pwr_st_override) as i32)) != 0)) {
                    (*(client)).vote_state = (((1 as i32)) as u32);
                    break '__lbl_skip_calc;
                } else {
                    (*(client)).vote_state = (0 as u32);
                    break '__lbl_end;
                }
            }
            params_max = { let mut __UNIQUE_ID_x__760: u64 = ((*(params)).data).core_clk_rate_ab;
let mut __UNIQUE_ID_y__761: u64 = ((*(params)).data).core_clk_rate_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__760) > (__UNIQUE_ID_y__761)) { __UNIQUE_ID_x__760 } else { __UNIQUE_ID_y__761 }) };
            client_max = { let mut __UNIQUE_ID_x__763: u64 = (*(client_data)).core_clk_rate_ab;
let mut __UNIQUE_ID_y__764: u64 = (*(client_data)).core_clk_rate_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__763) > (__UNIQUE_ID_y__764)) { __UNIQUE_ID_x__763 } else { __UNIQUE_ID_y__764 }) };
            if ((params_max) > (client_max)) {
                clk_vote = (((1 as i32)) as u32);
            } else {
                if ((params_max) < (client_max)) {
                    clk_vote = (((2 as i32)) as u32);
                }
            }
            bw_ab = ((*(params)).data).bw_ab;
            {
                c = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(c)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; c = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(c)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((!((*(c)).enabled))) || (((c) == (client)))) {
                        continue '__kf_loop_1;
                    }
                    hw_data = (((&raw mut (*(c)).hw)) as *mut sde_cesta_client_data);
                    { let __old = bw_ab; let __nv = __old.wrapping_add((*(hw_data)).bw_ab); bw_ab = __nv; __nv };
                }
            }
            if (((((((!((*(params)).max_vote))) && (((((*(params)).enable) as i32)) != 0))) && ((((*(cesta)).perf_cfg).num_ddr_channels) != 0))) && ((((*(cesta)).perf_cfg).dram_efficiency) != 0)) {
                bw_ib = div_u64(((div_u64(bw_ab, ((*(cesta)).perf_cfg).num_ddr_channels)).wrapping_mul((((100 as i32)) as u64))), ((*(cesta)).perf_cfg).dram_efficiency);
                ((*(params)).data).bw_ib = bw_ib;
            }
            params_max = { let mut __UNIQUE_ID_x__766: u64 = ((*(params)).data).bw_ab;
let mut __UNIQUE_ID_y__767: u64 = ((*(params)).data).bw_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__766) > (__UNIQUE_ID_y__767)) { __UNIQUE_ID_x__766 } else { __UNIQUE_ID_y__767 }) };
            client_max = { let mut __UNIQUE_ID_x__769: u64 = (*(client_data)).bw_ab;
let mut __UNIQUE_ID_y__770: u64 = (*(client_data)).bw_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__769) > (__UNIQUE_ID_y__770)) { __UNIQUE_ID_x__769 } else { __UNIQUE_ID_y__770 }) };
            if ((params_max) > (client_max)) {
                bw_vote = (((1 as i32)) as u32);
            } else {
                if ((params_max) < (client_max)) {
                    bw_vote = (((2 as i32)) as u32);
                }
            }
            if ((bw_vote) == (clk_vote)) {
                (*(client)).vote_state = bw_vote;
            } else {
                if ((((bw_vote) == ((((1 as i32)) as u32)))) && (((clk_vote) == ((((2 as i32)) as u32))))) {
                    (*(client)).vote_state = (((3 as i32)) as u32);
                } else {
                    if ((((bw_vote) == ((((2 as i32)) as u32)))) && (((clk_vote) == ((((1 as i32)) as u32))))) {
                        (*(client)).vote_state = (((4 as i32)) as u32);
                    } else {
                        if (((!((bw_vote) != 0))) || ((!((clk_vote) != 0)))) {
                            (*(client)).vote_state = (if (bw_vote) != 0 { bw_vote } else { clk_vote });
                        }
                    }
                }
            }
        } // label: skip_calc
        (*(client)).pwr_st_override = (*(params)).pwr_st_override;
        (*(client)).enabled = (*(params)).enable;
        sde_cesta_clk_bw_update_helper(client, params, client_data);
        memcpy(((client_data) as *mut core::ffi::c_void), (((((&raw mut (*(params)).data)) as *mut sde_cesta_client_data)) as *const core::ffi::c_void), (32u64));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_clk_bw_update\0".as_ptr()) as *const u8), (599 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, (((*(client)).enabled) as i32), (((*(client)).pwr_st_override) as i32), (*(client)).vote_state, (*(client_data)).core_clk_rate_ab, (*(client_data)).core_clk_rate_ib, (*(client_data)).bw_ab, (*(client_data)).bw_ib, (((*(params)).pwr_st_override) as i32), (((*(params)).post_commit) as i32), (3235823343 as u32));
    } // label: end
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_poll_handshake(mut client: *mut sde_cesta_client) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut rc: i32 = 0 as i32;
    let mut start: i64 = 0 as i64;
    let mut end: i64 = 0 as i64;
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param - client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_poll_handshake\0".as_ptr()) as *const u8), (613 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    if (!((((*(cesta)).hw_ops).poll_handshake).is_some())) {
        return;
    }
    start = ktime_get();
    rc = ((((*(cesta)).hw_ops).poll_handshake).unwrap_unchecked())(cesta, (*(client)).scc_index);
    end = ktime_get();
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_poll_handshake\0".as_ptr()) as *const u8), (626 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, (if (rc) != 0 { (((60333 as i32)) as i64) } else { ktime_us_delta(end, start) }), (3235823343 as u32));
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_get_status(mut client: *mut sde_cesta_client, mut status: *mut sde_cesta_scc_status) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param - client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_get_status\0".as_ptr()) as *const u8), (635 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    if (((*(cesta)).hw_ops).get_status).is_some() {
        ((((*(cesta)).hw_ops).get_status).unwrap_unchecked())(cesta, (*(client)).scc_index, status);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_get_status\0".as_ptr()) as *const u8), (644 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, (*(status)).frame_region, (*(status)).sch_handshake, (*(status)).fsm_state, (*(status)).flush_missed_counter, (3235823343 as u32));
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_sw_client_update(mut cesta_index: u32, mut data: *mut sde_cesta_sw_client_data, mut flag: u32) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut core_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut cmd: crm_cmd = core::mem::zeroed::<crm_cmd>();
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        cmd = { let mut __init: crm_cmd = core::mem::zeroed();
__init };
        ret = (0 as i32);
        if (!(sde_cesta_is_enabled(cesta_index))) {
            return (0 as i32);
        }
        cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_sw_client_update\0".as_ptr()) as *const u8), (661 as i32), ((-1i128) as i32), cesta_index, flag, ((*(data)).data).core_clk_rate_ab, ((*(data)).data).core_clk_rate_ib, ((*(data)).data).bw_ab, ((*(data)).data).bw_ib, (*(data)).aoss_cp_level, (3235823343 as u32));
        mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
        if (((flag) & ((((2 as i32)) as u32)))) != 0 {
            icc_set_tag((*(cesta)).sw_client_bus_hdl, (((1 as i32)) as u32));
            ret = icc_set_bw((*(cesta)).sw_client_bus_hdl, (({ let __a: u64 = ((*(data)).data).bw_ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = ((*(data)).data).bw_ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]sw-client-0 BW vote failed ab:%llu, ib%llu, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_sw_client_update\0".as_ptr()) as *const u8), (671 as i32), ((*(data)).data).bw_ab, ((*(data)).data).bw_ib, ret) };
                break '__lbl_end;
            }
            (((*(cesta)).sw_client).data).bw_ab = ((*(data)).data).bw_ab;
            (((*(cesta)).sw_client).data).bw_ib = ((*(data)).data).bw_ib;
        }
        if (((flag) & ((((4 as i32)) as u32)))) != 0 {
            (cmd).data = (*(data)).aoss_cp_level;
            (cmd).resource_idx = (0 as u32);
            (cmd).wait = ((1 as i32)) != 0;
            ((cmd).pwr_state).sw = (0 as u32);
            ret = crm_write_perf_ol((*(cesta)).crm_dev, (((1 as i32)) as u32), (0 as u32), (((((&raw mut (cmd))) as *mut crm_cmd)) as *const crm_cmd));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]sw-client-0 AOSS vote failed - cp_level:%d, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_sw_client_update\0".as_ptr()) as *const u8), (687 as i32), (*(data)).aoss_cp_level, ret) };
                break '__lbl_end;
            }
            ((*(cesta)).sw_client).aoss_cp_level = (*(data)).aoss_cp_level;
        }
        if (((flag) & ((((1 as i32)) as u32)))) != 0 {
            core_clk = _sde_cesta_get_core_clk(cesta);
            if (!(!(core_clk).is_null())) {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]core_clk not found\n\0".as_ptr()) as *const u8), ((b"sde_cesta_sw_client_update\0".as_ptr()) as *const u8), (696 as i32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            ret = qcom_clk_crmb_set_rate(core_clk, (((1 as i32)) as u32), (0 as u32), (0 as u32), (0 as u32), ((((*(data)).data).core_clk_rate_ab) as u32), ((((*(data)).data).core_clk_rate_ib) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]sw-client-0 Clk vote failed, ab:%llu, ib:%llu, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_sw_client_update\0".as_ptr()) as *const u8), (705 as i32), ((*(data)).data).core_clk_rate_ab, ((*(data)).data).core_clk_rate_ib, ret) };
                break '__lbl_end;
            }
            (((*(cesta)).sw_client).data).core_clk_rate_ab = ((*(data)).data).core_clk_rate_ab;
            (((*(cesta)).sw_client).data).core_clk_rate_ib = ((*(data)).data).core_clk_rate_ib;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_aoss_update(mut client: *mut sde_cesta_client, mut cp_level: u32) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut cmd: crm_cmd = { let mut __init: crm_cmd = core::mem::zeroed();
__init };
    let mut ret: i32 = (0 as i32);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param - client:%d, cesta_index:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_aoss_update\0".as_ptr()) as *const u8), (725 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    (cmd).data = cp_level;
    (cmd).resource_idx = (0 as u32);
    (cmd).wait = ((1 as i32)) != 0;
    ((cmd).pwr_state).sw = (0 as u32);
    ret = crm_write_perf_ol((*(cesta)).crm_dev, (((1 as i32)) as u32), (*(client)).scc_index, (((((&raw mut (cmd))) as *mut crm_cmd)) as *const crm_cmd));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]AOSS vote failed - client:%d, scc:%d, cp_level:%d, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_aoss_update\0".as_ptr()) as *const u8), (738 as i32), (*(client)).client_index, (*(client)).scc_index, cp_level, ret) };
    } else {
        (*(client)).aoss_cp_level = cp_level;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_aoss_update\0".as_ptr()) as *const u8), (742 as i32), ((-1i128) as i32), (*(client)).client_index, (*(client)).scc_index, cp_level, ret, (3235823343 as u32));
    return ret;
}

// source line 747
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_get_core_clk_rate(mut cesta_index: u32) -> u64 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut c: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut client_data: *mut sde_cesta_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client_data);
    let mut core_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut core_clk_ab: u64 = (0 as u64);
    let mut core_clk_ib: u64 = (0 as u64);
    let mut core_clk_rate: u64 = (0 as u64);
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return (0 as u64);
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    core_clk = _sde_cesta_get_core_clk(cesta);
    if (!(!(core_clk).is_null())) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]core_clk not found\n\0".as_ptr()) as *const u8), ((b"sde_cesta_get_core_clk_rate\0".as_ptr()) as *const u8), (762 as i32)) };
        return (0 as u64);
    }
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    {
        c = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(c)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; c = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(c)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((*(c)).enabled)) {
                continue '__kf_loop_1;
            }
            client_data = (((&raw mut (*(c)).hw)) as *mut sde_cesta_client_data);
            { let __old = core_clk_ab; let __nv = __old.wrapping_add((*(client_data)).core_clk_rate_ab); core_clk_ab = __nv; __nv };
            core_clk_ib = { let mut __UNIQUE_ID_x__772: u64 = core_clk_ib;
let mut __UNIQUE_ID_y__773: u64 = (*(client_data)).core_clk_rate_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__772) > (__UNIQUE_ID_y__773)) { __UNIQUE_ID_x__772 } else { __UNIQUE_ID_y__773 }) };
        }
    }
    core_clk_rate = { let mut __UNIQUE_ID_x__775: u64 = core_clk_ab;
let mut __UNIQUE_ID_y__776: u64 = core_clk_ib;
{
    {
    }
}
(if ((__UNIQUE_ID_x__775) > (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) };
    core_clk_rate = ((clk_round_rate(core_clk, core_clk_rate)) as u64);
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_get_core_clk_rate\0".as_ptr()) as *const u8), (782 as i32), ((-1i128) as i32), cesta_index, core_clk_rate, core_clk_ab, core_clk_ib, (3235823343 as u32));
    return core_clk_rate;
}

// source line 787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_create_client(mut cesta_index: u32, mut client_name: *mut u8) -> *mut sde_cesta_client {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    static mut id: i32 = 0 as i32;
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    client = ((devm_kzalloc((*(cesta)).dev, (120u64), (3264 as u32))) as *mut sde_cesta_client);
    if (!(!(client).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_cesta_client);
    }
    sized_strscpy((((&raw mut (*(client)).name)) as *mut u8), ((client_name) as *const u8), (((32 as i32)) as u64));
    (*(client)).cesta_index = cesta_index;
    (*(client)).client_index = ((id) as u32);
    (*(client)).scc_index = (*((((&raw mut (*(cesta)).scc_index)) as *mut u32)).wrapping_offset((id) as isize));
    (*(client)).base_freq = (((*(cesta)).xo_freq).wrapping_add((((1000 as i32)) as u64)));
    (0 as i32);
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    list_add((((&raw mut (*(client)).list)) as *mut list_head), (((&raw mut (*(cesta)).client_list)) as *mut list_head));
    { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old };
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    return client;
}

// source line 817
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_destroy_client(mut client: *mut sde_cesta_client) {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(client).is_null()))) || ((((*(client)).cesta_index) >= ((((1 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid params - client:%d, cesta_idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_destroy_client\0".as_ptr()) as *const u8), (823 as i32), (((!((!(!(client).is_null()))))) as i32), (if !(client).is_null() { (*(client)).cesta_index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset(((*(client)).cesta_index) as isize));
    if (!(!(cesta).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    list_del_init((((&raw mut (*(client)).list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_resource_disable(mut cesta_index: u32) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut sw_data: sde_cesta_sw_client_data = { let mut __init: sde_cesta_sw_client_data = core::mem::zeroed();
__init };
    let mut sw_update_flag: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return (0 as i32);
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_resource_disable\0".as_ptr()) as *const u8), (849 as i32), ((-1i128) as i32), cesta_index, (((*(cesta)).sw_fs_enabled) as i32), (4369 as i32), (3235823343 as u32));
    if (*(cesta)).sw_fs_enabled {
        (sw_data).aoss_cp_level = (0 as u32);
        sw_update_flag = (((6 as i32)) as u32);
        if !((*(cesta)).fs).is_null() {
            ret = regulator_set_mode((*(cesta)).fs, (((1 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]vdd reg fast mode set failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_resource_disable\0".as_ptr()) as *const u8), (859 as i32), ret) };
                return ret;
            }
        } else {
            if !((*(cesta)).pd_fs).is_null() {
                pm_runtime_put_sync((*(cesta)).pd_fs);
            }
        }
        (*(cesta)).sw_fs_enabled = ((0 as i32)) != 0;
    }
    { let __old = sw_update_flag; let __nv = (__old | ((((2 as i32)) as u32))); sw_update_flag = __nv; __nv };
    ret = sde_cesta_sw_client_update(cesta_index, (((&raw mut (sw_data))) as *mut sde_cesta_sw_client_data), sw_update_flag);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]sw-client voting failed, ret:%d\0".as_ptr()) as *const u8), ((b"sde_cesta_resource_disable\0".as_ptr()) as *const u8), (873 as i32), ret) };
        return ret;
    }
    phandle = (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle);
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    sde_power_mmrm_reserve(phandle);
    msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (0 as i32));
    ret = _sde_cesta_check_mode2_entry_status(cesta_index);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]mode2 entry failed ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_resource_disable\0".as_ptr()) as *const u8), (885 as i32), ret) };
    }
    usleep_range((((500 as i32)) as u64), (((510 as i32)) as u64));
    return ret;
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_resource_enable(mut cesta_index: u32) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut sw_data: sde_cesta_sw_client_data = { let mut __init: sde_cesta_sw_client_data = core::mem::zeroed();
__init };
    let mut sw_update_flag: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    if (!(sde_cesta_is_enabled(cesta_index))) {
        return (0 as i32);
    }
    cesta = (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((cesta_index) as isize));
    phandle = (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle);
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_cesta_resource_enable\0".as_ptr()) as *const u8), (918 as i32), ((-1i128) as i32), cesta_index, (((*(cesta)).sw_fs_enabled) as i32), (3235823343 as u32));
    ret = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), (1 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]clock enable failed, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_resource_enable\0".as_ptr()) as *const u8), (922 as i32), ret) };
        return ret;
    }
    if (*(cesta)).sw_fs_enabled {
        (sw_data).aoss_cp_level = (((4 as i32)) as u32);
        ((sw_data).data).bw_ab = (0 as u64);
        ((sw_data).data).bw_ib = ((((*(cesta)).perf_cfg).max_bw_kbps).wrapping_mul((1000 as u64)));
        sw_update_flag = (((6 as i32)) as u32);
        ret = sde_cesta_sw_client_update(cesta_index, (((&raw mut (sw_data))) as *mut sde_cesta_sw_client_data), sw_update_flag);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]AOSS/BW sw-client voting failed, ret:%d\0".as_ptr()) as *const u8), ((b"sde_cesta_resource_enable\0".as_ptr()) as *const u8), (940 as i32), ret) };
            return ret;
        }
    }
    return (0 as i32);
}

// source line 949
unsafe extern "C" fn _sde_debugfs_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut client: *mut sde_cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    let mut c_data: *mut sde_cesta_client_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client_data);
    let mut status: sde_cesta_scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
    let mut enabled: bool = ((0 as i32)) != 0;
    let mut pwr_event: u32 = 0 as u32;
    if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    cesta = (((*(s)).private) as *mut sde_cesta);
    mutex_lock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    {
        client = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; client = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            c_data = (((&raw mut (*(client)).hw)) as *mut sde_cesta_client_data);
            { let __old = enabled; let __nv = (__old | (((((*(client)).enabled) as i32)) != 0)); enabled = __nv; __nv };
            seq_printf(s, ((b"client%d:%s en:%d\n\0".as_ptr()) as *const u8), (*(client)).client_index, (((&raw mut (*(client)).name)) as *mut u8), (((*(client)).enabled) as i32));
            seq_printf(s, ((b"\t pwr_override:%d vote_state:%d aoss_cp_level:%d\n\0".as_ptr()) as *const u8), (((*(client)).pwr_st_override) as i32), (*(client)).vote_state, (*(client)).aoss_cp_level);
            seq_printf(s, ((b"\t HW-Client - core_clk[ab,ib]:%llu,%llu \0".as_ptr()) as *const u8), (*(c_data)).core_clk_rate_ab, (*(c_data)).core_clk_rate_ib);
            seq_printf(s, ((b"bw[ab,ib]:%llu,%llu \0".as_ptr()) as *const u8), (*(c_data)).bw_ab, (*(c_data)).bw_ib);
            seq_puts(s, ((b"\n\n\0".as_ptr()) as *const u8));
        }
    }
    c_data = (((&raw mut ((*(cesta)).sw_client).data)) as *mut sde_cesta_client_data);
    seq_printf(s, ((b"SW-Client-0 - core_clk[ab,ib]:%llu,%llu \0".as_ptr()) as *const u8), (*(c_data)).core_clk_rate_ab, (*(c_data)).core_clk_rate_ib);
    seq_printf(s, ((b"bw[ab,ib]:%llu,%llu \0".as_ptr()) as *const u8), (*(c_data)).bw_ab, (*(c_data)).bw_ib);
    seq_printf(s, ((b"aoss_cp_level:%d\n\0".as_ptr()) as *const u8), ((*(cesta)).sw_client).aoss_cp_level);
    seq_puts(s, ((b"\n\n\0".as_ptr()) as *const u8));
    if (((((((enabled) as i32)) != 0) && ((((*(cesta)).hw_ops).get_status).is_some()))) && ((((*(cesta)).hw_ops).get_pwr_event).is_some())) {
        pwr_event = ((((*(cesta)).hw_ops).get_pwr_event).unwrap_unchecked())(cesta);
        seq_printf(s, ((b"PWR_event:%d\n\0".as_ptr()) as *const u8), pwr_event);
        {
            client = { {
}
((((((((*((((&raw mut (*(cesta)).client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_cesta_client = { {
}
(((((((((*(client)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((104 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_cesta_client) }; client = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(client)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cesta)).client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                ((((*(cesta)).hw_ops).get_status).unwrap_unchecked())(cesta, (*(client)).client_index, (((&raw mut (status))) as *mut sde_cesta_scc_status));
                seq_printf(s, ((b"SCC[%d] status - \0".as_ptr()) as *const u8), (*(client)).client_index);
                seq_printf(s, ((b"frame_region:%d scc_hshake:%d fsm_st:%d flush_miss_cnt:%d\n\0".as_ptr()) as *const u8), (status).frame_region, (status).sch_handshake, (status).fsm_state, (status).flush_missed_counter);
            }
        }
    }
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    mutex_unlock((((&raw mut (*(cesta)).client_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1008
unsafe extern "C" fn _sde_debugfs_status_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_debugfs_status_show), (*(inode)).i_private);
}

// source line 1020
unsafe extern "C" fn _sde_cesta_init_debugfs(mut cesta: *mut sde_cesta, mut name: *mut u8) {
    (*(cesta)).debugfs_root = debugfs_create_dir(((name) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if (!(!((*(cesta)).debugfs_root).is_null())) {
        return;
    }
    debugfs_create_file_full(((b"status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(cesta)).debugfs_root, ((cesta) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_status_fops))) as *const file_operations));
    debugfs_create_x32(((b"debug_mode\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(cesta)).debugfs_root, (((&raw mut (*(cesta)).debug_mode)) as *mut u32));
}

// source line 1036
unsafe extern "C" fn sde_cesta_get_io_resources(mut io_res: *mut msm_io_res, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut sde_cesta: *mut sde_cesta = ((data) as *mut sde_cesta);
    let mut pdev: *mut platform_device = { {
}
((((((((*(sde_cesta)).dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    rc = msm_dss_get_io_mem(pdev, (((&raw mut (*(io_res)).mem)) as *mut list_head));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]failed to get cesta io mem, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_get_io_resources\0".as_ptr()) as *const u8), (1044 as i32), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 1051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut i: i32 = 0 as i32;
    let mut vm_event_ops: msm_vm_ops = { let mut __init: msm_vm_ops = core::mem::zeroed();
__init.vm_get_io_resources = Some(sde_cesta_get_io_resources);
__init };
    if (((!(!(dev).is_null()))) || ((!(!(master).is_null())))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param(s), dev:%d, master:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_bind\0".as_ptr()) as *const u8), (1061 as i32), (((!((!(!(dev).is_null()))))) as i32), (((!((!(!(master).is_null()))))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cesta = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut sde_cesta);
    if (!(!(cesta).is_null())) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid sde cesta\n\0".as_ptr()) as *const u8), ((b"sde_cesta_bind\0".as_ptr()) as *const u8), (1067 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_dbg_reg_register_base(((b"sde_rsc_rscc\0".as_ptr()) as *const u8), ((*(cesta)).rscc_io).base, ((((*(cesta)).rscc_io).len) as u64), msm_get_phys_addr(pdev, ((b"rscc\0".as_ptr()) as *const u8)), (2 as u64));
    sde_dbg_reg_register_base(((b"sde_rsc_wrapper\0".as_ptr()) as *const u8), ((*(cesta)).wrapper_io).base, ((((*(cesta)).wrapper_io).len) as u64), msm_get_phys_addr(pdev, ((b"wrapper\0".as_ptr()) as *const u8)), (2 as u64));
    sde_dbg_reg_register_base(((b"disp_cc\0".as_ptr()) as *const u8), ((*(cesta)).disp_cc_io).base, ((((*(cesta)).disp_cc_io).len) as u64), msm_get_phys_addr(pdev, ((b"disp_cc\0".as_ptr()) as *const u8)), (2 as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cesta)).scc_count))) { break '__kf_loop_1; }
            let mut blk_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
            snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"scc_%u\0".as_ptr()) as *const u8), (*((((&raw mut (*(cesta)).scc_index)) as *mut u32)).wrapping_offset((i) as isize)));
            sde_dbg_reg_register_base((((((&raw mut (blk_name))) as *mut u8)) as *const u8), ((*((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((i) as isize))).base, ((((*((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((i) as isize))).len) as u64), msm_get_phys_addr(pdev, (((((&raw mut (blk_name))) as *mut u8)) as *const u8)), (2 as u64));
        }
    }
    msm_register_vm_event(master, dev, (((&raw mut (vm_event_ops))) as *mut msm_vm_ops), ((cesta) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_cesta_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    if (((!(!(dev).is_null()))) || ((!(!(master).is_null())))) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid param(s), dev:%d, master:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_unbind\0".as_ptr()) as *const u8), (1099 as i32), (((!((!(!(dev).is_null()))))) as i32), (((!((!(!(master).is_null()))))) as i32)) };
        return;
    }
    cesta = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut sde_cesta);
    if (!(!(cesta).is_null())) {
        { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]invalid sde cesta\n\0".as_ptr()) as *const u8), ((b"sde_cesta_unbind\0".as_ptr()) as *const u8), (1105 as i32)) };
        return;
    }
    msm_unregister_vm_event(master, dev);
}

// source line 1117
unsafe extern "C" fn sde_cesta_deinit(mut pdev: *mut platform_device, mut cesta: *mut sde_cesta) {
    let mut i: i32 = 0 as i32;
    if (!(!(cesta).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cesta)).scc_count))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize))).is_null() {
                icc_put((*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize)));
            }
            if !((*((((&raw mut (*(cesta)).bus_hdl_idle)) as *mut *mut icc_path)).wrapping_offset((i) as isize))).is_null() {
                icc_put((*((((&raw mut (*(cesta)).bus_hdl_idle)) as *mut *mut icc_path)).wrapping_offset((i) as isize)));
            }
        }
    }
    if !((*(cesta)).sw_client_bus_hdl).is_null() {
        icc_put((*(cesta)).sw_client_bus_hdl);
    }
    if (*(cesta)).sw_fs_enabled {
        if !((*(cesta)).pd_fs).is_null() {
            pm_runtime_put_sync((*(cesta)).pd_fs);
        } else {
            if !((*(cesta)).fs).is_null() {
                regulator_disable((*(cesta)).fs);
            }
        }
    }
    if !((*(cesta)).pd_fs).is_null() {
        dev_pm_domain_detach((*(cesta)).pd_fs, ((0 as i32)) != 0);
    }
    if !(((*(cesta)).rscc_io).base).is_null() {
        msm_dss_iounmap((((&raw mut (*(cesta)).rscc_io)) as *mut dss_io_data));
    }
    if !(((*(cesta)).wrapper_io).base).is_null() {
        msm_dss_iounmap((((&raw mut (*(cesta)).wrapper_io)) as *mut dss_io_data));
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cesta)).scc_count))) { break '__kf_loop_2; }
            if !(((*((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((i) as isize))).base).is_null() {
                msm_dss_iounmap((((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset((i) as isize))) as *mut dss_io_data));
            }
        }
    }
    sde_power_resource_deinit(pdev, (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle));
}

// source line 1158
unsafe extern "C" fn sde_cesta_probe(mut pdev: *mut platform_device) -> i32 {
    let mut cesta: *mut sde_cesta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut path: *mut icc_path = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut xo_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut blk_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut bus_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        cesta = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (984u64), (3264 as u32))) as *mut sde_cesta);
        if (!(!(cesta).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        platform_set_drvdata(pdev, ((cesta) as *mut core::ffi::c_void));
        (*(cesta)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        ret = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((((&raw mut (index))) as *mut i32)) as *mut u32));
        if (ret) != 0 {
            index = (0 as i32);
        }
        if ((index) >= ((1 as i32))) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]SDE CESTA supports probe till MAX_CESTA_COUNT:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1180 as i32), (1 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = sde_power_resource_init(pdev, (((&raw mut (*(cesta)).phandle)) as *mut sde_power_handle));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]power resource init failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1186 as i32), ret) };
            break '__lbl_fail;
        }
        ret = msm_dss_ioremap_byname(pdev, (((&raw mut (*(cesta)).rscc_io)) as *mut dss_io_data), ((b"rscc\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]rscc io data mapping failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1192 as i32), ret) };
            break '__lbl_fail;
        }
        ret = msm_dss_ioremap_byname(pdev, (((&raw mut (*(cesta)).wrapper_io)) as *mut dss_io_data), ((b"wrapper\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]wrapper io data mapping failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1198 as i32), ret) };
            break '__lbl_fail;
        }
        ret = msm_dss_ioremap_byname(pdev, (((&raw mut (*(cesta)).disp_cc_io)) as *mut dss_io_data), ((b"disp_cc\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]dispcc io data mapping failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1204 as i32), ret) };
            break '__lbl_fail;
        }
        (*(cesta)).scc_count = (0 as u32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                snprintf((((&raw mut (blk_name))) as *mut u8), (32u64), ((b"scc_%u\0".as_ptr()) as *const u8), i);
                ret = msm_dss_ioremap_byname(pdev, (((((((&raw mut (*(cesta)).scc_io)) as *mut dss_io_data)).wrapping_offset(((*(cesta)).scc_count) as isize))) as *mut dss_io_data), (((((&raw mut (blk_name))) as *mut u8)) as *const u8));
                if (ret) != 0 {
                    (0 as i32);
                    ret = (0 as i32);
                } else {
                    (*((((&raw mut (*(cesta)).scc_index)) as *mut u32)).wrapping_offset(((*(cesta)).scc_count) as isize)) = ((i) as u32);
                    { let __lp = ((&raw mut (*(cesta)).scc_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cesta)).scc_count))) { break '__kf_loop_2; }
                snprintf((((&raw mut (bus_name))) as *mut u8), (32u64), ((b"%s-%d\0".as_ptr()) as *const u8), ((b"qcom,sde-data-bus-hw\0".as_ptr()) as *mut u8), i);
                ret = of_property_match_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), (((((&raw mut (bus_name))) as *mut u8)) as *const u8));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]interconnect not found for %s, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1230 as i32), (((&raw mut (bus_name))) as *mut u8), ret) };
                    break '__lbl_fail;
                }
                path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (bus_name))) as *mut u8)) as *const u8));
                if IS_ERR_OR_NULL(((path) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]of_icc_get failed for %s, ret:%ld\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1237 as i32), (((&raw mut (bus_name))) as *mut u8), __kforge_ptr_err(((path) as *const core::ffi::c_void))) };
                    break '__lbl_fail;
                }
                (*((((&raw mut (*(cesta)).bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize)) = path;
                path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (bus_name))) as *mut u8)) as *const u8));
                if IS_ERR_OR_NULL(((path) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]of_icc_get for idle failed for %s, ret:%ld\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1245 as i32), (((&raw mut (bus_name))) as *mut u8), __kforge_ptr_err(((path) as *const core::ffi::c_void))) };
                    break '__lbl_fail;
                }
                (*((((&raw mut (*(cesta)).bus_hdl_idle)) as *mut *mut icc_path)).wrapping_offset((i) as isize)) = path;
            }
        }
        ret = of_property_match_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), ((b"qcom,sde-data-bus-sw-0\0".as_ptr()) as *const u8));
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]interconnect not found for %s, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1256 as i32), ((b"qcom,sde-data-bus-sw-0\0".as_ptr()) as *mut u8), ret) };
            break '__lbl_fail;
        }
        path = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"qcom,sde-data-bus-sw-0\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL(((path) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]of_icc_get failed for %s, ret:%ld\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1263 as i32), ((b"qcom,sde-data-bus-sw-0\0".as_ptr()) as *mut u8), __kforge_ptr_err(((path) as *const core::ffi::c_void))) };
            break '__lbl_fail;
        }
        (*(cesta)).sw_client_bus_hdl = path;
        (*(cesta)).crm_dev = crm_get_device(((b"disp_crm\0".as_ptr()) as *const u8));
        if IS_ERR_OR_NULL((((*(cesta)).crm_dev) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]get crm_dev failed:%ld\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1270 as i32), __kforge_ptr_err((((*(cesta)).crm_dev) as *const core::ffi::c_void))) };
            (*(cesta)).crm_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const device);
            break '__lbl_fail;
        }
        if !(((*(pdev)).dev).pm_domain).is_null() {
            pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
            (*(cesta)).pd_fs = (((&raw mut (*(pdev)).dev)) as *mut device);
            (*(cesta)).fs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
        } else {
            (*(cesta)).fs = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"vdd\0".as_ptr()) as *const u8));
            if IS_ERR_OR_NULL((((*(cesta)).fs) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]regulator get failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1282 as i32), ret) };
                (*(cesta)).fs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
            }
            (*(cesta)).pd_fs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        }
        if !((*(cesta)).pd_fs).is_null() {
            ret = pm_runtime_get_sync((*(cesta)).pd_fs);
        } else {
            if !((*(cesta)).fs).is_null() {
                ret = regulator_enable((*(cesta)).fs);
            }
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]regulator enabled failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1293 as i32), ret) };
            break '__lbl_fail;
        }
        (*(cesta)).sw_fs_enabled = ((1 as i32)) != 0;
        INIT_LIST_HEAD((((&raw mut (*(cesta)).client_list)) as *mut list_head));
        {
            __mutex_init((((&raw mut (*(cesta)).client_lock)) as *mut mutex), ((b"&cesta->client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*((((&raw mut (cesta_list))) as *mut *mut sde_cesta)).wrapping_offset((index) as isize)) = cesta;
        xo_clk = devm_clk_get(dev, ((b"xo\0".as_ptr()) as *const u8));
        if __kforge_is_err(((xo_clk) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]failed to get xo clock\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1305 as i32)) };
            break '__lbl_fail;
        }
        (*(cesta)).xo_freq = clk_get_rate(xo_clk);
        sde_cesta_hw_init(cesta);
        ((((*(cesta)).hw_ops).init).unwrap_unchecked())(cesta);
        snprintf((((&raw mut (name))) as *mut u8), (((32 as i32)) as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"sde_cesta_\0".as_ptr()) as *mut u8), index);
        _sde_cesta_init_debugfs(cesta, (((&raw mut (name))) as *mut u8));
        { {
}
_printk(((b"\x016[sde_cesta:%s:%d]: sde cesta index:%d probed successfully\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1316 as i32), index) };
        ret = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (sde_cesta_comp_ops))) as *const component_ops));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[sde_cesta:%s:%d]: [sde error cesta]component add failed, ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_cesta_probe\0".as_ptr()) as *const u8), (1320 as i32), ret) };
            break '__lbl_fail;
        }
        return (0 as i32);
    } // label: fail
    sde_cesta_deinit(pdev, cesta);
    return ret;
    0 as i32
}

// source line 1332
unsafe extern "C" fn sde_cesta_remove(mut pdev: *mut platform_device) {
    let mut cesta: *mut sde_cesta = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut sde_cesta);
    sde_cesta_deinit(pdev, cesta);
}

// source line 1355
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn sde_cesta_register() {
    __platform_driver_register((((&raw mut (sde_cesta_platform_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 1360
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn sde_cesta_unregister() {
    platform_driver_unregister((((&raw mut (sde_cesta_platform_driver))) as *mut platform_driver));
}

