// ===========================================================================
// LAYER 1: Module Core Logic — sde_encoder
// Source: qcom/opensource/display-drivers/msm/sde/sde_encoder.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_sde_encoder_underrun"]
    fn trace_sde_encoder_underrun(enc_id: u32, underrun_cnt: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_sde_hw_fence_status"]
    fn trace_sde_hw_fence_status(crtc: u32, fence: *mut u8, hw_fence_start_timestamp: u32, hw_fence_end_timestamp: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_cntr"]
    fn trace_sde_perf_uidle_cntr(crtc: u32, fal1_gate_cntr: u32, fal10_gate_cntr: u32, fal_wait_gate_cntr: u32, fal1_num_transitions_cntr: u32, fal10_num_transitions_cntr: u32, min_gate_cntr: u32, max_gate_cntr: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_status"]
    fn trace_sde_perf_uidle_status(crtc: u32, uidle_danger_status_0: u32, uidle_danger_status_1: u32, uidle_safe_status_0: u32, uidle_safe_status_1: u32, uidle_idle_status_0: u32, uidle_idle_status_1: u32, uidle_fal_status_0: u32, uidle_fal_status_1: u32, uidle_status: u32, uidle_en_fal10: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_sde_perf_uidle_status_v1"]
    fn trace_sde_perf_uidle_status_v1(crtc: u32, uidle_danger_status_2: u32, uidle_danger_status_3: u32, uidle_safe_status_2: u32, uidle_safe_status_3: u32, uidle_idle_status_2: u32, uidle_idle_status_3: u32, uidle_fal_status_2: u32, uidle_fal_status_3: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t37_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static sde_input_ids: [input_device_id; 2] = unsafe { { let mut __init: [input_device_id; 2] = core::mem::zeroed();
__init[0].flags = (((16 as i32)) as u64);
__init[0].evbit[0] = (8 as u64);
__init[0].absbit[0] = (27021597764222976 as u64);
__init } };
    pub static sde_encoder_helper_funcs: drm_encoder_helper_funcs = unsafe { { let mut __init: drm_encoder_helper_funcs = core::mem::zeroed();
__init.mode_set = Some(sde_encoder_virt_mode_set);
__init.disable = Some(sde_encoder_virt_disable);
__init.enable = Some(sde_encoder_virt_enable);
__init.atomic_check = Some(sde_encoder_virt_atomic_check);
__init } };
    pub static sde_encoder_funcs: drm_encoder_funcs = unsafe { { let mut __init: drm_encoder_funcs = core::mem::zeroed();
__init.destroy = Some(sde_encoder_destroy);
__init.late_register = Some(sde_encoder_late_register);
__init.early_unregister = Some(sde_encoder_early_unregister);
__init } };
}
use __globals::sde_input_ids;
use __globals::sde_encoder_helper_funcs;
use __globals::sde_encoder_funcs;

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_trusted_vm_release(mut sde_enc: *mut sde_encoder_virt) -> bool {
    let mut vm_req: u32 = (0 as u32);
    let mut hw_intf: *mut sde_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(sde_encoder_is_psr_supported((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)))) {
        return ((0 as i32)) != 0;
    }
    vm_req = (((if ((!({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) != ((((1 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    hw_intf = (*((*(sde_enc)).cur_master)).hw_intf;
    ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
    if ((!(hw_intf).is_null()) && ((((*(hw_intf)).ops).enable_infinite_vfp).is_some())) {
        ((((*(hw_intf)).ops).enable_infinite_vfp).unwrap_unchecked())(hw_intf, ((1 as i32)) != 0);
    }
    if ((!(ctl).is_null()) && ((((*(ctl)).ops).update_bitmask).is_some())) {
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*(hw_intf)).idx, ((1 as i32)) != 0);
    }
    return ((1 as i32)) != 0;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_vhm_trusted_vm_prepare(mut drm_enc: *mut drm_encoder, mut vm_req: u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut cmd_bit_mask: u64 = (0 as u64);
    let mut enable: bool = false;
    let mut rc: i32 = 0 as i32;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_vhm_trusted_vm_prepare\0".as_ptr()) as *const u8), (204 as i32)) };
        return;
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if sde_in_trusted_vm(((sde_kms) as *const sde_kms)) {
        return;
    }
    if (!((((((sde_encoder_is_built_in_display(drm_enc)) as i32)) != 0) && ((((sde_encoder_is_psr_supported(drm_enc)) as i32)) != 0)))) {
        return;
    }
    enable = ((if ((vm_req) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    if (((*(sde_enc)).rc_state) != ((((4 as i32)) as u32))) {
        sde_encoder_trusted_vm_release(sde_enc);
    }
    if ((((((*((*(sde_enc)).cur_master)).sde_vrr_cfg).min_sr_state) as i32)) == ((0 as i32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_vhm_trusted_vm_prepare\0".as_ptr()) as *const u8), (221 as i32), ((-1i128) as i32), ((((*((*(sde_enc)).cur_master)).sde_vrr_cfg).min_sr_state) as i32), (3235823343 as u32));
        return;
    }
    if enable {
        { let __old = cmd_bit_mask; let __nv = (__old | ((68719476736 as u64))); cmd_bit_mask = __nv; __nv };
    } else {
        { let __old = cmd_bit_mask; let __nv = (__old | ((137438953472 as u64))); cmd_bit_mask = __nv; __nv };
    }
    rc = sde_connector_update_cmd((*((*(sde_enc)).cur_master)).connector, cmd_bit_mask, ((1 as i32)) != 0);
    if (rc) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_vhm_trusted_vm_prepare\0".as_ptr()) as *const u8), (233 as i32), ((-1i128) as i32), ((cmd_bit_mask) >> (((32 as i32)) as u32)), cmd_bit_mask, ((enable) as i32), (60333 as i32), (3235823343 as u32));
    }
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_uidle_enable(mut drm_enc: *mut drm_encoder, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((((((!(phys).is_null()) && (!((*(phys)).hw_ctl).is_null()))) && ((((*((*(phys)).hw_ctl)).ops).uidle_enable).is_some()))) && ((((*(phys)).split_role) != ((((3 as i32)) as u32))))) {
                if enable {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_uidle_enable\0".as_ptr()) as *const u8), (248 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (3235823343 as u32));
                }
                ((((*((*(phys)).hw_ctl)).ops).uidle_enable).unwrap_unchecked())((*(phys)).hw_ctl, enable);
            }
        }
    }
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_programmed_fetch_time(mut drm_enc: *mut drm_encoder) -> u32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut is_vid: bool = false;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_programmed_fetch_time\0".as_ptr()) as *const u8), (263 as i32)) };
        return (!((0 as u32)));
    }
    phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    is_vid = sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32));
    return (if (((is_vid) as i32)) != 0 { (*(phys)).pf_time_in_us } else { (0 as u32) });
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_event_timestamp_adjust(mut drm_enc_id: u32, mut event_fps: u32, mut event_timestamp_hw: u64) -> i64 {
    let mut cur_timestamp_hw: u64 = 0 as u64;
    let mut hw_diff: u64 = 0 as u64;
    let mut hw_diff_ns: u64 = 0 as u64;
    let mut event_period_ns: u64 = 0 as u64;
    let mut event_timestamp_sw: i64 = 0 as i64;
    let mut cur_time_sw: i64 = 0 as i64;
    cur_timestamp_hw = ((arch_timer_read_counter).unwrap_unchecked())();
    cur_time_sw = ((ktime_get_ns()) as i64);
    if ((cur_timestamp_hw) < (event_timestamp_hw)) {
        hw_diff = (((((((72057594037927935 as i64)) as u64)).wrapping_sub(event_timestamp_hw))).wrapping_add(cur_timestamp_hw));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_event_timestamp_adjust\0".as_ptr()) as *const u8), (286 as i32), ((-1i128) as i32), drm_enc_id, ((event_timestamp_hw) >> (((32 as i32)) as u32)), event_timestamp_hw, ((cur_timestamp_hw) >> (((32 as i32)) as u32)), cur_timestamp_hw, hw_diff, event_fps, (13107 as i32), (3235823343 as u32));
    } else {
        hw_diff = ((cur_timestamp_hw).wrapping_sub(event_timestamp_hw));
    }
    hw_diff_ns = { let __a: u64 = ((((((((hw_diff).wrapping_mul((((1000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)))).wrapping_add((((192 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((192 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    event_period_ns = (({ let __a: u32 = (((((((1000000000 as i32)) as u32)).wrapping_add(event_fps))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = event_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    if ((hw_diff_ns) > (event_period_ns)) {
        event_timestamp_sw = (0 as i64);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_event_timestamp_adjust\0".as_ptr()) as *const u8), (299 as i32), ((-1i128) as i32), drm_enc_id, ((event_timestamp_hw) >> (((32 as i32)) as u32)), event_timestamp_hw, ((cur_timestamp_hw) >> (((32 as i32)) as u32)), cur_timestamp_hw, ktime_to_us(((hw_diff_ns) as i64)), event_fps, (60333 as i32), (3235823343 as u32));
    } else {
        event_timestamp_sw = ((((((cur_time_sw) as u64)).wrapping_sub(hw_diff_ns))) as i64);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"event_hw_ts:%llu, cur_hw_ts:%llu, hw_diff_ns:%llu\0".as_ptr()) as *const u8), event_timestamp_hw, cur_timestamp_hw, hw_diff_ns);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"event_sw_ts:%llu, cur_sw_ts:%llu, event_fps:%d\n\0".as_ptr()) as *const u8), ktime_to_us(event_timestamp_sw), ktime_to_us(cur_time_sw), event_fps);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_event_timestamp_adjust\0".as_ptr()) as *const u8), (311 as i32), (4 as i32), drm_enc_id, ((hw_diff) >> (((32 as i32)) as u32)), hw_diff, hw_diff_ns, ktime_to_us(event_timestamp_sw), ktime_to_us(cur_time_sw), event_fps, (17476 as i32), (3235823343 as u32));
    return event_timestamp_sw;
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_calc_last_vsync_timestamp(mut drm_enc: *mut drm_encoder) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut vsync_counter: u64 = 0 as u64;
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut features: u64 = 0 as u64;
    let mut fps: u32 = 0 as u32;
    let mut is_cmd: bool = false;
    let mut is_vid: bool = false;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    cur_master = (*(sde_enc)).cur_master;
    fps = sde_encoder_get_fps(drm_enc);
    is_cmd = sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32));
    is_vid = sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32));
    if (((((((((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_intf).is_null()))))) || ((!((fps) != 0))))) || ((!((((*((*(cur_master)).hw_intf)).ops).get_vsync_timestamp).is_some()))))) || ((((!(is_cmd))) && ((!(is_vid)))))) {
        return (0 as i64);
    }
    features = (*((*((*(cur_master)).hw_intf)).cap)).features;
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((10 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((((*((*(cur_master)).hw_intf)).ops).get_status).is_some())) {
        ((((*((*(cur_master)).hw_intf)).ops).get_status).unwrap_unchecked())((*(cur_master)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
        if (intf_status).is_prog_fetch_en {
            return (0 as i64);
        }
    }
    vsync_counter = ((((*((*(cur_master)).hw_intf)).ops).get_vsync_timestamp).unwrap_unchecked())((*(cur_master)).hw_intf, is_vid);
    return sde_encoder_event_timestamp_adjust((if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fps, vsync_counter);
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_calc_last_empulse_timestamp(mut drm_enc: *mut drm_encoder) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut em_timestamp_hw: u64 = 0 as u64;
    let mut empulse_fps: u32 = 0 as u32;
    let mut is_vid: bool = false;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    cur_master = (*(sde_enc)).cur_master;
    info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    empulse_fps = (*(info)).esync_emsync_fps;
    is_vid = sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32));
    if (((((((((((((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_intf).is_null()))))) || ((!((empulse_fps) != 0))))) || ((!((((*((*(cur_master)).hw_intf)).ops).get_esync_timestamp).is_some()))))) || ((!(is_vid))))) || ((!((empulse_fps) != 0))))) || ((((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))))) {
        return (0 as i64);
    }
    em_timestamp_hw = ((((*((*(cur_master)).hw_intf)).ops).get_esync_timestamp).unwrap_unchecked())((*(cur_master)).hw_intf);
    return sde_encoder_event_timestamp_adjust((if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), empulse_fps, em_timestamp_hw);
}

// source line 377
unsafe extern "C" fn _sde_encoder_control_fal10_veto(mut drm_enc: *mut drm_encoder, mut veto: bool) {
    let mut clone_mode: bool = false;
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms(drm_enc);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).hw_uidle).is_null()))))) || ((!((((*((*(sde_kms)).hw_uidle)).ops).uidle_fal10_override).is_some())))) {
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return;
    }
    clone_mode = sde_encoder_in_clone_mode(drm_enc);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_control_fal10_veto\0".as_ptr()) as *const u8), (394 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((clone_mode) as i32), ((veto) as i32), (3235823343 as u32));
    if (((((clone_mode) as i32)) != 0) && ((((veto) as i32)) != 0)) {
        ((((*((*(sde_kms)).hw_uidle)).ops).uidle_fal10_override).unwrap_unchecked())((*(sde_kms)).hw_uidle, veto);
        (*(sde_enc)).fal10_veto_override = ((1 as i32)) != 0;
    } else {
        if ((((((*(sde_enc)).fal10_veto_override) as i32)) != 0) && ((!(veto)))) {
            ((((*((*(sde_kms)).hw_uidle)).ops).uidle_fal10_override).unwrap_unchecked())((*(sde_kms)).hw_uidle, veto);
            (*(sde_enc)).fal10_veto_override = ((0 as i32)) != 0;
        }
    }
}

// source line 405
unsafe extern "C" fn _sde_encoder_pm_qos_add_request(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut cpu_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cpu_mask: *mut cpumask = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cpumask);
    let mut cpu: i32 = (0 as i32);
    let mut cpu_dma_latency: u32 = 0 as u32;
    r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!((*(sde_kms)).catalog).is_null()))) || ((!((((*((*(sde_kms)).catalog)).perf).cpu_mask) != 0)))) {
        return;
    }
    cpu_dma_latency = ((*((*(sde_kms)).catalog)).perf).cpu_dma_latency;
    cpumask_clear((((&raw mut (*(sde_enc)).valid_cpu_mask)) as *mut cpumask));
    if ((((*(sde_enc)).mode_info).frame_rate) > ((((60 as i32)) as u32))) {
        cpu_mask = (((((((&raw mut ((*((*(sde_kms)).catalog)).perf).cpu_mask_perf)) as *mut u64)) as *mut core::ffi::c_void)) as *mut cpumask);
    }
    if (((!(!(cpu_mask).is_null()))) && ((((sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32))) as i32)) != 0)) {
        cpu_mask = (((((((&raw mut ((*((*(sde_kms)).catalog)).perf).cpu_mask)) as *mut u64)) as *mut core::ffi::c_void)) as *mut cpumask);
    }
    if (!(!(cpu_mask).is_null())) {
        return;
    }
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*(cpu_mask)).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_dev = get_cpu_device(((cpu) as u32));
            if (!(!(cpu_dev).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: failed to get cpu%d device\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_pm_qos_add_request\0".as_ptr()) as *const u8), (438 as i32), ((b"_sde_encoder_pm_qos_add_request\0".as_ptr()) as *const u8), cpu) };
                return;
            }
            cpumask_set_cpu(((cpu) as u32), (((&raw mut (*(sde_enc)).valid_cpu_mask)) as *mut cpumask));
            dev_pm_qos_add_request(cpu_dev, (((((((&raw mut (*(sde_enc)).pm_qos_cpu_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request), (((1 as i32)) as u32), ((cpu_dma_latency) as i32));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_pm_qos_add_request\0".as_ptr()) as *const u8), (445 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), cpu_dma_latency, cpu, (3235823343 as u32));
        }
    }
}

// source line 449
unsafe extern "C" fn _sde_encoder_pm_qos_remove_request(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut cpu_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut cpu: i32 = (0 as i32);
    {
        cpu = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
            if !({ { let __v: i32 = ((find_next_bit((((((&raw mut (*((((&raw mut (*(sde_enc)).valid_cpu_mask)) as *mut cpumask))).bits)) as *mut u64)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            cpu_dev = get_cpu_device(((cpu) as u32));
            if (!(!(cpu_dev).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: failed to get cpu%d device\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_pm_qos_remove_request\0".as_ptr()) as *const u8), (459 as i32), ((b"_sde_encoder_pm_qos_remove_request\0".as_ptr()) as *const u8), cpu) };
                continue '__kf_loop_1;
            }
            dev_pm_qos_remove_request((((((((&raw mut (*(sde_enc)).pm_qos_cpu_req)) as *mut dev_pm_qos_request)).wrapping_offset((cpu) as isize))) as *mut dev_pm_qos_request));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_pm_qos_remove_request\0".as_ptr()) as *const u8), (463 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), cpu, (3235823343 as u32));
        }
    }
    cpumask_clear((((&raw mut (*(sde_enc)).valid_cpu_mask)) as *mut cpumask));
}

// source line 468
unsafe extern "C" fn _sde_encoder_is_autorefresh_enabled(mut sde_enc: *mut sde_encoder_virt) -> bool {
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    if (((!(!((*(sde_enc)).cur_master).is_null()))) || ((!((((((*(sde_enc)).disp_info).capabilities) & ((((2 as i32)) as u32)))) != 0)))) {
        return ((0 as i32)) != 0;
    }
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    if (((!(!(drm_conn).is_null()))) || ((!(!((*(drm_conn)).state).is_null())))) {
        return ((0 as i32)) != 0;
    }
    return ((if ((if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((31 as i32)) as isize))).value } else { (0 as u64) })) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 486
unsafe extern "C" fn _sde_encoder_is_autorefresh_status_busy(mut sde_enc: *mut sde_encoder_virt) -> bool {
    if (((((!(!((*(sde_enc)).cur_master).is_null()))) || ((!(!((*((*(sde_enc)).cur_master)).hw_intf).is_null()))))) || ((!((((*((*((*(sde_enc)).cur_master)).hw_intf)).ops).get_autorefresh_status).is_some())))) {
        return ((0 as i32)) != 0;
    }
    return (((((*((*((*(sde_enc)).cur_master)).hw_intf)).ops).get_autorefresh_status).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_intf)) != 0;
}

// source line 496
unsafe extern "C" fn sde_configure_qdss(mut sde_enc: *mut sde_encoder_virt, mut hw_qdss: *mut sde_hw_qdss, mut phys: *mut sde_encoder_phys, mut enable: bool) {
    if (((((*(sde_enc)).qdss_status) as i32)) == (((enable) as i32))) {
        return;
    }
    (*(sde_enc)).qdss_status = enable;
    ((((*((*(phys)).hw_mdptop)).ops).set_mdp_hw_events).unwrap_unchecked())((*(phys)).hw_mdptop, (*(sde_enc)).qdss_status);
    ((((*(hw_qdss)).ops).enable_qdss_events).unwrap_unchecked())(hw_qdss, (*(sde_enc)).qdss_status);
}

// source line 510
unsafe extern "C" fn _sde_encoder_wait_timeout(mut drm_id: i32, mut hw_id: i32, mut timeout_ms: i64, mut info: *mut sde_encoder_wait_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut wait_time_jiffies: i64 = 0 as i64;
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut curr_atomic_cnt: u32 = 0 as u32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                wait_time_jiffies = ((msecs_to_jiffies(((timeout_ms) as u32))) as i64);
                exp_ktime = ktime_add_ms(ktime_get(), ((timeout_ms) as u64));
                curr_atomic_cnt = ((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32);
                '__kf_loop_1: loop {
                    '__kf_dw_1: {
                        rc = (({ let mut __ret: i64 = wait_time_jiffies;
{
    {
    }
}
if (!(({ let mut __cond: bool = ((((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32)) == ((*(info)).count_check));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = wait_time_jiffies;
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((*(info)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = ((((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32)) == ((*(info)).count_check));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32)) == ((*(info)).count_check));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((*(info)).wq) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                        cur_ktime = ktime_get();
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_wait_timeout\0".as_ptr()) as *const u8), (527 as i32), ((-1i128) as i32), drm_id, hw_id, rc, ktime_to_ms(cur_ktime), timeout_ms, atomic_read((((*(info)).atomic_cnt) as *const atomic_t)), (*(info)).count_check, (3235823343 as u32));
                        if ((((((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32)) < ((*(info)).count_check))) && ((((*(info)).count_check) < (curr_atomic_cnt)))) {
                            rc = (1 as i32);
                            break '__kf_loop_1;
                        }
                    }
                    if !(((((((((atomic_read((((*(info)).atomic_cnt) as *const atomic_t))) as u32)) != ((*(info)).count_check))) && (((rc) == ((0 as i32)))))) && (((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) > ((0 as i32)))))) { break '__kf_loop_1; }
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 544
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_hw_fence_extended_wait(mut phys_enc: *mut sde_encoder_phys, mut ctl: *mut sde_hw_ctl, mut wait_info: *mut sde_encoder_wait_info, mut wait_type: i32) -> i32 {
    let mut ret: i32 = ((110 as i32)).wrapping_neg();
    let mut standard_kickoff_timeout_ms: i64 = (*(wait_info)).timeout_ms;
    let mut timeout_iters: i32 = (10 as i32);
    (*(wait_info)).timeout_ms = (((1000 as i32)) as i64);
    '__kf_loop_1: while ((((ret) == (((110 as i32)).wrapping_neg()))) && (({ let __old = timeout_iters; let __nv = (__old).wrapping_sub(1); timeout_iters = __nv; __old }) != 0)) {
        ret = sde_encoder_helper_wait_for_irq(phys_enc, ((wait_type) as u32), wait_info);
        if ((ret) == (((110 as i32)).wrapping_neg())) {
            if (!(sde_crtc_is_fence_signaled((*((*(phys_enc)).parent)).crtc))) {
                continue '__kf_loop_1;
            }
            if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).hw_fence_trigger_sw_override).is_some())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_hw_fence_extended_wait\0".as_ptr()) as *const u8), (562 as i32)) };
                break '__kf_loop_1;
            }
            (*(wait_info)).timeout_ms = standard_kickoff_timeout_ms;
            ret = sde_encoder_helper_wait_for_irq(phys_enc, ((wait_type) as u32), wait_info);
            if ((ret) == (((110 as i32)).wrapping_neg())) {
                sde_encoder_helper_hw_fence_sw_override(phys_enc, ctl);
                ret = sde_encoder_helper_wait_for_irq(phys_enc, ((wait_type) as u32), wait_info);
            }
            break '__kf_loop_1;
        }
    }
    (*(wait_info)).timeout_ms = standard_kickoff_timeout_ms;
    return ret;
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_primary_display(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((!(sde_enc).is_null()) && (((((*(sde_enc)).disp_info).display_type) == ((((1 as i32)) as u32)))));
}

// source line 602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_built_in_display(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).display_type) == ((((1 as i32)) as u32)))) || (((((*(sde_enc)).disp_info).display_type) == ((((2 as i32)) as u32)))))));
}

// source line 611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_dsi_display(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((!(sde_enc).is_null()) && (((((*(sde_enc)).disp_info).intf_type) == ((16 as i32)))));
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_in_cont_splash(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((((((!(sde_enc).is_null()) && (!((*(sde_enc)).cur_master).is_null()))) && (((((*((*(sde_enc)).cur_master)).cont_splash_enabled) as i32)) != 0))) as i32);
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_psr_supported(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((!(sde_enc).is_null()) && (((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0));
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_report_irq_timeout(mut phys_enc: *mut sde_encoder_phys, mut intr_idx: u32) {
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_report_irq_timeout\0".as_ptr()) as *const u8), (641 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), intr_idx, (3235823343 as u32));
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp%d irq %d timeout\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_report_irq_timeout\0".as_ptr()) as *const u8), (642 as i32), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx) };
    if (((*(phys_enc)).parent_ops).handle_frame_done).is_some() {
        ((((*(phys_enc)).parent_ops).handle_frame_done).unwrap_unchecked())((*(phys_enc)).parent, phys_enc, (((2 as u64)) as u32));
    }
}

// source line 650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_wait_for_irq(mut phys_enc: *mut sde_encoder_phys, mut intr_idx: u32, mut wait_info: *mut sde_encoder_wait_info) -> i32 {
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut irq_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null()))))) || ((!(!(wait_info).is_null()))))) || (((intr_idx) >= ((((23 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (659 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset((intr_idx) as isize))) as *mut sde_encoder_irq);
    if (((*(phys_enc)).enable_state) == ((((1 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp%d encoder is disabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (668 as i32), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (670 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, intr_idx, (60333 as i32), (3235823343 as u32));
        return ((11 as i32)).wrapping_neg();
    }
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d irq %s hw %d disabled, skip wait\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name, (*(irq)).hw_idx);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (678 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (3235823343 as u32));
        return (0 as i32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d pending_cnt %d\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (686 as i32), (4 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)), (4369 as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ret = _sde_encoder_wait_timeout((((if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) as i32), (*(irq)).hw_idx, { let __a: i64 = (*(wait_info)).timeout_ms; let __b: i64 = (((2 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, wait_info);
            if (ret) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if ((ret) <= ((0 as i32))) {
        irq_status = sde_core_irq_read((*(phys_enc)).sde_kms, (*(irq)).irq_idx, ((1 as i32)) != 0);
        if (irq_status) != 0 {
            let mut flags: u64 = 0 as u64;
            let mut flush_register: u32 = sde_encoder_helper_get_ctl_flush(phys_enc);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (715 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)), (13107 as i32), (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d done but irq %d not triggered\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).irq_idx);
                } else {
                    (0 as i32);
                }
            }
            {
                {
                    (1 as i32);
                    flags = arch_local_irq_save();
                }
            }
            ((((*(irq)).cb).func).unwrap_unchecked())(((phys_enc) as *mut core::ffi::c_void), (*(irq)).irq_idx);
            {
                {
                    (1 as i32);
                    {
                    }
                    arch_local_irq_restore(flags);
                }
            }
            ret = (if (flush_register) != 0 { ((110 as i32)).wrapping_neg() } else { (0 as i32) });
        } else {
            ret = ((110 as i32)).wrapping_neg();
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (727 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)), irq_status, (60333 as i32), (3235823343 as u32));
        }
    } else {
        ret = (0 as i32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (733 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)), (17476 as i32), (3235823343 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_wait_for_irq\0".as_ptr()) as *const u8), (738 as i32), (4 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, ret, (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((*(wait_info)).atomic_cnt) as *const atomic_t)), (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 743
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_register_irq(mut phys_enc: *mut sde_encoder_phys, mut intr_idx: u32) -> i32 {
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut ret: i32 = (0 as i32);
    if (((!(!(phys_enc).is_null()))) || (((intr_idx) >= ((((23 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (750 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset((intr_idx) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) >= ((0 as i32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d skipping already registered irq %s type %d\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name, (*(irq)).intr_type);
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    (*(irq)).irq_idx = sde_core_irq_idx_lookup((*(phys_enc)).sde_kms, (*(irq)).intr_type, (((*(irq)).hw_idx) as u32));
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp%d failed to lookup IRQ index for %s type:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (767 as i32), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name, (*(irq)).intr_type) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = sde_core_irq_register_callback((*(phys_enc)).sde_kms, (*(irq)).irq_idx, (((&raw mut (*(irq)).cb)) as *mut sde_irq_callback));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp%d failed to register IRQ callback for %s\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (776 as i32), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name) };
        (*(irq)).irq_idx = ((22 as i32)).wrapping_neg();
        return ret;
    }
    ret = sde_core_irq_enable((*(phys_enc)).sde_kms, (((&raw mut (*(irq)).irq_idx)) as *mut i32), (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf%d pp%d enable IRQ for intr:%s failed, irq_idx %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (785 as i32), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name, (*(irq)).irq_idx) };
        sde_core_irq_unregister_callback((*(phys_enc)).sde_kms, (*(irq)).irq_idx, (((&raw mut (*(irq)).cb)) as *mut sde_irq_callback));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (791 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (60333 as i32), (3235823343 as u32));
        (*(irq)).irq_idx = ((22 as i32)).wrapping_neg();
        return ret;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_register_irq\0".as_ptr()) as *const u8), (796 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d registered irq %s idx: %d\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).name, (*(irq)).irq_idx);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_unregister_irq(mut phys_enc: *mut sde_encoder_phys, mut intr_idx: u32) -> i32 {
    let mut irq: *mut sde_encoder_irq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_irq);
    let mut ret: i32 = 0 as i32;
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (810 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    irq = (((((((&raw mut (*(phys_enc)).irq)) as *mut sde_encoder_irq)).wrapping_offset((intr_idx) as isize))) as *mut sde_encoder_irq);
    if (((*(irq)).irq_idx) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]extra unregister irq, enc%d intr_idx:0x%x hw_idx:0x%x irq_idx:0x%x\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (820 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (822 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (60333 as i32), (3235823343 as u32));
        return (0 as i32);
    }
    ret = sde_core_irq_disable((*(phys_enc)).sde_kms, (((&raw mut (*(irq)).irq_idx)) as *mut i32), (((1 as i32)) as u32));
    if (ret) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (829 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, ret, (60333 as i32), (3235823343 as u32));
    }
    ret = sde_core_irq_unregister_callback((*(phys_enc)).sde_kms, (*(irq)).irq_idx, (((&raw mut (*(irq)).cb)) as *mut sde_irq_callback));
    if (ret) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (835 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, ret, (60333 as i32), (3235823343 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_unregister_irq\0".as_ptr()) as *const u8), (837 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intr_idx, (*(irq)).hw_idx, (*(irq)).irq_idx, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf%d pp%d unregistered %d\n\0".as_ptr()) as *const u8), (if !(phys_enc).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (((*(phys_enc)).intf_idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(phys_enc).is_null() { (if !((*(phys_enc)).hw_pp).is_null() { (((*((*(phys_enc)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))) } else { ((((1 as i32)).wrapping_neg()) as u32) }) } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(irq)).irq_idx);
        } else {
            (0 as i32);
        }
    }
    (*(irq)).irq_idx = ((22 as i32)).wrapping_neg();
    return (0 as i32);
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_hw_resources(mut drm_enc: *mut drm_encoder, mut hw_res: *mut sde_encoder_hw_resources, mut conn_state: *mut drm_connector_state) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    if (((((((!(!(hw_res).is_null()))) || ((!(!(drm_enc).is_null()))))) || ((!(!(conn_state).is_null()))))) || ((!(!((*(hw_res)).comp_info).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]rc %d, drm_enc %d, res %d, state %d, comp-info %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_hw_resources\0".as_ptr()) as *const u8), (855 as i32), ((22 as i32)).wrapping_neg(), (((!(!(drm_enc).is_null()))) as i32), (((!(!(hw_res).is_null()))) as i32), (((!(!(conn_state).is_null()))) as i32), (if !(hw_res).is_null() { (((!(!((*(hw_res)).comp_info).is_null()))) as i32) } else { (0 as i32) })) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    (*(hw_res)).display_num_of_h_tiles = (*(sde_enc)).display_num_of_h_tiles;
    (*(hw_res)).display_type = ((*(sde_enc)).disp_info).display_type;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).get_hw_resources).is_some())) {
                ((((*(phys)).ops).get_hw_resources).unwrap_unchecked())(phys, hw_res, conn_state);
            }
        }
    }
    ret = sde_connector_state_get_topology(conn_state, (((&raw mut (*(hw_res)).topology)) as *mut msm_display_topology));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get topology ret %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_hw_resources\0".as_ptr()) as *const u8), (880 as i32), ret) };
    }
    ret = sde_connector_state_get_compression_info(conn_state, (*(hw_res)).comp_info);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get compression info ret %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_hw_resources\0".as_ptr()) as *const u8), (885 as i32), ret) };
    }
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_destroy(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = (0 as i32);
    let mut num_encs: u32 = 0 as u32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_destroy\0".as_ptr()) as *const u8), (895 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    num_encs = (*(sde_enc)).num_phys_encs;
    mutex_lock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    sde_rsc_client_destroy((*(sde_enc)).rsc_client);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).destroy).is_some())) {
                ((((*(phys)).ops).destroy).unwrap_unchecked())(phys);
                { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
                (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
            }
            phys = (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).destroy).is_some())) {
                ((((*(phys)).ops).destroy).unwrap_unchecked())(phys);
                { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
                (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
            }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).destroy).is_some())) {
                ((((*(phys)).ops).destroy).unwrap_unchecked())(phys);
                { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv };
                (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
            }
        }
    }
    if ((*(sde_enc)).num_phys_encs) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d expected 0 num_phys_encs not %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_destroy\0".as_ptr()) as *const u8), (935 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_enc)).num_phys_encs) };
    }
    (*(sde_enc)).num_phys_encs = (0 as u32);
    mutex_unlock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    drm_encoder_cleanup(drm_enc);
    mutex_destroy((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    kfree((((*(sde_enc)).input_handler) as *const core::ffi::c_void));
    (*(sde_enc)).input_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handler);
    kfree(((sde_enc) as *const core::ffi::c_void));
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_update_intf_cfg(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut intf_cfg: *mut sde_hw_intf_cfg_v1 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf_cfg_v1);
    let mut mode_3d: u32 = 0 as u32;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_pp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args, encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_update_intf_cfg\0".as_ptr()) as *const u8), (956 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    intf_cfg = (((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d intf_cfg updated for %d at idx %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys_enc)).intf_idx, (*(intf_cfg)).intf_count);
        } else {
            (0 as i32);
        }
    }
    if (((*(intf_cfg)).intf_count) >= ((((2 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid inf_count %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_update_intf_cfg\0".as_ptr()) as *const u8), (971 as i32), (*(intf_cfg)).intf_count) };
        return;
    }
    (*((((&raw mut (*(intf_cfg)).intf)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(intf_cfg)).intf_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*(phys_enc)).intf_idx;
    if ((phys_enc) == ((*(sde_enc)).cur_master)) {
        if (((*((*(sde_enc)).cur_master)).intf_mode) == ((((1 as i32)) as u32))) {
            (*(intf_cfg)).intf_mode_sel = (((1 as i32)) as u32);
        } else {
            (*(intf_cfg)).intf_mode_sel = (0 as u32);
        }
    }
    if (((((sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc)) as i32)) != 0) || ((((sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc)) as i32)) != 0)) {
        (*(intf_cfg)).intf_master = (*((*(phys_enc)).hw_intf)).idx;
    }
    if (((*((*(phys_enc)).hw_intf)).ops).bind_pingpong_blk).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).bind_pingpong_blk).unwrap_unchecked())((*(phys_enc)).hw_intf, ((1 as i32)) != 0, (*((*(phys_enc)).hw_pp)).idx);
    }
    mode_3d = sde_encoder_helper_get_3d_blend_mode(phys_enc);
    if (((((mode_3d) != 0) && (!((*((*(phys_enc)).hw_pp)).merge_3d).is_null()))) && ((((*(intf_cfg)).merge_3d_count) < ((((2 as i32)) as u32))))) {
        (*((((&raw mut (*(intf_cfg)).merge_3d)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut (*(intf_cfg)).merge_3d_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx;
    }
    if (((*((*(phys_enc)).hw_pp)).ops).setup_3d_mode).is_some() {
        ((((*((*(phys_enc)).hw_pp)).ops).setup_3d_mode).unwrap_unchecked())((*(phys_enc)).hw_pp, mode_3d);
    }
}

// source line 1012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_split_config(mut phys_enc: *mut sde_encoder_phys, mut interface: u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cfg: *mut split_pipe_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut split_pipe_cfg);
    let mut hw_mdptop: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut topology: u32 = 0 as u32;
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).hw_mdptop).is_null()))))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_split_config\0".as_ptr()) as *const u8), (1023 as i32), (((!(!(phys_enc).is_null()))) as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    hw_mdptop = (*(phys_enc)).hw_mdptop;
    disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    cfg = (((&raw mut (*((*(phys_enc)).hw_intf)).cfg)) as *mut split_pipe_cfg);
    memset(((cfg) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (((*(disp_info)).intf_type) != ((16 as i32))) {
        return;
    }
    if ((((*(disp_info)).capabilities) & ((((64 as i32)) as u32)))) != 0 {
        (*(cfg)).split_link_en = ((1 as i32)) != 0;
    }
    if (((((*(phys_enc)).split_role) == ((0 as u32)))) || ((((sde_encoder_master_in_solo_mode(phys_enc)) as i32)) != 0)) {
        if (((*(hw_mdptop)).ops).setup_split_pipe).is_some() {
            ((((*(hw_mdptop)).ops).setup_split_pipe).unwrap_unchecked())(hw_mdptop, cfg);
        }
        if (((*(hw_mdptop)).ops).setup_pp_split).is_some() {
            ((((*(hw_mdptop)).ops).setup_pp_split).unwrap_unchecked())(hw_mdptop, cfg);
        }
        return;
    }
    (*(cfg)).en = ((1 as i32)) != 0;
    (*(cfg)).mode = (*(phys_enc)).intf_mode;
    (*(cfg)).intf = interface;
    if ((((((((*(cfg)).en) as i32)) != 0) && ((((*(phys_enc)).ops).needs_single_flush).is_some()))) && ((((((((*(phys_enc)).ops).needs_single_flush).unwrap_unchecked())(phys_enc)) as i32)) != 0)) {
        (*(cfg)).split_flush_en = ((1 as i32)) != 0;
    }
    topology = ((sde_connector_get_topology_name((*(phys_enc)).connector)) as u32);
    if ((topology) == ((((10 as i32)) as u32))) {
        (*(cfg)).pp_split_slave = (*(cfg)).intf;
    } else {
        (*(cfg)).pp_split_slave = (((13 as i32)) as u32);
    }
    if (((((sde_encoder_phys_has_role_master_dpu_master_intf(phys_enc)) as i32)) != 0) || ((((sde_encoder_phys_has_role_slave_dpu_master_intf(phys_enc)) as i32)) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d enable %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(cfg)).en) as i32));
            } else {
                (0 as i32);
            }
        }
        if (((*(hw_mdptop)).ops).setup_split_pipe).is_some() {
            ((((*(hw_mdptop)).ops).setup_split_pipe).unwrap_unchecked())(hw_mdptop, cfg);
        }
    } else {
        if !((*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((0 as i32)) as isize))).is_null() {
            (*(cfg)).pp_split_index = (((*((*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset(((0 as i32)) as isize)))).idx).wrapping_sub((((1 as i32)) as u32)));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d master using pp%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).pp_split_index);
                } else {
                    (0 as i32);
                }
            }
            if (((*(hw_mdptop)).ops).setup_pp_split).is_some() {
                ((((*(hw_mdptop)).ops).setup_pp_split).unwrap_unchecked())(hw_mdptop, cfg);
            }
        }
    }
}

// source line 1089
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_self_refresh_completed(mut sde_enc: *mut sde_encoder_virt) -> bool {
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        return ((0 as i32)) != 0;
    }
    return ((((((*((*(sde_enc)).cur_master)).sde_vrr_cfg).min_sr_state) as i32)) == ((0 as i32)));
}

// source line 1097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_in_clone_mode(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = (0 as i32);
    if (!(!(drm_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && (((((*(phys)).in_clone_mode) as i32)) != 0)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_is_cwb_disabling(mut drm_enc: *mut drm_encoder, mut crtc: *mut drm_crtc) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((((((*(sde_enc)).disp_info).intf_type) != ((15 as i32)))) || ((((*(sde_enc)).crtc) != (crtc)))) {
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if sde_encoder_phys_is_cwb_disabling(phys, crtc) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_set_clone_mode(mut drm_enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = (0 as i32);
    if (((!(!(drm_enc).is_null()))) || ((!(!(crtc_state).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid params\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if ((((((*(sde_enc)).disp_info).intf_type) != ((15 as i32)))) || ((!(((((*(sde_crtc_state)).cwb_enc_mask) & (drm_encoder_mask(((drm_enc) as *const drm_encoder))))) != 0)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if !(phys).is_null() {
                (*(phys)).in_clone_mode = ((1 as i32)) != 0;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc:%d phys state:%d\n\0".as_ptr()) as *const u8), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(phys)).enable_state);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    (*(sde_crtc_state)).cached_cwb_enc_mask = (*(sde_crtc_state)).cwb_enc_mask;
    (*(sde_crtc_state)).cwb_enc_mask = (0 as u32);
}

// source line 1174
unsafe extern "C" fn _sde_encoder_atomic_check_phys_enc(mut sde_enc: *mut sde_encoder_virt, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut mode: *const drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_display_mode);
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    adj_mode = (((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).atomic_check).is_some())) {
                ret = ((((*(phys)).ops).atomic_check).unwrap_unchecked())(phys, crtc_state, conn_state);
            } else {
                if ((!(phys).is_null()) && ((((*(phys)).ops).mode_fixup).is_some())) {
                    if (!(((((*(phys)).ops).mode_fixup).unwrap_unchecked())(phys, mode, adj_mode))) {
                        ret = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d mode unsupported, phys idx %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_phys_enc\0".as_ptr()) as *const u8), (1199 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i) };
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 1207
unsafe extern "C" fn _sde_encoder_atomic_check_pu_roi(mut sde_enc: *mut sde_encoder_virt, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut sde_conn_state: *mut sde_connector_state, mut sde_crtc_state: *mut sde_crtc_state) -> i32 {
    let mut mode: *mut drm_display_mode = (((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode);
    let mut ret: i32 = (0 as i32);
    if (((((drm_crtc_state::__bf_get_mode_changed(((crtc_state) as *const drm_crtc_state))) as i32)) != 0) || ((((drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))) as i32)) != 0)) {
        let mut mode_roi: sde_rect = core::mem::zeroed::<sde_rect>();
        let mut roi: sde_rect = core::mem::zeroed::<sde_rect>();
        let mut width: u32 = 0 as u32;
        let mut height: u32 = 0 as u32;
        sde_crtc_get_resolution((*(crtc_state)).crtc, crtc_state, mode, (((&raw mut (width))) as *mut u32), (((&raw mut (height))) as *mut u32));
        (mode_roi).x = (0 as u16);
        (mode_roi).y = (0 as u16);
        (mode_roi).w = ((width) as u16);
        (mode_roi).h = ((height) as u16);
        if (((*(sde_conn_state)).rois).num_rects) != 0 {
            sde_kms_rect_merge_rectangles((((((&raw mut (*(sde_conn_state)).rois)) as *mut msm_roi_list)) as *const msm_roi_list), (((&raw mut (roi))) as *mut sde_rect));
            if (!(sde_kms_rect_is_equal((((&raw mut (mode_roi))) as *mut sde_rect), (((&raw mut (roi))) as *mut sde_rect)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d roi (%d,%d,%d,%d) on connector invalid during modeset\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_pu_roi\0".as_ptr()) as *const u8), (1229 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((roi).x) as i32), (((roi).y) as i32), (((roi).w) as i32), (((roi).h) as i32)) };
                ret = ((22 as i32)).wrapping_neg();
            }
        }
        if (((*(sde_crtc_state)).user_roi_list).num_rects) != 0 {
            sde_kms_rect_merge_rectangles((((((&raw mut (*(sde_crtc_state)).user_roi_list)) as *mut msm_roi_list)) as *const msm_roi_list), (((&raw mut (roi))) as *mut sde_rect));
            if (!(sde_kms_rect_is_equal((((&raw mut (mode_roi))) as *mut sde_rect), (((&raw mut (roi))) as *mut sde_rect)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d roi (%d,%d,%d,%d) on crtc invalid during modeset\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_pu_roi\0".as_ptr()) as *const u8), (1239 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((roi).x) as i32), (((roi).y) as i32), (((roi).w) as i32), (((roi).h) as i32)) };
                ret = ((22 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 1248
unsafe extern "C" fn _sde_encoder_atomic_check_reserve(mut drm_enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state, mut sde_enc: *mut sde_encoder_virt, mut sde_kms: *mut sde_kms, mut sde_conn: *mut sde_connector, mut sde_conn_state: *mut sde_connector_state) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut adj_mode: *mut drm_display_mode = (((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode);
    let mut sub_mode: msm_sub_mode = core::mem::zeroed::<msm_sub_mode>();
    if ((!(sde_conn).is_null()) && ((((msm_atomic_needs_modeset(crtc_state, conn_state)) as i32)) != 0)) {
        let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
        (sub_mode).dsc_mode = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((43 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        (sub_mode).pixel_format_mode = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((47 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        ret = sde_connector_get_mode_info((((&raw mut (*(sde_conn)).base)) as *mut drm_connector), ((adj_mode) as *const drm_display_mode), (((&raw mut (sub_mode))) as *mut msm_sub_mode), (((&raw mut (*(sde_conn_state)).mode_info)) as *mut msm_mode_info));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to get mode info, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_reserve\0".as_ptr()) as *const u8), (1270 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return ret;
        }
        if ((((((*(sde_conn_state)).mode_info).comp_info).comp_type) != 0) && ((((((*(sde_conn_state)).mode_info).comp_info).comp_ratio) >= ((((500 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid compression ratio: %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_reserve\0".as_ptr()) as *const u8), (1279 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_conn_state)).mode_info).comp_info).comp_ratio) };
            ret = ((22 as i32)).wrapping_neg();
            return ret;
        }
        ret = sde_rm_reserve((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), drm_enc, crtc_state, conn_state, ((1 as i32)) != 0);
        if (ret) != 0 {
            if ((ret) != (((11 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d RM failed to reserve resources, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_reserve\0".as_ptr()) as *const u8), (1290 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            }
            return ret;
        }
        if (*(crtc_state)).active {
            topology = (((&raw mut ((*(sde_conn_state)).mode_info).topology)) as *mut msm_display_topology);
            ret = sde_rm_update_topology((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), conn_state, topology);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d RM failed to update topology, rc: %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_reserve\0".as_ptr()) as *const u8), (1305 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
                return ret;
            }
        }
        ret = sde_connector_set_blob_data((*(conn_state)).connector, conn_state, (0 as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d connector failed to update info, rc: %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_reserve\0".as_ptr()) as *const u8), (1316 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return ret;
        }
    }
    return ret;
}

// source line 1324
unsafe extern "C" fn _sde_encoder_get_qsync_fps_callback(mut drm_enc: *mut drm_encoder, mut qsync_fps: *mut u32, mut conn_state: *mut drm_connector_state, mut sde_conn: *mut sde_connector) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut rc: i32 = (0 as i32);
    if (!(!(qsync_fps).is_null())) {
        return;
    }
    (*(qsync_fps)) = (0 as u32);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_get_qsync_fps_callback\0".as_ptr()) as *const u8), (1335 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).cur_master).is_null()))) && ((!(!(sde_conn).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid qsync settings %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_get_qsync_fps_callback\0".as_ptr()) as *const u8), (1343 as i32), (((!(!((*(sde_enc)).cur_master).is_null()))) as i32), (((!(!(sde_conn).is_null()))) as i32)) };
        return;
    }
    if (!(!(sde_conn).is_null())) {
        sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    }
    if ((!(sde_conn).is_null()) && ((((*(sde_conn)).ops).get_qsync_min_fps).is_some())) {
        rc = ((((*(sde_conn)).ops).get_qsync_min_fps).unwrap_unchecked())(conn_state);
    }
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid qsync min fps %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_get_qsync_fps_callback\0".as_ptr()) as *const u8), (1354 as i32), rc) };
        return;
    }
    (*(qsync_fps)) = ((rc) as u32);
}

// source line 1361
unsafe extern "C" fn _sde_encoder_avr_step_check(mut sde_conn: *mut sde_connector, mut sde_conn_state: *mut sde_connector_state) -> i32 {
    let mut nom_fps: u32 = ((drm_mode_vrefresh(((((*(sde_conn_state)).msm_mode).base) as *const drm_display_mode))) as u32);
    let mut min_fps: u32 = 0 as u32;
    let mut step_fps: u32 = (0 as u32);
    let mut vtotal: u32 = (((*(((*(sde_conn_state)).msm_mode).base)).vtotal) as u32);
    let mut qsync_mode: u32 = (((if ((!((((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state)).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    let mut avr_step_state: u32 = (((if ((!((((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state)).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((((((*(sde_conn)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(sde_conn)).vrr_caps).video_psr_support) as i32)) != 0)) {
        avr_step_state = (((1 as i32)) as u32);
        qsync_mode = (((1 as i32)) as u32);
    }
    if ((((avr_step_state) != ((((1 as i32)) as u32)))) || ((!((((*(sde_conn)).ops).get_avr_step_fps).is_some())))) {
        return (0 as i32);
    }
    if (((!((qsync_mode) != 0))) && ((avr_step_state) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid config: avr-step enabled without qsync\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_avr_step_check\0".as_ptr()) as *const u8), (1382 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    step_fps = ((((((*(sde_conn)).ops).get_avr_step_fps).unwrap_unchecked())((((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state))) as u32);
    _sde_encoder_get_qsync_fps_callback(((*(sde_conn_state)).base).best_encoder, (((&raw mut (min_fps))) as *mut u32), (((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state), sde_conn);
    if (((((((((((!((min_fps) != 0))) || ((!((nom_fps) != 0))))) || (({ let __a: u32 = step_fps; let __b: u32 = nom_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (({ let __a: u32 = step_fps; let __b: u32 = min_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || (((step_fps) < (nom_fps))))) || (({ let __a: u32 = ((vtotal).wrapping_mul(nom_fps)); let __b: u32 = step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid avr_step rate! nom:%u min:%u step:%u vtotal:%u\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_avr_step_check\0".as_ptr()) as *const u8), (1393 as i32), nom_fps, min_fps, step_fps, vtotal) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1400
unsafe extern "C" fn _sde_encoder_atomic_check_qsync(mut sde_conn: *mut sde_connector, mut sde_conn_state: *mut sde_connector_state) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut qsync_dirty: bool = false;
    let mut has_modeset: bool = false;
    let mut ept: bool = false;
    let mut conn_state: *mut drm_connector_state = (((&raw mut (*(sde_conn_state)).base)) as *mut drm_connector_state);
    let mut qsync_mode: u32 = 0 as u32;
    has_modeset = sde_crtc_atomic_check_has_modeset((*(conn_state)).state, (*(conn_state)).crtc);
    qsync_dirty = msm_property_is_dirty((((&raw mut (*(sde_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(sde_conn_state)).property_state)) as *mut msm_property_state), (((34 as i32)) as u32));
    ept = msm_property_is_dirty((((&raw mut (*(sde_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(sde_conn_state)).property_state)) as *mut msm_property_state), (((38 as i32)) as u32));
    if (((((((has_modeset) as i32)) != 0) && ((((qsync_dirty) as i32)) != 0))) && ((((((msm_is_mode_seamless_poms((((((&raw mut (*(sde_conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dyn_clk((((((&raw mut (*(sde_conn_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))) as i32)) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid qsync update during modeset priv flag:%x\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_atomic_check_qsync\0".as_ptr()) as *const u8), (1418 as i32), ((*(sde_conn_state)).msm_mode).private_flags) };
        return ((22 as i32)).wrapping_neg();
    }
    qsync_mode = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((((((((*(sde_conn)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(sde_conn)).vrr_caps).video_psr_support) as i32)) != 0))) && (((qsync_mode) != ((((1 as i32)) as u32))))) {
        qsync_dirty = ((1 as i32)) != 0;
    }
    if (((((qsync_dirty) as i32)) != 0) || ((((qsync_mode) != 0) && ((((has_modeset) as i32)) != 0)))) {
        rc = _sde_encoder_avr_step_check(sde_conn, sde_conn_state);
    }
    return rc;
}

// source line 1434
unsafe extern "C" fn sde_encoder_virt_atomic_check(mut drm_enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state, mut conn_state: *mut drm_connector_state) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut mode: *const drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_display_mode);
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut old_top: u32 = 0 as u32;
    let mut top_name: u32 = 0 as u32;
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut ret: i32 = (0 as i32);
    if (((((!(!(drm_enc).is_null()))) || ((!(!(crtc_state).is_null()))))) || ((!(!(conn_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), drm_enc %d, crtc/conn state %d/%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_atomic_check\0".as_ptr()) as *const u8), (1452 as i32), (((!(!(drm_enc).is_null()))) as i32), (((!(!(crtc_state).is_null()))) as i32), (((!(!(conn_state).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mode = (((((&raw mut (*(crtc_state)).mode)) as *mut drm_display_mode)) as *const drm_display_mode);
    adj_mode = (((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode);
    sde_conn = { {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    ret = sde_connector_set_msm_mode(conn_state, adj_mode);
    if (ret) != 0 {
        return ret;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_atomic_check\0".as_ptr()) as *const u8), (1474 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((drm_crtc_state::__bf_get_mode_changed(((crtc_state) as *const drm_crtc_state))) as i32), ((drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state))) as i32), ((drm_crtc_state::__bf_get_connectors_changed(((crtc_state) as *const drm_crtc_state))) as i32), (3235823343 as u32));
    ret = _sde_encoder_atomic_check_phys_enc(sde_enc, crtc_state, conn_state);
    if (ret) != 0 {
        return ret;
    }
    ret = _sde_encoder_atomic_check_pu_roi(sde_enc, crtc_state, conn_state, sde_conn_state, sde_crtc_state);
    if (ret) != 0 {
        return ret;
    }
    old_top = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((29 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    ret = sde_connector_set_old_topology_name(conn_state, old_top);
    if (ret) != 0 {
        return ret;
    }
    ret = _sde_encoder_atomic_check_reserve(drm_enc, crtc_state, conn_state, sde_enc, sde_kms, sde_conn, sde_conn_state);
    if (ret) != 0 {
        return ret;
    }
    top_name = (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((29 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((((((*(disp_info)).capabilities) & ((((64 as i32)) as u32)))) != 0) && (((((*(crtc_state)).active) as i32)) != 0)) {
        if ((((top_name) != ((((6 as i32)) as u32)))) && (((top_name) != ((((9 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d Splitlink check failed, top_name:%d\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_atomic_check\0".as_ptr()) as *const u8), (1507 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), top_name) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    ret = sde_connector_roi_v1_check_roi(conn_state);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d connector roi check failed, rc: %d\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_atomic_check\0".as_ptr()) as *const u8), (1515 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    drm_mode_set_crtcinfo(adj_mode, (0 as i32));
    ret = _sde_encoder_atomic_check_qsync(sde_conn, sde_conn_state);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_atomic_check\0".as_ptr()) as *const u8), (1527 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(adj_mode)).flags, ((*(sde_conn_state)).msm_mode).private_flags, old_top, drm_mode_vrefresh(((adj_mode) as *const drm_display_mode)), (((*(adj_mode)).hdisplay) as i32), (((*(adj_mode)).vdisplay) as i32), (((*(adj_mode)).htotal) as i32), (((*(adj_mode)).vtotal) as i32), ret, (*((*((*(drm_enc)).dev)).primary)).index, (3235823343 as u32));
    return ret;
}

// source line 1532
unsafe extern "C" fn _sde_encoder_get_connector_roi(mut sde_enc: *mut sde_encoder_virt, mut merged_conn_roi: *mut sde_rect) {
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((!(!(sde_enc).is_null()))) || ((!(!(merged_conn_roi).is_null())))) {
        return;
    }
    drm_conn = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector;
    if (((!(!(drm_conn).is_null()))) || ((!(!((*(drm_conn)).state).is_null())))) {
        return;
    }
    c_state = { {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    sde_kms_rect_merge_rectangles((((((&raw mut (*(c_state)).rois)) as *mut msm_roi_list)) as *const msm_roi_list), merged_conn_roi);
}

// source line 1551
unsafe extern "C" fn _sde_encoder_update_roi(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut roi: sde_rect = core::mem::zeroed::<sde_rect>();
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder parameter\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_roi\0".as_ptr()) as *const u8), (1559 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((!(!((*((*(sde_enc)).crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc parameter\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_roi\0".as_ptr()) as *const u8), (1565 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cur_master parameter\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_roi\0".as_ptr()) as *const u8), (1570 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    adj_mode = (((&raw mut (*((*(sde_enc)).cur_master)).cached_mode)) as *mut drm_display_mode);
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    _sde_encoder_get_connector_roi(sde_enc, (((&raw mut (roi))) as *mut sde_rect));
    if sde_kms_rect_is_null((((((&raw mut (roi))) as *mut sde_rect)) as *const sde_rect)) {
        (roi).w = (*(adj_mode)).hdisplay;
        (roi).h = (*(adj_mode)).vdisplay;
    }
    memcpy((((((&raw mut (*(sde_enc)).prv_conn_roi)) as *mut sde_rect)) as *mut core::ffi::c_void), (((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect)) as *const core::ffi::c_void), (8u64));
    memcpy((((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect)) as *mut core::ffi::c_void), (((((&raw mut (roi))) as *mut sde_rect)) as *const core::ffi::c_void), (8u64));
    return (0 as i32);
}

// source line 1590
unsafe extern "C" fn _sde_encoder_update_ppb_size(mut drm_enc: *mut drm_encoder) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_mdp: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut pixels_per_pp: u32 = 0 as u32;
    let mut num_lm_or_pp: u32 = 0 as u32;
    let mut latency_lines: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder parameter\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1600 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).cur_master).is_null()))) || ((!(!((*((*(sde_enc)).cur_master)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid master or conn\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1606 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if ((((((*(sde_enc)).disp_info).intf_type) == ((15 as i32)))) && ((!(sde_encoder_is_loopback_display(drm_enc))))) {
        return;
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1617 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    if (((*((*(sde_kms)).catalog)).ppb_sz_program) == ((0 as u32))) {
        return;
    }
    hw_mdp = (*(sde_kms)).hw_mdp;
    if (!(!(hw_mdp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid mdp top\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1627 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    mode = (((&raw mut (*((*((*(drm_enc)).crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
    num_lm_or_pp = (*(sde_enc)).cur_channel_cnt;
    latency_lines = (*((*(sde_kms)).catalog)).ppb_buf_max_lines;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_lm_or_pp))) { break '__kf_loop_1; }
            let mut hw_pp: *mut sde_hw_pingpong = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            if (!(!(hw_pp).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid hw_pp i:%d pp_cnt:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1638 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, num_lm_or_pp) };
                return;
            }
            if (((*(hw_pp)).ops).set_ppb_fifo_size).is_some() {
                pixels_per_pp = { let mut x_: u16 = (*(mode)).hdisplay;
let mut n_: u32 = latency_lines;
let mut d_: u32 = num_lm_or_pp;
let mut q: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
let mut r: u16 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u16);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
                ((((*(hw_pp)).ops).set_ppb_fifo_size).unwrap_unchecked())(hw_pp, pixels_per_pp);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1647 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(hw_pp)).idx, (((*(mode)).hdisplay) as i32), pixels_per_pp, (*((*(sde_kms)).catalog)).ppb_sz_program, (13107 as i32), (3235823343 as u32));
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d hw-pp i:%d pp_cnt:%d pixels_per_pp:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, num_lm_or_pp, pixels_per_pp);
                    } else {
                        (0 as i32);
                    }
                }
            } else {
                if (((*(hw_mdp)).ops).set_ppb_fifo_size).is_some() {
                    let mut sde_conn: *mut sde_connector = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                    if (((!(!(sde_conn).is_null()))) || ((!(((*(sde_conn)).max_mode_width) != 0)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d failed to get max horizantal resolution\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                            } else {
                                (0 as i32);
                            }
                        }
                        return;
                    }
                    pixels_per_pp = { let mut x_: u32 = (*(sde_conn)).max_mode_width;
let mut n_: u32 = latency_lines;
let mut d_: u32 = num_lm_or_pp;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
                    ((((*(hw_mdp)).ops).set_ppb_fifo_size).unwrap_unchecked())(hw_mdp, (*(hw_pp)).idx, pixels_per_pp);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1665 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(hw_pp)).idx, (*(sde_conn)).max_mode_width, pixels_per_pp, (*((*(sde_kms)).catalog)).ppb_sz_program, (17476 as i32), (3235823343 as u32));
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d hw-pp i:%d pp_cnt:%d pixels_per_pp:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, num_lm_or_pp, pixels_per_pp);
                        } else {
                            (0 as i32);
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid - ppb fifo size support is partial\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_ppb_size\0".as_ptr()) as *const u8), (1669 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                }
            }
        }
    }
}

// source line 1674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_vsync_config(mut phys_enc: *mut sde_encoder_phys, mut vsync_source: u32) {
    let mut vsync_cfg: sde_vsync_source_cfg = { let mut __init: sde_vsync_source_cfg = core::mem::zeroed();
__init.pp_count = (0 as u32);
__init };
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_mdptop: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param sde_enc:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_vsync_config\0".as_ptr()) as *const u8), (1685 as i32), ((((sde_enc) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt)))) as i32)) };
        return;
    } else {
        if (((((*(sde_enc)).num_phys_encs) as u64)) > ((4 as u64))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid num phys enc %d/%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_vsync_config\0".as_ptr()) as *const u8), (1690 as i32), (*(sde_enc)).num_phys_encs, (((4 as u64)) as i32)) };
            return;
        }
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_vsync_config\0".as_ptr()) as *const u8), (1696 as i32)) };
        return;
    }
    hw_mdptop = (*(sde_kms)).hw_mdp;
    if (!(!(hw_mdptop).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid mdptop\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_vsync_config\0".as_ptr()) as *const u8), (1702 as i32)) };
        return;
    }
    if (((*(hw_mdptop)).ops).setup_vsync_source).is_some() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                (*((((&raw mut (vsync_cfg).ppnumber)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)))).idx;
            }
        }
        (vsync_cfg).pp_count = (*(sde_enc)).num_phys_encs;
        (vsync_cfg).frame_rate = ((*(sde_enc)).mode_info).frame_rate;
        (vsync_cfg).vsync_source = vsync_source;
        ((((*(hw_mdptop)).ops).setup_vsync_source).unwrap_unchecked())(hw_mdptop, (((&raw mut (vsync_cfg))) as *mut sde_vsync_source_cfg));
    }
}

// source line 1718
unsafe extern "C" fn _sde_encoder_update_vsync_source(mut sde_enc: *mut sde_encoder_virt, mut disp_info: *mut msm_display_info) {
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut i: i32 = 0 as i32;
    let mut vsync_source: u32 = 0 as u32;
    if (((!(!(sde_enc).is_null()))) || ((!(!(disp_info).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param sde_enc:%d or disp_info:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_vsync_source\0".as_ptr()) as *const u8), (1728 as i32), ((((sde_enc) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt)))) as i32), ((((disp_info) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info)))) as i32)) };
        return;
    } else {
        if (((((*(sde_enc)).num_phys_encs) as u64)) > ((4 as u64))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid num phys enc %d/%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_vsync_source\0".as_ptr()) as *const u8), (1733 as i32), (*(sde_enc)).num_phys_encs, (((4 as u64)) as i32)) };
            return;
        }
    }
    sde_conn = { {
}
((((((((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((((((sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((2 as i32)) as u32))) as i32)) != 0) || ((((((*(disp_info)).vrr_caps).arp_support) as i32)) != 0))) || ((((((*(disp_info)).vrr_caps).video_psr_support) as i32)) != 0)) {
        if ((((((*(disp_info)).is_te_using_watchdog_timer) as i32)) != 0) || (((((*(sde_conn)).panel_dead) as i32)) != 0)) {
            vsync_source = (((((11 as i32)) as u32)).wrapping_add((*(sde_enc)).te_source));
        } else {
            vsync_source = (*(sde_enc)).te_source;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_vsync_source\0".as_ptr()) as *const u8), (1749 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), vsync_source, (((*(disp_info)).is_te_using_watchdog_timer) as i32), (3235823343 as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if ((!(phys).is_null()) && ((((*(phys)).ops).setup_vsync_source).is_some())) {
                    ((((*(phys)).ops).setup_vsync_source).unwrap_unchecked())(phys, vsync_source, disp_info);
                }
            }
        }
    }
}

// source line 1760
unsafe extern "C" fn sde_encoder_control_te(mut sde_enc: *mut sde_encoder_virt, mut enable: bool) {
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_control_te\0".as_ptr()) as *const u8), (1766 as i32)) };
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) && (((((i) as u64)) < ((4 as u64)))))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).control_te).is_some())) {
                ((((*(phys)).ops).control_te).unwrap_unchecked())(phys, enable);
            }
        }
    }
}

// source line 1777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_switch_vsync(mut drm_enc: *mut drm_encoder, mut watchdog_te: bool) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid drm encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_switch_vsync\0".as_ptr()) as *const u8), (1784 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_encoder_control_te(sde_enc, ((0 as i32)) != 0);
    memcpy((((((&raw mut (disp_info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info)) as *const core::ffi::c_void), (152u64));
    (disp_info).is_te_using_watchdog_timer = watchdog_te;
    _sde_encoder_update_vsync_source(sde_enc, (((&raw mut (disp_info))) as *mut msm_display_info));
    sde_encoder_control_te(sde_enc, ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 1801
unsafe extern "C" fn _sde_encoder_rsc_client_update_vsync_wait(mut drm_enc: *mut drm_encoder, mut sde_enc: *mut sde_encoder_virt, mut wait_vblank_crtc_id: i32) -> i32 {
    let mut wait_refcount: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut pipe: i32 = ((1 as i32)).wrapping_neg();
    let mut wait_count: i32 = (0 as i32);
    let mut primary_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut crtc: *mut drm_crtc = (*(sde_enc)).crtc;
    if (wait_vblank_crtc_id) != 0 {
        wait_refcount = sde_rsc_client_get_vsync_refcount((*(sde_enc)).rsc_client);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rsc_client_update_vsync_wait\0".as_ptr()) as *const u8), (1817 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_vblank_crtc_id, wait_refcount, (4369 as i32), (3235823343 as u32));
    if ((((*(crtc)).base).id) != (((wait_vblank_crtc_id) as u32))) {
        primary_crtc = drm_crtc_find((*(drm_enc)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), ((wait_vblank_crtc_id) as u32));
        if (!(!(primary_crtc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to find primary crtc id %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rsc_client_update_vsync_wait\0".as_ptr()) as *const u8), (1825 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_vblank_crtc_id) };
            return ((22 as i32)).wrapping_neg();
        }
        pipe = ((drm_crtc_index(((primary_crtc) as *const drm_crtc))) as i32);
    }
    {
        wait_count = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = wait_count; let __nv = (__old).wrapping_add(1); wait_count = __nv; __old }; }
            if !(((wait_count) < ((5 as i32)))) { break '__kf_loop_1; }
            if sde_rsc_client_is_state_update_complete((*(sde_enc)).rsc_client) {
                break '__kf_loop_1;
            }
            if ((((*(crtc)).base).id) == (((wait_vblank_crtc_id) as u32))) {
                ret = sde_encoder_wait_for_event(drm_enc, (((2 as i32)) as u32));
            } else {
                if !(primary_crtc).is_null() {
                    drm_crtc_wait_one_vblank(primary_crtc);
                }
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d wait for vblank failed ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rsc_client_update_vsync_wait\0".as_ptr()) as *const u8), (1848 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
                if ((((*(crtc)).base).id) == (((wait_vblank_crtc_id) as u32))) {
                    sde_encoder_helper_switch_vsync(drm_enc, ((1 as i32)) != 0);
                }
            }
        }
    }
    if ((wait_count) >= ((5 as i32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rsc_client_update_vsync_wait\0".as_ptr()) as *const u8), (1860 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_vblank_crtc_id, wait_count, (60333 as i32), (3235823343 as u32));
    }
    if (wait_refcount) != 0 {
        sde_rsc_client_reset_vsync_refcount((*(sde_enc)).rsc_client);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rsc_client_update_vsync_wait\0".as_ptr()) as *const u8), (1865 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_vblank_crtc_id, wait_refcount, (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 1870
unsafe extern "C" fn _sde_encoder_rsc_state_trigger(mut drm_enc: *mut drm_encoder, mut rsc_state: u32) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut rsc_config: *mut sde_rsc_cmd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_cmd_config);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut wait_vblank_crtc_id: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    crtc = (*(sde_enc)).crtc;
    disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    rsc_config = (((&raw mut (*(sde_enc)).rsc_config)) as *mut sde_rsc_cmd_config);
    if ((((((rsc_state) != ((0 as u32)))) && ((!((*(sde_enc)).rsc_state_init))))) && ((((*(disp_info)).display_type) == ((((1 as i32)) as u32))))) {
        (*(sde_enc)).rsc_state_init = ((1 as i32)) != 0;
        ret = sde_rsc_client_state_update((*(sde_enc)).rsc_client, rsc_state, rsc_config, ((((*(crtc)).base).id) as i32), (((&raw mut (wait_vblank_crtc_id))) as *mut i32));
    } else {
        ret = sde_rsc_client_state_update((*(sde_enc)).rsc_client, rsc_state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_cmd_config), ((((*(crtc)).base).id) as i32), (((&raw mut (wait_vblank_crtc_id))) as *mut i32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rsc_state_trigger\0".as_ptr()) as *const u8), (1914 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), wait_vblank_crtc_id, (3235823343 as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sde rsc client update failed ret:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rsc_state_trigger\0".as_ptr()) as *const u8), (1916 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
    } else {
        if ((wait_vblank_crtc_id) != ((0 as i32))) {
            ret = _sde_encoder_rsc_client_update_vsync_wait(drm_enc, sde_enc, wait_vblank_crtc_id);
        }
    }
    return ret;
}

// source line 1925
unsafe extern "C" fn _sde_encoder_update_rsc_client(mut drm_enc: *mut drm_encoder, mut enable: bool) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut rsc_state: u32 = (0 as u32);
    let mut rsc_config: *mut sde_rsc_cmd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_cmd_config);
    let mut ret: i32 = 0 as i32;
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut mode_info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut qsync_mode: u32 = (0 as u32);
    let mut v_front_porch: u32 = 0 as u32;
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut is_vid_mode: bool = false;
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((!(!(drm_enc).is_null()))) || ((!(!((*(drm_enc)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder arguments\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_rsc_client\0".as_ptr()) as *const u8), (1941 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    crtc = (*(sde_enc)).crtc;
    if (!(!((*(sde_enc)).crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc parameter\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_rsc_client\0".as_ptr()) as *const u8), (1951 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    rsc_config = (((&raw mut (*(sde_enc)).rsc_config)) as *mut sde_rsc_cmd_config);
    if (!(!((*(sde_enc)).rsc_client).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d rsc client not created\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if !((*(sde_enc)).cur_master).is_null() {
        qsync_mode = (if !((*((*(sde_enc)).cur_master)).connector).is_null() { (*({ {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) });
        (*(sde_enc)).autorefresh_solver_disable = (((((_sde_encoder_is_autorefresh_status_busy(sde_enc)) as i32)) != 0) || ((((_sde_encoder_is_autorefresh_enabled(sde_enc)) as i32)) != 0));
    }
    if sde_encoder_in_clone_mode(drm_enc) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_rsc_client\0".as_ptr()) as *const u8), (1978 as i32), ((-1i128) as i32), rsc_state, (13107 as i32), (3235823343 as u32));
        return (0 as i32);
    }
    if (((((((((*(disp_info)).display_type) != ((((1 as i32)) as u32)))) || (((((*(disp_info)).display_type) != 0) && ((qsync_mode) != 0))))) || (((((*(sde_enc)).autorefresh_solver_disable) as i32)) != 0))) || (((((*(mode_info)).disable_rsc_solver) as i32)) != 0)) {
        rsc_state = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    } else {
        if sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32)) {
            rsc_state = (((if (((enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })) as u32);
        } else {
            if sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32)) {
                rsc_state = (((if (((enable) as i32)) != 0 { (3 as i32) } else { (0 as i32) })) as u32);
            }
        }
    }
    {
        enc = { {
}
((((((((*((((&raw mut ((*((*(drm_enc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(drm_enc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((*(enc)).base).id) != (((*(drm_enc)).base).id))) && ((sde_encoder_in_cont_splash(enc)) != 0)) {
                rsc_state = (((1 as i32)) as u32);
            }
        }
    }
    is_vid_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    mode = (((&raw mut (*((*((*(sde_enc)).crtc)).state)).mode)) as *mut drm_display_mode);
    v_front_porch = (((((((*(mode)).vsync_start) as i32)).wrapping_sub((((*(mode)).vdisplay) as i32)))) as u32);
    if (((((((((((*(rsc_config)).fps) != ((*(mode_info)).frame_rate))) || ((((*(rsc_config)).vtotal) != ((*(mode_info)).vtotal))))) || ((((*(rsc_config)).prefill_lines) != ((*(mode_info)).prefill_lines))))) || ((((*(rsc_config)).jitter_numer) != ((*(mode_info)).jitter_numer))))) || ((((*(rsc_config)).jitter_denom) != ((*(mode_info)).jitter_denom)))) {
        (*(rsc_config)).fps = (*(mode_info)).frame_rate;
        (*(rsc_config)).vtotal = (*(mode_info)).vtotal;
        (*(rsc_config)).prefill_lines = (*(mode_info)).prefill_lines;
        (*(rsc_config)).jitter_numer = (*(mode_info)).jitter_numer;
        (*(rsc_config)).jitter_denom = (*(mode_info)).jitter_denom;
        (*(sde_enc)).rsc_state_init = ((0 as i32)) != 0;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_rsc_client\0".as_ptr()) as *const u8), (2017 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rsc_state, qsync_mode, (*(rsc_config)).fps, (((*(sde_enc)).rsc_state_init) as i32), (3235823343 as u32));
    ret = _sde_encoder_rsc_state_trigger(drm_enc, rsc_state);
    return ret;
}

// source line 2024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_irq_control(mut drm_enc: *mut drm_encoder, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_irq_control\0".as_ptr()) as *const u8), (2031 as i32)) };
        return;
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_irq_control\0".as_ptr()) as *const u8), (2037 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d enable:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
        } else {
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).irq_control).is_some())) {
                ((((*(phys)).ops).irq_control).unwrap_unchecked())(phys, enable);
            }
            if ((!(phys).is_null()) && ((((*(phys)).ops).dynamic_irq_control).is_some())) {
                ((((*(phys)).ops).dynamic_irq_control).unwrap_unchecked())(phys, enable);
            }
        }
    }
    sde_kms_cpu_vote_for_irq(sde_kms, enable);
}

// source line 2058
unsafe extern "C" fn _sde_encoder_modeset_helper_locked(mut drm_enc: *mut drm_encoder, mut sw_event: u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut enable: bool = false;
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_modeset_helper_locked\0".as_ptr()) as *const u8), (2066 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, vblank_enabled:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (((*(sde_enc)).vblank_enabled) as i32));
        } else {
            (0 as i32);
        }
    }
    if (!((*(sde_enc)).vblank_enabled)) {
        return;
    }
    if ((sw_event) == ((((4 as i32)) as u32))) {
        enable = ((0 as i32)) != 0;
    } else {
        if ((sw_event) == ((((5 as i32)) as u32))) {
            enable = ((1 as i32)) != 0;
        } else {
            return;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).control_vblank_irq).is_some())) {
                ((((*(phys)).ops).control_vblank_irq).unwrap_unchecked())(phys, enable);
            }
        }
    }
}

// source line 2095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_rsc_client(mut drm_enc: *mut drm_encoder) -> *mut sde_rsc_client {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_client);
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return (*(sde_enc)).rsc_client;
}

// source line 2105
unsafe extern "C" fn _sde_encoder_cesta_update_self_refresh(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut cur_master: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    let mut cesta_client: *mut sde_cesta_client = (*(sde_enc)).cesta_client;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_ctl_cesta_cfg = { let mut __init: sde_ctl_cesta_cfg = core::mem::zeroed();
__init.index = (0 as u32);
__init };
    if (((!(!(cesta_client).is_null()))) || ((!(!((*(sde_enc)).crtc).is_null())))) {
        return;
    }
    if (((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_ctl).is_null())))) {
        return;
    }
    ctl = (*(cur_master)).hw_ctl;
    if (!((((*(ctl)).ops).cesta_flush).is_some())) {
        return;
    }
    (cfg).index = (*(cesta_client)).scc_index;
    { let __lp = ((&raw mut (cfg).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    ((((*(ctl)).ops).cesta_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_cesta_cfg));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_cesta_update_self_refresh\0".as_ptr()) as *const u8), (2126 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
}

// source line 2129
unsafe extern "C" fn sde_encoder_cesta_update_on_ept(mut drm_enc: *mut drm_encoder, mut commit_state: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut cur_master: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut timeout_us: u64 = (0 as u64);
    let mut timeout_ns: u64 = (0 as u64);
    let mut timeout_ns_left: u64 = (0 as u64);
    let mut ept: u64 = 0 as u64;
    let mut current_ts: i64 = 0 as i64;
    let mut ept_ts: i64 = 0 as i64;
    let mut start: i64 = 0 as i64;
    let mut end: i64 = 0 as i64;
    let mut atrace_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut is_cmd: bool = ((0 as i32)) != 0;
    let mut needs_modeset: bool = ((0 as i32)) != 0;
    let mut loop_count: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut range_in_us: u32 = (0 as u32);
    if (((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).connector).is_null())))) {
        return;
    }
    is_cmd = sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32));
    drm_conn = (*(cur_master)).connector;
    if !((*(sde_enc)).crtc).is_null() {
        needs_modeset = msm_atomic_needs_modeset((*((*(sde_enc)).crtc)).state, (*(drm_conn)).state);
    }
    if ((((((commit_state) != ((((1 as i32)) as u32)))) || ((!(is_cmd))))) || ((((needs_modeset) as i32)) != 0)) {
        return;
    }
    ept = (if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((38 as i32)) as isize))).value } else { (0 as u64) });
    current_ts = ((ktime_get_ns()) as i64);
    ept_ts = ((((ept).wrapping_sub((((3000000 as i64)) as u64)))) as i64);
    if ((ktime_compare(ept_ts, current_ts)) > ((0 as i32))) {
        timeout_ns = ((((ept_ts).wrapping_sub(current_ts))) as u64);
        timeout_us = { let __a: u64 = ((((timeout_ns).wrapping_add((((1000 as i64)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((1000 as i64)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        loop_count = (({ let __a: u64 = ((((timeout_us).wrapping_add((((1000 as i64)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((1000 as i64)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        timeout_ns_left = timeout_ns;
        range_in_us = (((1000 as i32)) as u32);
        snprintf((((&raw mut (atrace_buf))) as *mut u8), (64u64), ((b"schedule_timeout_%llu\0".as_ptr()) as *const u8), ept);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (loop_count))) { break '__kf_loop_1; }
                start = ((ktime_get_ns()) as i64);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
                usleep_range(((((range_in_us).wrapping_sub((((100 as i32)) as u32)))) as u64), ((range_in_us) as u64));
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
                end = ((ktime_get_ns()) as i64);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_cesta_update_on_ept\0".as_ptr()) as *const u8), (2173 as i32), ((-1i128) as i32), i, range_in_us, ktime_to_us(((timeout_ns) as i64)), ktime_to_us(((timeout_ns_left) as i64)), ktime_to_us(((end).wrapping_sub(start))), (3235823343 as u32));
                if ((ktime_compare(((timeout_ns_left) as i64), ((end).wrapping_sub(start)))) > ((0 as i32))) {
                    timeout_ns_left = ((timeout_ns_left).wrapping_sub(((((end).wrapping_sub(start))) as u64)));
                    if (((((((1000000 as i64)) as u64)).wrapping_sub(timeout_ns_left))) > ((0 as u64))) {
                        range_in_us = (({ let __a: u64 = ((((timeout_ns_left).wrapping_add((((1000 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                    }
                    if ((range_in_us) < ((((100 as i32)) as u32))) {
                        break '__kf_loop_1;
                    }
                } else {
                    break '__kf_loop_1;
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc:%d, ept elapsed; ept:%llu, ept_ts:%llu, current_ts:%llu timeout:%llu\n\0".as_ptr()) as *const u8), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ept, ept_ts, current_ts, timeout_us);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_cesta_update_on_ept\0".as_ptr()) as *const u8), (2190 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ktime_to_us(current_ts), loop_count, range_in_us, ktime_to_us(ept_ts), ktime_to_us(((timeout_ns) as i64)), ktime_to_us(((ept) as i64)), ktime_to_us(((timeout_ns_left) as i64)), (3235823343 as u32));
}

// source line 2193
unsafe extern "C" fn _sde_encoder_cesta_update(mut drm_enc: *mut drm_encoder, mut commit_state: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut cur_master: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    let mut cesta_client: *mut sde_cesta_client = (*(sde_enc)).cesta_client;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_ctl_cesta_cfg = { let mut __init: sde_ctl_cesta_cfg = core::mem::zeroed();
__init.index = (0 as u32);
__init };
    let mut ctrl_cfg: sde_cesta_ctrl_cfg = { let mut __init: sde_cesta_ctrl_cfg = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
    let mut vm_req: u32 = (0 as u32);
    let mut req_flush: bool = ((0 as i32)) != 0;
    let mut req_scc: bool = ((0 as i32)) != 0;
    let mut is_cmd: bool = ((0 as i32)) != 0;
    if (((((!(!(cesta_client).is_null()))) || ((!(!((*(sde_enc)).crtc).is_null()))))) || ((((sde_encoder_in_clone_mode(drm_enc)) as i32)) != 0)) {
        return;
    }
    cur_master = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    if (((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_ctl).is_null())))) {
        return;
    }
    is_cmd = sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32));
    sde_core_perf_crtc_update((*(sde_enc)).crtc, commit_state);
    ctl = (*(cur_master)).hw_ctl;
    sde_encoder_cesta_update_on_ept(drm_enc, commit_state);
    if ((((((((commit_state) == ((((2 as i32)) as u32)))) && ((((*(cesta_client)).vote_state) != ((((3 as i32)) as u32)))))) && ((((*(cesta_client)).vote_state) != ((((4 as i32)) as u32)))))) && ((((*(cesta_client)).vote_state) != ((((2 as i32)) as u32))))) {
        return;
    }
    ((((*(cur_master)).ops).cesta_ctrl_cfg).unwrap_unchecked())(cur_master, (((&raw mut (ctrl_cfg))) as *mut sde_cesta_ctrl_cfg), (((&raw mut (req_flush))) as *mut bool), (((&raw mut (req_scc))) as *mut bool));
    if (*(sde_enc)).cesta_enable_frame {
        sde_cesta_force_db_update((*(sde_enc)).cesta_client, ((0 as i32)) != 0, (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0, is_cmd);
        (*(sde_enc)).cesta_scc_override = ((1 as i32)) != 0;
        if (((*(ctl)).ops).cesta_scc_reserve).is_some() {
            ((((*(ctl)).ops).cesta_scc_reserve).unwrap_unchecked())(ctl, (*(cesta_client)).scc_index);
        }
        if is_cmd {
            (ctrl_cfg).hw_sleep_enable = ((0 as i32)) != 0;
        }
    }
    if (((((((is_cmd) as i32)) != 0) && (((commit_state) == ((((1 as i32)) as u32)))))) && ((!(((*(sde_enc)).disp_info).disable_cesta_hw_sleep)))) {
        (ctrl_cfg).hw_sleep_enable = ((0 as i32)) != 0;
        sde_cesta_force_db_update((*(sde_enc)).cesta_client, (ctrl_cfg).auto_active_on_panic, (ctrl_cfg).req_mode, (ctrl_cfg).hw_sleep_enable, ((0 as i32)) != 0, is_cmd);
        (*(sde_enc)).cesta_scc_override = ((1 as i32)) != 0;
    }
    if (!(((*(sde_enc)).disp_info).disable_cesta_hw_sleep)) {
        vm_req = (((if ((!({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        if ((vm_req) == ((((1 as i32)) as u32))) {
            (ctrl_cfg).hw_sleep_enable = ((0 as i32)) != 0;
            req_scc = ((1 as i32)) != 0;
            req_flush = ((1 as i32)) != 0;
            (*(sde_enc)).cesta_scc_override = ((0 as i32)) != 0;
        } else {
            if ((vm_req) == ((((2 as i32)) as u32))) {
                req_scc = ((1 as i32)) != 0;
                req_flush = ((1 as i32)) != 0;
            }
        }
    }
    if ((commit_state) == ((((4 as i32)) as u32))) {
        sde_cesta_ctrl_setup(cesta_client, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_ctrl_cfg));
        (*(sde_enc)).cesta_enable_frame = ((1 as i32)) != 0;
    } else {
        if (((((req_scc) as i32)) != 0) || (((commit_state) == ((((3 as i32)) as u32))))) {
            sde_cesta_ctrl_setup(cesta_client, (((&raw mut (ctrl_cfg))) as *mut sde_cesta_ctrl_cfg));
            (*(sde_enc)).cesta_enable_frame = ((0 as i32)) != 0;
        }
    }
    (cfg).index = (*(cesta_client)).scc_index;
    (cfg).vote_state = (*(cesta_client)).vote_state;
    if (*(cesta_client)).pwr_st_override {
        { let __lp = ((&raw mut (cfg).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (cfg).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((commit_state) == ((((3 as i32)) as u32)))) || ((((req_scc) as i32)) != 0)) {
        { let __lp = ((&raw mut (cfg).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((cfg).vote_state) != ((0 as u32)))) || ((((req_flush) as i32)) != 0)) {
        ((((*(ctl)).ops).cesta_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_cesta_cfg));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_cesta_update\0".as_ptr()) as *const u8), (2297 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), commit_state, (cfg).index, (cfg).vote_state, (cfg).flags, ((req_flush) as i32), ((req_scc) as i32), (((*(sde_enc)).cesta_enable_frame) as i32), vm_req, (*(sde_enc)).mode_switch, (ctrl_cfg).req_mode, (((ctrl_cfg).hw_sleep_enable) as i32), (((*(sde_enc)).cesta_scc_override) as i32), (3235823343 as u32));
}

// source line 2300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_cancel_vrr_timers(mut encoder: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (!(!(encoder).is_null())) {
        return;
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((((!(sde_enc).is_null()) && (!((*(sde_enc)).cur_master).is_null()))) && (((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0)) {
        phys_enc = (*(sde_enc)).cur_master;
        hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_cancel_vrr_timers\0".as_ptr()) as *const u8), (2312 as i32), ((-1i128) as i32), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    }
}

// source line 2316
unsafe extern "C" fn _sde_encoder_resource_control_helper(mut drm_enc: *mut drm_encoder, mut enable: bool) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut is_video_mode: bool = false;
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut enter_idle: bool = ((0 as i32)) != 0;
    let mut req: u32 = 0 as u32;
    let mut drm_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(enable))) && ((((((*(sde_enc)).rc_state) == ((((4 as i32)) as u32)))) || ((((*(sde_enc)).rc_state) == ((0 as u32))))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unbalanced call - enable: %d, rc_state: %d\0".as_ptr()) as *const u8), ((enable) as i32), (*(sde_enc)).rc_state);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2342 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
        return (0 as i32);
    }
    drm_crtc = (*(drm_enc)).crtc;
    r#priv = (((*((*(drm_crtc)).dev)).dev_private) as *mut msm_drm_private);
    if enable {
        req = (((if (((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))) { (3 as i32) } else { (1 as i32) })) as u32);
    } else {
        req = (((if (((*(sde_enc)).rc_state) == ((((1 as i32)) as u32))) { (0 as i32) } else { (2 as i32) })) as u32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d enable:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2355 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (3235823343 as u32));
    is_video_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder master not set\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2360 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if !((*((*(sde_enc)).cur_master)).connector).is_null() {
        sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    }
    if enable {
        rc = pm_runtime_resume_and_get((*((*(drm_enc)).dev)).dev);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2371 as i32), rc) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2372 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
            return rc;
        }
        (*(sde_enc)).elevated_ahb_vote = ((1 as i32)) != 0;
        rc = sde_connector_clk_ctrl((*((*(sde_enc)).cur_master)).connector, ((1 as i32)) != 0, ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable clk control %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2380 as i32), rc) };
            pm_runtime_put_sync((*((*(drm_enc)).dev)).dev);
            return rc;
        }
        sde_encoder_irq_control(drm_enc, ((1 as i32)) != 0);
        if ((((((req) == ((((3 as i32)) as u32)))) && ((((is_video_mode) as i32)) != 0))) && (((((*(info)).esync_enabled) as i32)) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                    let mut phys_enc: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                    if (((*(phys_enc)).ops).idle_pc_exit).is_some() {
                        ((((*(phys_enc)).ops).idle_pc_exit).unwrap_unchecked())(phys_enc);
                    }
                }
            }
            if ((!((*((*(sde_enc)).cur_master)).hw_ctl).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_intf_cfg_v1).is_some())) {
                ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_intf_cfg_v1).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_ctl, (((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1));
            }
            if !(sde_conn).is_null() {
                (*(sde_conn)).vrr_cmd_state = (((5 as i32)) as u32);
            }
        }
        _sde_encoder_pm_qos_add_request(drm_enc);
    } else {
        _sde_encoder_pm_qos_remove_request(drm_enc);
        if ((((((req) == ((((2 as i32)) as u32)))) && ((((is_video_mode) as i32)) != 0))) && (((((*(info)).esync_enabled) as i32)) != 0)) {
            if !(sde_conn).is_null() {
                (*(sde_conn)).vrr_cmd_state = (((3 as i32)) as u32);
            }
            sde_crtc_copr_status_event_notify(drm_crtc);
            sde_encoder_cancel_vrr_timers(drm_enc);
            sde_encoder_handle_video_psr_self_refresh(sde_enc, ((1 as i32)) != 0);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                    let mut phys_enc: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                    if (((*(phys_enc)).ops).idle_pc_enter).is_some() {
                        ((((*(phys_enc)).ops).idle_pc_enter).unwrap_unchecked())(phys_enc);
                    }
                }
            }
            if !(sde_conn).is_null() {
                (*(sde_conn)).vrr_cmd_state = (((4 as i32)) as u32);
            }
        }
        sde_encoder_irq_control(drm_enc, ((0 as i32)) != 0);
        if (*(info)).esync_enabled {
            _sde_encoder_cesta_update(drm_enc, (((4 as i32)) as u32));
        }
        if (*(info)).esync_enabled {
            enter_idle = ((req) == ((((2 as i32)) as u32)));
        } else {
            enter_idle = ((if (((*(sde_enc)).rc_state) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
        }
        sde_connector_clk_ctrl((*((*(sde_enc)).cur_master)).connector, ((0 as i32)) != 0, enter_idle);
        pm_runtime_put_sync((*((*(drm_enc)).dev)).dev);
        if ((((((((req) == ((((2 as i32)) as u32)))) && ((((is_video_mode) as i32)) != 0))) && (((((*(info)).esync_enabled) as i32)) != 0))) && ((!(pm_runtime_status_suspended((*((*(drm_enc)).dev)).dev))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"idle entry failed, power vote still held\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_resource_control_helper\0".as_ptr()) as *const u8), (2456 as i32), ((-1i128) as i32), (43690 as i32), (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 2463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_copr_allow_notify(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    if (!(sde_encoder_in_video_psr(drm_enc))) {
        return ((1 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    if (((*((*(phys_enc)).hw_intf)).ops).get_status).is_some() {
        ((((*((*(phys_enc)).hw_intf)).ops).get_status).unwrap_unchecked())((*(phys_enc)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    }
    if (((intf_status).frame_count) > ((((1 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2483
unsafe extern "C" fn sde_encoder_misr_configure(mut drm_enc: *mut drm_encoder, mut enable: bool, mut frame_count: u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_misr_configure\0".as_ptr()) as *const u8), (2490 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!((*(sde_enc)).misr_reconfigure)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (((!(!(phys).is_null()))) || ((!((((*(phys)).ops).setup_misr).is_some())))) {
                continue '__kf_loop_1;
            }
            ((((*(phys)).ops).setup_misr).unwrap_unchecked())(phys, enable, frame_count);
        }
    }
    (*(sde_enc)).misr_reconfigure = ((0 as i32)) != 0;
}

// source line 2509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_clear_fence_error_in_progress(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).crtc).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid sde_encoder_phys.\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sde_crtc = { {
}
((((((((*((*(phys_enc)).parent)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((((!((*(phys_enc)).sde_hw_fence_error_status))) && ((!(((*(sde_crtc)).input_fence_status) != 0))))) && (((((*(phys_enc)).fence_error_handle_in_progress) as i32)) != 0)) {
        (*(phys_enc)).fence_error_handle_in_progress = ((0 as i32)) != 0;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_clear_fence_error_in_progress\0".as_ptr()) as *const u8), (2523 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys_enc)).fence_error_handle_in_progress) as i32), (3235823343 as u32));
    }
}

// source line 2527
#[inline(always)]
unsafe extern "C" fn sde_encoder_hw_fence_signal(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hwfence_data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut pending_kickoff_cnt: i32 = ((1 as i32)).wrapping_neg();
    let mut rc: i32 = (0 as i32);
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*(phys_enc)).hw_ctl).is_null()))))) || ((!(!(((*((*(phys_enc)).hw_ctl)).hwfence_data).hw_fence_handle).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid parameters\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2538 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    hw_ctl = (*(phys_enc)).hw_ctl;
    hwfence_data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    pending_kickoff_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
    if sde_encoder_check_curr_mode((*(phys_enc)).parent, (((1 as i32)) as u32)) {
        rc = msm_hw_fence_update_txq_error((*((*(hwfence_data)).hw_fence_handle)).client, (*(phys_enc)).sde_hw_fence_handle, (((*(phys_enc)).sde_hw_fence_error_value) as u32), (((1 as u64)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]msm_hw_fence_update_txq_error failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2554 as i32), rc) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2555 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, (60333 as i32), (3235823343 as u32));
        }
    } else {
        if (pending_kickoff_cnt) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2560 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
            rc = sde_encoder_wait_for_event((*(phys_enc)).parent, (((1 as i32)) as u32));
            if (((rc) != 0) && (((rc) != (((11 as i32)).wrapping_neg())))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"wait for frame done failed %d\n\0".as_ptr()) as *const u8), rc);
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2565 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, pending_kickoff_cnt, (60333 as i32), (3235823343 as u32));
            }
        }
    }
    if (((*(hw_ctl)).ops).trigger_output_fence_override).is_some() {
        ((((*(hw_ctl)).ops).trigger_output_fence_override).unwrap_unchecked())(hw_ctl);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"trigger_output_fence_override executed.\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2573 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (17476 as i32), (3235823343 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_signal\0".as_ptr()) as *const u8), (2576 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
    return rc;
}

// source line 2583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_dma_fence_out_of_order(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut is_vid: bool = false;
    let mut i: i32 = 0 as i32;
    let mut fence_status: i32 = (0 as i32);
    let mut pending_kickoff_cnt: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut time_stamp: i64 = 0 as i64;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2597 as i32)) };
        return (0 as i32);
    }
    crtc = (*(drm_enc)).crtc;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2607 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    ctx = (*(sde_crtc)).output_fence;
    time_stamp = ktime_get();
    if ((*(phys_enc)).sde_hw_fence_error_value) != 0 {
        fence_status = (*(phys_enc)).sde_hw_fence_error_value;
        (*(phys_enc)).sde_hw_fence_error_value = (0 as i32);
    } else {
        fence_status = (*(sde_crtc)).input_fence_status;
    }
    is_vid = sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2626 as i32), ((-1i128) as i32), ((is_vid) as i32), fence_status, (((*(phys_enc)).fence_error_handle_in_progress) as i32), (3235823343 as u32));
    if is_vid {
        if (!((*(phys_enc)).fence_error_handle_in_progress)) {
            ((*(ctx)).sde_fence_error_ctx).last_good_frame_fence_seqno = ((((*(ctx)).sde_fence_error_ctx).curr_frame_fence_seqno).wrapping_sub((((1 as i32)) as u32)));
            (*(phys_enc)).fence_error_handle_in_progress = ((1 as i32)) != 0;
        }
        sde_fence_error_ctx_update(ctx, fence_status, (((4 as i32)) as u32));
    } else {
        pending_kickoff_cnt = atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t));
        if (pending_kickoff_cnt) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2646 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), pending_kickoff_cnt, (13107 as i32), (3235823343 as u32));
            rc = sde_encoder_wait_for_event(drm_enc, (((1 as i32)) as u32));
            if (((rc) != 0) && (((rc) != (((11 as i32)).wrapping_neg())))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"wait for frame done failed %d\n\0".as_ptr()) as *const u8), rc);
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2651 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, pending_kickoff_cnt, (60333 as i32), (3235823343 as u32));
            }
        }
        sde_fence_error_ctx_update(ctx, fence_status, (((1 as i32)) as u32));
    }
    sde_fence_signal(ctx, time_stamp, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl));
    sde_fence_error_ctx_update(ctx, (0 as i32), (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_1; }
            conn = (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
            sde_connector_fence_error_ctx_signal(conn, fence_status, is_vid);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_dma_fence_out_of_order\0".as_ptr()) as *const u8), (2676 as i32), ((-1i128) as i32), ((*(ctx)).sde_fence_error_ctx).fence_error_status, ((*(ctx)).sde_fence_error_ctx).fence_error_state, ((*(ctx)).sde_fence_error_ctx).last_good_frame_fence_seqno, pending_kickoff_cnt, (3235823343 as u32));
    return rc;
}

// source line 2681
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_hw_fence_error_handle(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut entry: *mut msm_fence_error_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_fence_error_client_entry);
    let mut rc: i32 = (0 as i32);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))))) || ((!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).sde_hw_fence_error_status)))) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2694 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (4369 as i32), (3235823343 as u32));
    phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
    rc = sde_encoder_hw_fence_signal(phys_enc);
    if (rc) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde_encoder_hw_fence_signal error, rc = %d.\n\0".as_ptr()) as *const u8), rc);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2701 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, (60333 as i32), (3235823343 as u32));
    }
    rc = sde_encoder_handle_dma_fence_out_of_order((*(phys_enc)).parent);
    if (rc) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde_encoder_handle_dma_fence_out_of_order failed, rc = %d\n\0".as_ptr()) as *const u8), rc);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2707 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, (60333 as i32), (3235823343 as u32));
    }
    if (((((!(!((*(phys_enc)).sde_kms).is_null()))) || ((!(!((*((*(phys_enc)).sde_kms)).dev).is_null()))))) || ((!(!((*((*((*(phys_enc)).sde_kms)).dev)).dev_private).is_null())))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2711 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*((*(phys_enc)).sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    {
        entry = { {
}
((((((((*((((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_fence_error_client_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_fence_error_client_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_fence_error_client_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((((*(entry)).ops).fence_error_handle_submodule).is_some())) {
                continue '__kf_loop_1;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2720 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
            rc = ((((*(entry)).ops).fence_error_handle_submodule).unwrap_unchecked())((((*(phys_enc)).hw_ctl) as *mut core::ffi::c_void), (*(entry)).data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fence_error_handle_submodule failed for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2724 as i32), (*((*(entry)).dev)).id) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2725 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc, (60333 as i32), (3235823343 as u32));
            }
        }
    }
    if (((*((*(phys_enc)).hw_ctl)).ops).clear_flush_mask).is_some() {
        ((((*((*(phys_enc)).hw_ctl)).ops).clear_flush_mask).unwrap_unchecked())((*(phys_enc)).hw_ctl, ((1 as i32)) != 0);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2731 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (17476 as i32), (3235823343 as u32));
    }
    (*(phys_enc)).sde_hw_fence_error_status = ((0 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_hw_fence_error_handle\0".as_ptr()) as *const u8), (2735 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
    return rc;
}

// source line 2739
unsafe extern "C" fn sde_encoder_input_event_handler(mut handle: *mut input_handle, mut r#type: u32, mut code: u32, mut value: i32) {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((((!(!(handle).is_null()))) || ((!(!((*(handle)).handler).is_null()))))) || ((!(!((*((*(handle)).handler)).private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder for the input event\n\0".as_ptr()) as *const u8), ((b"sde_encoder_input_event_handler\0".as_ptr()) as *const u8), (2748 as i32)) };
        return;
    }
    drm_enc = (((*((*(handle)).handler)).private) as *mut drm_encoder);
    if (((!(!((*(drm_enc)).dev).is_null()))) || ((!(!((*((*(drm_enc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_input_event_handler\0".as_ptr()) as *const u8), (2754 as i32)) };
        return;
    }
    r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d invalid cached CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_input_event_handler\0".as_ptr()) as *const u8), (2769 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    kthread_queue_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).input_event_work)) as *mut kthread_work));
}

// source line 2777
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_control_idle_pc(mut drm_enc: *mut drm_encoder, mut enable: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_control_idle_pc\0".as_ptr()) as *const u8), (2782 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((((*(sde_enc)).idle_pc_enabled) as i32)) == (((enable) as i32))) {
        return;
    }
    (*(sde_enc)).idle_pc_enabled = enable;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"idle-pc state:%d\n\0".as_ptr()) as *const u8), (((*(sde_enc)).idle_pc_enabled) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_control_idle_pc\0".as_ptr()) as *const u8), (2794 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_enc)).idle_pc_enabled) as i32), (3235823343 as u32));
}

// source line 2797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_begin_commit(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut autorefresh_en: bool = _sde_encoder_is_autorefresh_enabled(sde_enc);
    _sde_encoder_cesta_update(drm_enc, (((if ((((((*(sde_enc)).cesta_enable_frame) as i32)) != 0) || ((((autorefresh_en) as i32)) != 0)) { (3 as i32) } else { (1 as i32) })) as u32));
}

// source line 2812
unsafe extern "C" fn _sde_encoder_vrr_min_idle_time(mut sde_enc: *mut sde_encoder_virt) -> u32 {
    let mut dpu_min_ms: u32 = 0 as u32;
    let mut nominal_vsync_ms: u32 = 0 as u32;
    let mut vrr_min_idle_time_ms: u32 = 0 as u32;
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null()))))) || ((!(!((*((*(sde_enc)).cur_master)).connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder-connector\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_vrr_min_idle_time\0".as_ptr()) as *const u8), (2818 as i32)) };
        return (0 as u32);
    }
    sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!((*(sde_conn)).freq_pattern).is_null()))) || ((!((*((*(sde_conn)).freq_pattern)).needs_ap_refresh)))) {
        return (0 as u32);
    }
    dpu_min_ms = { let __a: u32 = (((((((1000000 as i32)) as u32)).wrapping_add((*((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (*((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    nominal_vsync_ms = { let __a: u32 = (((((((1000 as i32)) as u32)).wrapping_add(((*(sde_enc)).mode_info).frame_rate))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    vrr_min_idle_time_ms = ((dpu_min_ms).wrapping_add(nominal_vsync_ms));
    if ((vrr_min_idle_time_ms) > ((((150 as i32)) as u32))) {
        vrr_min_idle_time_ms = (((150 as i32)) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_vrr_min_idle_time\0".as_ptr()) as *const u8), (2834 as i32), ((-1i128) as i32), (*((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize)), ((*(sde_enc)).mode_info).frame_rate, (60333 as i32), (3235823343 as u32));
    } else {
        if ((vrr_min_idle_time_ms) < ((((26 as i32)) as u32))) {
            vrr_min_idle_time_ms = (((26 as i32)) as u32);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_vrr_min_idle_time\0".as_ptr()) as *const u8), (2838 as i32), ((-1i128) as i32), vrr_min_idle_time_ms, (*((*((*(sde_conn)).freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize)), ((*(sde_enc)).mode_info).frame_rate, (60333 as i32), (3235823343 as u32));
        }
    }
    return vrr_min_idle_time_ms;
}

// source line 2844
unsafe extern "C" fn _sde_encoder_rc_restart_delayed(mut sde_enc: *mut sde_encoder_virt, mut sw_event: u32) {
    let mut drm_enc: *mut drm_encoder = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut lp: u32 = 0 as u32;
    let mut idle_pc_duration: u32 = 0 as u32;
    let mut vrr_min_idle_time: u32 = (0 as u32);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut frame_time_ms: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut min_duration: u32 = (((58 as i32)) as u32);
    let mut max_duration: u32 = (((192 as i32)) as u32);
    if (*(sde_enc)).delay_kickoff {
        return;
    }
    if !((*(sde_enc)).cur_master).is_null() {
        lp = ((sde_connector_get_lp((*((*(sde_enc)).cur_master)).connector)) as u32);
    } else {
        lp = (0 as u32);
    }
    fps = ((*(sde_enc)).mode_info).frame_rate;
    if ((lp) == ((((2 as i32)) as u32))) {
        idle_pc_duration = (((1 as i32)) as u32);
    } else {
        frame_time_ms = (((1000 as i32)) as u32);
        { let mut __base: u32 = fps;
let mut __rem: u32 = (({ let __a: u64 = ((frame_time_ms) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
frame_time_ms = (({ let __a: u64 = ((frame_time_ms) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
        idle_pc_duration = { let mut __UNIQUE_ID_x__751: u32 = (((((4 as i32)) as u32)).wrapping_mul(frame_time_ms));
let mut __UNIQUE_ID_y__752: u32 = min_duration;
{
    {
    }
}
(if ((__UNIQUE_ID_x__751) > (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
        idle_pc_duration = { let mut __UNIQUE_ID_x__754: u32 = idle_pc_duration;
let mut __UNIQUE_ID_y__755: u32 = max_duration;
{
    {
    }
}
(if ((__UNIQUE_ID_x__754) < (__UNIQUE_ID_y__755)) { __UNIQUE_ID_x__754 } else { __UNIQUE_ID_y__755 }) };
    }
    if (((*(sde_enc)).disp_info).vrr_caps).video_psr_support {
        vrr_min_idle_time = _sde_encoder_vrr_min_idle_time(sde_enc);
        idle_pc_duration = vrr_min_idle_time;
    }
    r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    kthread_mod_delayed_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work), msecs_to_jiffies(idle_pc_duration));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_restart_delayed\0".as_ptr()) as *const u8), (2899 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, idle_pc_duration, vrr_min_idle_time, (17476 as i32), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, work scheduled\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
        } else {
            (0 as i32);
        }
    }
}

// source line 2904
unsafe extern "C" fn _sde_encoder_rc_cancel_delayed(mut sde_enc: *mut sde_encoder_virt, mut sw_event: u32) {
    if kthread_cancel_delayed_work_sync((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work)) {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, work cancelled\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
        } else {
            (0 as i32);
        }
    }
}

// source line 2912
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_cancel_delayed_work(mut encoder: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(encoder).is_null())) {
        return;
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    _sde_encoder_rc_cancel_delayed(sde_enc, (0 as u32));
}

// source line 2923
unsafe extern "C" fn _sde_encoder_rc_kickoff_delayed(mut sde_enc: *mut sde_encoder_virt, mut sw_event: u32, mut sde_crtc: *mut sde_crtc) {
    if (((((((_sde_encoder_is_autorefresh_enabled(sde_enc)) as i32)) != 0) || (((!(sde_crtc).is_null()) && ((((mdnie_art_in_progress((((&raw mut (*(sde_crtc)).aiqe_top_level)) as *mut sde_aiqe_top_level))) as i32)) != 0))))) || (((!(sde_crtc).is_null()) && (((((*(sde_crtc)).mdnie_ipc_disabled) as i32)) != 0)))) {
        _sde_encoder_rc_cancel_delayed(sde_enc, sw_event);
    } else {
        _sde_encoder_rc_restart_delayed(sde_enc, sw_event);
    }
}

// source line 2934
unsafe extern "C" fn _sde_encoder_rc_kickoff(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt, mut is_vid_mode: bool) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        crtc = (*(drm_enc)).crtc;
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((*(sde_enc)).rc_state) == ((((2 as i32)) as u32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc in ON state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2950 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (13107 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            if (((((*(sde_enc)).rc_state) != ((0 as u32)))) && ((((*(sde_enc)).rc_state) != ((((4 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc in state %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2955 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2957 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                break '__lbl_end;
            }
        }
        if (((((((is_vid_mode) as i32)) != 0) && ((!((*(info)).esync_enabled))))) && ((((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))))) {
            sde_encoder_irq_control(drm_enc, ((1 as i32)) != 0);
            _sde_encoder_pm_qos_add_request(drm_enc);
        } else {
            ret = _sde_encoder_resource_control_helper(drm_enc, ((1 as i32)) != 0);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc in state %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2971 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2974 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                break '__lbl_end;
            }
            _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_kickoff\0".as_ptr()) as *const u8), (2980 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (2 as i32), (13107 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (((2 as i32)) as u32);
    } // label: end
    _sde_encoder_rc_kickoff_delayed(sde_enc, sw_event, sde_crtc);
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2990
unsafe extern "C" fn _sde_encoder_rc_pre_stop(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt, mut is_vid_mode: bool) -> i32 {
    '__lbl_end: {
        _sde_encoder_rc_cancel_delayed(sde_enc, sw_event);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((((!((((*(sde_enc)).disp_info).vrr_caps).video_psr_support))) && ((((is_vid_mode) as i32)) != 0))) && ((((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))))) {
            sde_encoder_irq_control(drm_enc, ((1 as i32)) != 0);
        } else {
            if (((((*(sde_enc)).rc_state) == ((0 as u32)))) || ((((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc in %d state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state);
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_stop\0".as_ptr()) as *const u8), (3008 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (21845 as i32), (3235823343 as u32));
                break '__lbl_end;
            }
        }
        _sde_encoder_update_rsc_client(drm_enc, ((0 as i32)) != 0);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_stop\0".as_ptr()) as *const u8), (3020 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (1 as i32), (21845 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (((1 as i32)) as u32);
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 3029
unsafe extern "C" fn _sde_encoder_rc_stop(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((*(sde_enc)).rc_state) == ((0 as u32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc in OFF state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_stop\0".as_ptr()) as *const u8), (3040 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (26214 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            if (((((*(sde_enc)).rc_state) == ((((2 as i32)) as u32)))) || ((((*(sde_enc)).rc_state) == ((((3 as i32)) as u32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc in state %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_stop\0".as_ptr()) as *const u8), (3045 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_stop\0".as_ptr()) as *const u8), (3047 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        if (((*(sde_enc)).rc_state) == ((((1 as i32)) as u32))) {
            _sde_encoder_resource_control_helper(drm_enc, ((0 as i32)) != 0);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_stop\0".as_ptr()) as *const u8), (3060 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (0 as i32), (26214 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (0 as u32);
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3069
unsafe extern "C" fn _sde_encoder_rc_pre_modeset(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((*(sde_enc)).rc_state) == ((0 as u32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc in OFF state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_modeset\0".as_ptr()) as *const u8), (3080 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (30583 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            if (((*(sde_enc)).rc_state) != ((((2 as i32)) as u32))) {
                ret = _sde_encoder_resource_control_helper(drm_enc, ((1 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc in state %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_pre_modeset\0".as_ptr()) as *const u8), (3089 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_modeset\0".as_ptr()) as *const u8), (3092 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                    break '__lbl_end;
                }
                _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_modeset\0".as_ptr()) as *const u8), (3099 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (2 as i32), (30583 as i32), (3235823343 as u32));
                (*(sde_enc)).rc_state = (((2 as i32)) as u32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_pre_modeset\0".as_ptr()) as *const u8), (3104 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (3 as i32), (30583 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (((3 as i32)) as u32);
        _sde_encoder_pm_qos_remove_request(drm_enc);
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3114
unsafe extern "C" fn _sde_encoder_rc_post_modeset(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((*(sde_enc)).rc_state) == ((0 as u32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc in OFF state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_post_modeset\0".as_ptr()) as *const u8), (3125 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (30583 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            if (((*(sde_enc)).rc_state) != ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc:%d !MODESET state\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_post_modeset\0".as_ptr()) as *const u8), (3130 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_post_modeset\0".as_ptr()) as *const u8), (3132 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        if (((((sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((2 as i32)) as u32))) as i32)) != 0) && ((((((*(sde_enc)).disp_info).is_te_using_watchdog_timer) as i32)) != 0)) {
            sde_encoder_control_te(sde_enc, ((0 as i32)) != 0);
            _sde_encoder_update_vsync_source(sde_enc, (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info));
            sde_encoder_control_te(sde_enc, ((1 as i32)) != 0);
        }
        _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_post_modeset\0".as_ptr()) as *const u8), (3148 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (2 as i32), (34952 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (((2 as i32)) as u32);
        _sde_encoder_pm_qos_add_request(drm_enc);
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3158
unsafe extern "C" fn _sde_encoder_rc_idle(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt, mut is_vid_mode: bool) -> i32 {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    let mut crtc_id: i32 = 0 as i32;
    '__lbl_end: {
        crtc = (*(drm_enc)).crtc;
        info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        crtc_id = (0 as i32);
        r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
        if (((((!(!(crtc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null()))))) || ((!(!((*(r#priv)).kms).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args crtc:%d master:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3172 as i32), (((!(!(crtc).is_null()))) as i32), (((!(!((*(sde_enc)).cur_master).is_null()))) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (*(sde_conn)).panel_dead {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d skip idle. Panel in dead state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3184 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
            break '__lbl_end;
        } else {
            if (((*(sde_enc)).rc_state) != ((((2 as i32)) as u32))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, rc:%d !ON state\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state);
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3189 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                break '__lbl_end;
            } else {
                if (((sde_crtc_frame_pending((*(sde_enc)).crtc)) != 0) || (((((*(sde_crtc)).kickoff_in_progress) as i32)) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d skip idle entry\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3195 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, sde_crtc_frame_pending((*(sde_enc)).crtc), (60333 as i32), (3235823343 as u32));
                    _sde_encoder_rc_kickoff_delayed(sde_enc, sw_event, sde_crtc);
                    break '__lbl_end;
                } else {
                    if ((((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0) && ((!(((*(sde_conn)).apply_vrr) != 0)))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d Skip idle entry: apply_vrr set false\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                            } else {
                                (0 as i32);
                            }
                        }
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3201 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                        break '__lbl_end;
                    }
                }
            }
        }
        crtc_id = ((drm_crtc_index(((crtc) as *const drm_crtc))) as i32);
        if (((((is_vid_mode) as i32)) != 0) && ((!((*(info)).esync_enabled)))) {
            sde_encoder_irq_control(drm_enc, ((0 as i32)) != 0);
            _sde_encoder_pm_qos_remove_request(drm_enc);
        } else {
            if !(((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).thread).is_null() {
                kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker));
            }
            if (!((*(info)).esync_enabled)) {
                _sde_encoder_cesta_update(drm_enc, (((4 as i32)) as u32));
            }
            _sde_encoder_update_rsc_client(drm_enc, ((0 as i32)) != 0);
            _sde_encoder_resource_control_helper(drm_enc, ((0 as i32)) != 0);
            if (!((((*(sde_kms)).perf).bw_vote_mode) != 0)) {
                memset((((((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params)) as *mut core::ffi::c_void), (0 as i32), (88u64));
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_idle\0".as_ptr()) as *const u8), (3226 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (4 as i32), (39321 as i32), (3235823343 as u32));
        (*(sde_enc)).rc_state = (((4 as i32)) as u32);
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 3234
unsafe extern "C" fn _sde_encoder_rc_early_wakeup(mut drm_enc: *mut drm_encoder, mut sw_event: u32, mut sde_enc: *mut sde_encoder_virt, mut r#priv: *mut msm_drm_private, mut is_vid_mode: bool) -> i32 {
    let mut autorefresh_enabled: bool = false;
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut frame_time_ms: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut delay_ms: u32 = 0 as u32;
    let mut min_duration: u32 = 0 as u32;
    let mut max_duration: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut idle_pc_duration: i32 = 0 as i32;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__757: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__758: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__760: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__761: u32 = 0 as u32;
    '__lbl_end: {
        autorefresh_enabled = ((0 as i32)) != 0;
        min_duration = (((58 as i32)) as u32);
        max_duration = (((192 as i32)) as u32);
        ret = (0 as i32);
        idle_pc_duration = (0 as i32);
        if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d invalid crtc:%d or crtc index:%d , sw_event:%u\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) }), sw_event);
                } else {
                    (0 as i32);
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
        mutex_lock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
        if (((*(sde_enc)).rc_state) == ((((2 as i32)) as u32))) {
            if ((!((*(sde_enc)).cur_master).is_null()) && ((((*((*(sde_enc)).cur_master)).ops).is_autorefresh_enabled).is_some())) {
                autorefresh_enabled = ((((*((*(sde_enc)).cur_master)).ops).is_autorefresh_enabled).unwrap_unchecked())((*(sde_enc)).cur_master);
            }
            if autorefresh_enabled {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d not handling early wakeup since auto refresh is enabled\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                break '__lbl_end;
            }
            fps = ((*(sde_enc)).mode_info).frame_rate;
            frame_time_ms = (((1000 as i32)) as u32);
            { let mut __base: u32 = fps;
let mut __rem: u32 = (({ let __a: u64 = ((frame_time_ms) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
frame_time_ms = (({ let __a: u64 = ((frame_time_ms) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
            delay_ms = { let mut __UNIQUE_ID_x__757: u32 = (((((4 as i32)) as u32)).wrapping_mul(frame_time_ms));
let mut __UNIQUE_ID_y__758: u32 = min_duration;
{
    {
    }
}
(if ((__UNIQUE_ID_x__757) > (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
            delay_ms = { let mut __UNIQUE_ID_x__760: u32 = delay_ms;
let mut __UNIQUE_ID_y__761: u32 = max_duration;
{
    {
    }
}
(if ((__UNIQUE_ID_x__760) < (__UNIQUE_ID_y__761)) { __UNIQUE_ID_x__760 } else { __UNIQUE_ID_y__761 }) };
            if (!((sde_crtc_frame_pending((*(sde_enc)).crtc)) != 0)) {
                kthread_mod_delayed_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work), msecs_to_jiffies(delay_ms));
                idle_pc_duration = ((delay_ms) as i32);
            }
        } else {
            if (((*(sde_enc)).rc_state) == ((((4 as i32)) as u32))) {
                ret = _sde_encoder_resource_control_helper(drm_enc, ((1 as i32)) != 0);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sw_event:%d, rc in state %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_rc_early_wakeup\0".as_ptr()) as *const u8), (3302 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_early_wakeup\0".as_ptr()) as *const u8), (3305 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (60333 as i32), (3235823343 as u32));
                    break '__lbl_end;
                }
                _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
                kthread_mod_delayed_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work), msecs_to_jiffies((((192 as i32)) as u32)));
                idle_pc_duration = (192 as i32);
                idle_pc_duration = (192 as i32);
                (*(sde_enc)).rc_state = (((2 as i32)) as u32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_rc_early_wakeup\0".as_ptr()) as *const u8), (3332 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (*(sde_enc)).rc_state, (2 as i32), idle_pc_duration, (43690 as i32), (3235823343 as u32));
    } // label: end
    mutex_unlock((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3343
unsafe extern "C" fn sde_encoder_resource_control(mut drm_enc: *mut drm_encoder, mut sw_event: u32) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut ret: i32 = (0 as i32);
    let mut is_vid_mode: bool = ((0 as i32)) != 0;
    if (((((!(!(drm_enc).is_null()))) || ((!(!((*(drm_enc)).dev).is_null()))))) || ((!(!((*((*(drm_enc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder parameters, sw_event:%u\n\0".as_ptr()) as *const u8), ((b"sde_encoder_resource_control\0".as_ptr()) as *const u8), (3353 as i32), sw_event) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
    if sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32)) {
        is_vid_mode = ((1 as i32)) != 0;
    }
    if (((!((*(sde_enc)).idle_pc_enabled))) && (((((((((((sw_event) != ((((1 as i32)) as u32)))) && (((sw_event) != ((((4 as i32)) as u32)))))) && (((sw_event) != ((((5 as i32)) as u32)))))) && (((sw_event) != ((((3 as i32)) as u32)))))) && (((sw_event) != ((((2 as i32)) as u32))))))) {
        return (0 as i32);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d sw_event:%d, idle_pc:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (((*(sde_enc)).idle_pc_enabled) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_resource_control\0".as_ptr()) as *const u8), (3375 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (((*(sde_enc)).idle_pc_enabled) as i32), (*(sde_enc)).rc_state, (4369 as i32), (3235823343 as u32));
    match ((sw_event) as i128) {
        1 => '__kf_sw_1: {
            ret = _sde_encoder_rc_kickoff(drm_enc, sw_event, sde_enc, is_vid_mode);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret = _sde_encoder_rc_pre_stop(drm_enc, sw_event, sde_enc, is_vid_mode);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret = _sde_encoder_rc_stop(drm_enc, sw_event, sde_enc);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret = _sde_encoder_rc_pre_modeset(drm_enc, sw_event, sde_enc);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret = _sde_encoder_rc_post_modeset(drm_enc, sw_event, sde_enc);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret = _sde_encoder_rc_idle(drm_enc, sw_event, sde_enc, is_vid_mode);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret = _sde_encoder_rc_early_wakeup(drm_enc, sw_event, sde_enc, r#priv, is_vid_mode);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_resource_control\0".as_ptr()) as *const u8), (3404 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (60333 as i32), (3235823343 as u32));
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected sw_event: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_resource_control\0".as_ptr()) as *const u8), (3405 as i32), sw_event) };
            break '__kf_sw_1;
        },
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_resource_control\0".as_ptr()) as *const u8), (3410 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sw_event, (((*(sde_enc)).idle_pc_enabled) as i32), (*(sde_enc)).rc_state, (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 3414
unsafe extern "C" fn sde_encoder_virt_mode_switch(mut drm_enc: *mut drm_encoder, mut intf_mode: u32, mut adj_mode: *mut msm_display_mode) {
    let mut i: i32 = (0 as i32);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut poms_to_vid: bool = msm_is_mode_seamless_poms_to_vid(((adj_mode) as *const msm_display_mode));
    let mut poms_to_cmd: bool = msm_is_mode_seamless_poms_to_cmd(((adj_mode) as *const msm_display_mode));
    if poms_to_vid {
        ((*(sde_enc)).disp_info).curr_panel_mode = (((1 as i32)) as u32);
    } else {
        if poms_to_cmd {
            ((*(sde_enc)).disp_info).curr_panel_mode = (((2 as i32)) as u32);
        }
    }
    _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
    if ((((intf_mode) == ((((1 as i32)) as u32)))) && ((((poms_to_vid) as i32)) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d switch to video physical encoder\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_mode_switch\0".as_ptr()) as *const u8), (3435 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intf_mode, ((poms_to_cmd) as i32), ((poms_to_vid) as i32), (13107 as i32), (3235823343 as u32));
    } else {
        if ((((intf_mode) == ((((2 as i32)) as u32)))) && ((((poms_to_cmd) as i32)) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                }
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d switch to command physical encoder\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_mode_switch\0".as_ptr()) as *const u8), (3442 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intf_mode, ((poms_to_cmd) as i32), ((poms_to_vid) as i32), (17476 as i32), (3235823343 as u32));
        }
    }
}

// source line 3446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_connector(mut dev: *mut drm_device, mut drm_enc: *mut drm_encoder) -> *mut drm_connector {
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_search: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn_search = __v; __v }).is_null() {
        if (((*(conn_search)).encoder) == (drm_enc)) {
            conn = conn_search;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return conn;
}

// source line 3464
unsafe extern "C" fn _sde_encoder_virt_populate_hw_res(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms(drm_enc);
    let mut pp_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut qdss_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut dsc_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut vdc_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut request_hw: sde_rm_hw_request = core::mem::zeroed::<sde_rm_hw_request>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    (*(sde_enc)).cur_channel_cnt = (0 as u32);
    sde_rm_init_hw_iter((((&raw mut (pp_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((7 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (pp_iter))) as *mut sde_rm_hw_iter)))) {
                break '__kf_loop_1;
            }
            (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = to_sde_hw_pingpong((pp_iter).hw);
            { let __lp = ((&raw mut (*(sde_enc)).cur_channel_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if !(phys).is_null() {
                sde_rm_init_hw_iter((((&raw mut (qdss_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((13 as i32)) as u32));
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((1 as i32)))) { break '__kf_loop_3; }
                        if sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (qdss_iter))) as *mut sde_rm_hw_iter)) {
                            (*(phys)).hw_qdss = to_sde_hw_qdss((qdss_iter).hw);
                            break '__kf_loop_3;
                        }
                    }
                }
            }
        }
    }
    sde_rm_init_hw_iter((((&raw mut (dsc_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((10 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_4; }
            (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (dsc_iter))) as *mut sde_rm_hw_iter)))) {
                continue '__kf_loop_4;
            }
            (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize)) = to_sde_hw_dsc((dsc_iter).hw);
        }
    }
    sde_rm_init_hw_iter((((&raw mut (vdc_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((11 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_5; }
            (*((((&raw mut (*(sde_enc)).hw_vdc)) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_vdc);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (vdc_iter))) as *mut sde_rm_hw_iter)))) {
                continue '__kf_loop_5;
            }
            (*((((&raw mut (*(sde_enc)).hw_vdc)) as *mut *mut sde_hw_vdc)).wrapping_offset((i) as isize)) = to_sde_hw_vdc((vdc_iter).hw);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_6; }
            let mut pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
            let mut features: u64 = (0 as u64);
            if (!(!((*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_6;
            }
            (request_hw).id = (((*((*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize)))).idx) as i32);
            (request_hw).r#type = (((7 as i32)) as u32);
            if (!(sde_rm_request_hw_blk((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (request_hw))) as *mut sde_rm_hw_request)))) {
                break '__kf_loop_6;
            }
            pp = to_sde_hw_pingpong((request_hw).hw);
            features = ((((*(pp)).ops).get_hw_caps).unwrap_unchecked())(pp);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (features))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut (features))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                (*((((&raw mut (*(sde_enc)).hw_dsc_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = pp;
            } else {
                (*((((&raw mut (*(sde_enc)).hw_dsc_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
            }
        }
    }
}

// source line 3536
unsafe extern "C" fn sde_encoder_virt_modeset_rc(mut drm_enc: *mut drm_encoder, mut adj_mode: *mut drm_display_mode, mut msm_mode: *mut msm_display_mode, mut pre_modeset: bool) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut intf_mode: u32 = 0 as u32;
    let mut old_adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut ret: i32 = 0 as i32;
    let mut is_cmd_mode: bool = ((0 as i32)) != 0;
    let mut res_switch: bool = ((0 as i32)) != 0;
    if sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32)) {
        is_cmd_mode = ((1 as i32)) != 0;
    }
    if pre_modeset {
        if !((*(sde_enc)).cur_master).is_null() {
            old_adj_mode = (((&raw mut (*((*(sde_enc)).cur_master)).cached_mode)) as *mut drm_display_mode);
        }
        if ((!(old_adj_mode).is_null()) && ((((is_cmd_mode) as i32)) != 0)) {
            res_switch = (!(drm_mode_match(((old_adj_mode) as *const drm_display_mode), ((adj_mode) as *const drm_display_mode), (((1 as i32)) as u32))));
        }
        if (((((((res_switch) as i32)) != 0) && ((((((*(sde_enc)).disp_info).is_te_using_watchdog_timer) as i32)) != 0))) || ((((sde_encoder_is_cwb_disabling(drm_enc, (*(drm_enc)).crtc)) as i32)) != 0)) {
            ret = sde_encoder_wait_for_event(drm_enc, (((1 as i32)) as u32));
            if (((ret) != 0) && (((ret) != (((11 as i32)).wrapping_neg())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d wait for idle failed %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_modeset_rc\0".as_ptr()) as *const u8), (3563 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_modeset_rc\0".as_ptr()) as *const u8), (3564 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, (60333 as i32), (3235823343 as u32));
                return ret;
            }
        }
        (*(sde_enc)).mode_switch = (0 as u32);
        if !(old_adj_mode).is_null() {
            if (((((*(old_adj_mode)).vdisplay) as i32)) > ((((*(adj_mode)).vdisplay) as i32))) {
                { let __lp = ((&raw mut (*(sde_enc)).mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as u64)) as u32))); *__lp = __nv; __nv };
            } else {
                if (((((*(old_adj_mode)).vdisplay) as i32)) < ((((*(adj_mode)).vdisplay) as i32))) {
                    { let __lp = ((&raw mut (*(sde_enc)).mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
                } else {
                    if ((drm_mode_vrefresh(((old_adj_mode) as *const drm_display_mode))) > (drm_mode_vrefresh(((adj_mode) as *const drm_display_mode)))) {
                        { let __lp = ((&raw mut (*(sde_enc)).mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u32))); *__lp = __nv; __nv };
                    } else {
                        if ((drm_mode_vrefresh(((old_adj_mode) as *const drm_display_mode))) < (drm_mode_vrefresh(((adj_mode) as *const drm_display_mode)))) {
                            { let __lp = ((&raw mut (*(sde_enc)).mode_switch)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
                        }
                    }
                }
            }
        }
        intf_mode = sde_encoder_get_intf_mode(drm_enc);
        if (((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0) && ((((is_cmd_mode) as i32)) != 0)))) {
            ret = sde_encoder_resource_control(drm_enc, (((4 as i32)) as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sde resource control failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_modeset_rc\0".as_ptr()) as *const u8), (3591 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
                return ret;
            }
            sde_encoder_dce_disable(sde_enc);
        } else {
            if msm_is_mode_seamless_poms(((msm_mode) as *const msm_display_mode)) {
                _sde_encoder_modeset_helper_locked(drm_enc, (((4 as i32)) as u32));
                sde_encoder_virt_mode_switch(drm_enc, intf_mode, msm_mode);
            }
        }
    } else {
        if (((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0) && ((((is_cmd_mode) as i32)) != 0)))) {
            sde_encoder_resource_control((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((5 as i32)) as u32));
        } else {
            if msm_is_mode_seamless_poms(((msm_mode) as *const msm_display_mode)) {
                _sde_encoder_modeset_helper_locked(drm_enc, (((5 as i32)) as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 3620
unsafe extern "C" fn sde_encoder_virt_mode_set(mut drm_enc: *mut drm_encoder, mut mode: *mut drm_display_mode, mut adj_mode: *mut drm_display_mode) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    let mut num_lm: i32 = 0 as i32;
    let mut num_intf: i32 = 0 as i32;
    let mut num_pp_per_intf: i32 = 0 as i32;
    let mut primary_loopback: bool = ((0 as i32)) != 0;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3637 as i32)) };
        return;
    }
    if (!(sde_kms_power_resource_is_enabled((*(drm_enc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3642 as i32)) };
        return;
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3652 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    if (!(!((*(drm_enc)).crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3659 as i32)) };
        return;
    }
    (*(sde_enc)).crtc = (*(drm_enc)).crtc;
    sde_crtc = { {
}
((((((((*(drm_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = ((*(sde_crtc)).base).state;
    sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    primary_loopback = ((((((*(sde_crtc_state)).in_loopback_transition) as i32)) != 0) && ((!(sde_encoder_is_loopback_display(drm_enc)))));
    if (!(((((((*(sde_enc)).disp_info).intf_type) == ((15 as i32)))) && (((((*(sde_crtc_state)).cached_cwb_enc_mask) & (drm_encoder_mask(((drm_enc) as *const drm_encoder))))) != 0)))) {
        sde_crtc_set_qos_dirty((*(drm_enc)).crtc);
    }
    conn = sde_encoder_get_connector((*(sde_kms)).dev, drm_enc);
    if (!(!(conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to find attached connector\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3678 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    } else {
        if (!(!((*(conn)).state).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid connector state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3681 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return;
        }
    }
    if (!(sde_encoder_is_loopback_display(drm_enc))) {
        sde_connector_state_get_mode_info((*(conn)).state, (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info));
        sde_encoder_dce_set_bpp((*(sde_enc)).mode_info, (*(sde_enc)).crtc);
    }
    c_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d could not get connector state\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3692 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return;
    }
    kthread_cancel_delayed_work_sync((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work));
    msm_mode = (((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode);
    ret = sde_encoder_virt_modeset_rc(drm_enc, adj_mode, msm_mode, ((1 as i32)) != 0);
    if (ret) != 0 {
        return;
    }
    if ((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && ((sde_encoder_in_cont_splash(drm_enc)) != 0)) {
        sde_connector_set_vrr_params((*((*(sde_enc)).cur_master)).connector);
    }
    if ((((((*(sde_enc)).disp_info).intf_type) == ((15 as i32)))) && (((((*(sde_crtc_state)).cached_cwb_enc_mask) & (drm_encoder_mask(((drm_enc) as *const drm_encoder))))) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3712 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_crtc_state)).cwb_enc_mask, (*(sde_crtc_state)).cached_cwb_enc_mask, (3235823343 as u32));
        (*(sde_crtc_state)).cwb_enc_mask = (*(sde_crtc_state)).cached_cwb_enc_mask;
        sde_encoder_set_clone_mode(drm_enc, crtc_state);
        { let __lp = ((&raw mut (*(sde_crtc)).cached_encoder_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | (drm_encoder_mask(((drm_enc) as *const drm_encoder)))); *__lp = __nv; __nv };
    }
    ret = sde_rm_reserve((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), drm_enc, (*((*(drm_enc)).crtc)).state, (*(conn)).state, ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to reserve hw resources, %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3721 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return;
    }
    _sde_encoder_virt_populate_hw_res(drm_enc);
    num_lm = (((((*(sde_enc)).mode_info).topology).num_lm) as i32);
    num_intf = (((((*(sde_enc)).mode_info).topology).num_intf) as i32);
    num_pp_per_intf = { let __a: i32 = num_lm; let __b: i32 = num_intf; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    if (!((num_pp_per_intf) != 0)) {
        num_pp_per_intf = (1 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            let mut sde_conn: *mut sde_connector = { {
}
((((((((*((*(conn)).state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if !(phys).is_null() {
                if (!((*(sde_conn)).shared)) {
                    if (!(!((*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((((i).wrapping_mul(num_pp_per_intf))) as isize))).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid phys %d pp_per_intf %d\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3744 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, num_pp_per_intf) };
                        return;
                    }
                    (*(phys)).hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((((i).wrapping_mul(num_pp_per_intf))) as isize));
                }
                (*(phys)).connector = conn;
                if (((*(phys)).ops).mode_set).is_some() {
                    ((((*(phys)).ops).mode_set).unwrap_unchecked())(phys, mode, adj_mode, (((&raw mut (*(sde_crtc)).reinit_crtc_mixers)) as *mut bool));
                }
                if sde_encoder_is_loopback_display(drm_enc) {
                    (*(phys)).hw_ctl = sde_get_primary_ctl_in_lb(crtc_state);
                    if (!(!((*(phys)).hw_ctl).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d no valid ctl found\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_mode_set\0".as_ptr()) as *const u8), (3757 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        return;
                    }
                }
                if primary_loopback {
                    if (((*((*(phys)).hw_intf)).ops).bind_pingpong_blk).is_some() {
                        ((((*((*(phys)).hw_intf)).ops).bind_pingpong_blk).unwrap_unchecked())((*(phys)).hw_intf, ((1 as i32)) != 0, (*((*(phys)).hw_pp)).idx);
                    }
                    ((((*((*(phys)).hw_ctl)).ops).update_bitmask).unwrap_unchecked())((*(phys)).hw_ctl, (((7 as i32)) as u32), (*((*(phys)).hw_intf)).idx, ((1 as i32)) != 0);
                    if !((*((*(phys)).hw_pp)).merge_3d).is_null() {
                        ((((*((*(phys)).hw_ctl)).ops).update_bitmask).unwrap_unchecked())((*(phys)).hw_ctl, (((3 as i32)) as u32), (*((*((*(phys)).hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
                    }
                }
            }
        }
    }
    sde_encoder_virt_modeset_rc(drm_enc, adj_mode, msm_mode, ((0 as i32)) != 0);
}

// source line 3784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_idle_pc_enter(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_idle_pc_enter\0".as_ptr()) as *const u8), (3789 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_encoder_control_te(sde_enc, ((0 as i32)) != 0);
    if ((!((*(sde_enc)).cur_master).is_null()) && ((((*((*(sde_enc)).cur_master)).ops).idle_pc_cache_display_status).is_some())) {
        ((((*((*(sde_enc)).cur_master)).ops).idle_pc_cache_display_status).unwrap_unchecked())((*(sde_enc)).cur_master);
    }
}

// source line 3808
unsafe extern "C" fn _sde_encoder_input_connect(mut handler: *mut input_handler, mut dev: *mut input_dev, mut id: *const input_device_id) -> i32 {
    let mut handle: *mut input_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handle);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error_unregister: {
            rc = (0 as i32);
            handle = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut input_handle);
            if (!(!(handle).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(handle)).dev = dev;
            (*(handle)).handler = handler;
            (*(handle)).name = (*(handler)).name;
            rc = input_register_handle(handle);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] failed to register input handle\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_input_connect\0".as_ptr()) as *const u8), (3824 as i32)) };
                break '__lbl_error;
            }
            rc = input_open_device(handle);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] failed to open input device\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_input_connect\0".as_ptr()) as *const u8), (3830 as i32)) };
                break '__lbl_error_unregister;
            }
            return (0 as i32);
        } // label: error_unregister
        input_unregister_handle(handle);
    } // label: error
    kfree(((handle) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 3845
unsafe extern "C" fn _sde_encoder_input_disconnect(mut handle: *mut input_handle) {
    input_close_device(handle);
    input_unregister_handle(handle);
    kfree(((handle) as *const core::ffi::c_void));
}

// source line 3868
unsafe extern "C" fn _sde_encoder_input_handler_register(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut rc: i32 = 0 as i32;
    if (((!(sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32))))) || ((!((*(sde_enc)).input_event_enabled)))) {
        return;
    }
    if ((!((*(sde_enc)).input_handler).is_null()) && ((!(!((*((*(sde_enc)).input_handler)).private).is_null())))) {
        (*((*(sde_enc)).input_handler)).private = ((sde_enc) as *mut core::ffi::c_void);
        rc = input_register_handler((*(sde_enc)).input_handler);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]input_handler_register failed, rc= %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_input_handler_register\0".as_ptr()) as *const u8), (3885 as i32), rc) };
            kfree((((*(sde_enc)).input_handler) as *const core::ffi::c_void));
        }
    }
}

// source line 3891
unsafe extern "C" fn _sde_encoder_input_handler_unregister(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32))))) || ((!((*(sde_enc)).input_event_enabled)))) {
        return;
    }
    if ((!((*(sde_enc)).input_handler).is_null()) && (!((*((*(sde_enc)).input_handler)).private).is_null())) {
        input_unregister_handler((*(sde_enc)).input_handler);
        (*((*(sde_enc)).input_handler)).private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 3907
unsafe extern "C" fn _sde_encoder_input_handler(mut sde_enc: *mut sde_encoder_virt) -> i32 {
    let mut input_handler: *mut input_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_handler);
    let mut rc: i32 = (0 as i32);
    if !((*(sde_enc)).input_handler).is_null() {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d input_handle is active. unexpected\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_input_handler\0".as_ptr()) as *const u8), (3915 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    input_handler = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut input_handler);
    if (!(!(input_handler).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(input_handler)).event = Some(sde_encoder_input_event_handler);
    (*(input_handler)).connect = Some(_sde_encoder_input_connect);
    (*(input_handler)).disconnect = Some(_sde_encoder_input_disconnect);
    (*(input_handler)).name = ((b"sde\0".as_ptr()) as *const u8);
    (*(input_handler)).id_table = (((&raw const (sde_input_ids))) as *const input_device_id);
    (*(sde_enc)).input_handler = input_handler;
    return rc;
}

// source line 3934
unsafe extern "C" fn _sde_encoder_misr_reconfigure(mut sde_enc: *mut sde_encoder_virt) {
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_misr_reconfigure\0".as_ptr()) as *const u8), (3937 as i32)) };
        return;
    }
    if (atomic_read((((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        (*(sde_enc)).misr_reconfigure = ((1 as i32)) != 0;
    }
}

// source line 3945
unsafe extern "C" fn _sde_encoder_virt_enable_helper(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut is_ext_intf: bool = false;
    let mut intf_type: i32 = 0 as i32;
    let mut audio_core: i32 = 0 as i32;
    '__lbl_update_ppb: {
        sde_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
        is_ext_intf = ((0 as i32)) != 0;
        if (((((!(!(drm_enc).is_null()))) || ((!(!((*(drm_enc)).dev).is_null()))))) || ((!(!((*((*(drm_enc)).dev)).dev_private).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_virt_enable_helper\0".as_ptr()) as *const u8), (3955 as i32)) };
            return;
        }
        sde_kms = sde_encoder_get_kms(drm_enc);
        if (!(!(sde_kms).is_null())) {
            return;
        }
        sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid sde encoder/master\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
        if sde_encoder_is_loopback_display(drm_enc) {
            break '__lbl_update_ppb;
        }
        intf_type = ((*(sde_enc)).disp_info).intf_type;
        if ((((intf_type) == ((10 as i32)))) || (((intf_type) == ((11 as i32))))) {
            is_ext_intf = ((1 as i32)) != 0;
            audio_core = (if ((intf_type) == ((10 as i32))) { (1 as i32) } else { (0 as i32) });
        }
        if (((((((is_ext_intf) as i32)) != 0) && (!((*((*(sde_enc)).cur_master)).hw_mdptop).is_null()))) && ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).intf_audio_select).is_some())) {
            ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).intf_audio_select).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_mdptop, audio_core);
        }
        if ((((!((*((*(sde_enc)).cur_master)).hw_mdptop).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).reset_ubwc).is_some()))) && ((!(sde_in_trusted_vm(((sde_kms) as *const sde_kms)))))) {
            ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).reset_ubwc).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_mdptop, (*(sde_kms)).catalog);
        }
        if sde_encoder_has_dpu_ctl_op_sync(drm_enc) {
            if sde_encoder_phys_has_role_master_dpu_master_intf((*(sde_enc)).cur_master) {
                if ((!((*((*(sde_enc)).cur_master)).hw_mdptop).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).dpu_sync_intf_mux).is_some())) {
                    ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).dpu_sync_intf_mux).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_mdptop, (((((*((*((*(sde_enc)).cur_master)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32)))) as i32));
                }
                if ((!((*((*(sde_enc)).cur_master)).hw_mdptop).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).flush_sync_intf_mux).is_some())) {
                    ((((*((*((*(sde_enc)).cur_master)).hw_mdptop)).ops).flush_sync_intf_mux).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_mdptop, (((((*((*((*(sde_enc)).cur_master)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32)))) as i32));
                }
                if ((!((*((*(sde_enc)).cur_master)).hw_ctl).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_flush_sync).is_some())) {
                    ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_flush_sync).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_ctl, ((1 as i32)) != 0, ((1 as i32)) != 0);
                }
            } else {
                if sde_encoder_phys_has_role_slave_dpu_master_intf((*(sde_enc)).cur_master) {
                    if ((!((*((*(sde_enc)).cur_master)).hw_ctl).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_flush_sync).is_some())) {
                        ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_flush_sync).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_ctl, ((0 as i32)) != 0, ((1 as i32)) != 0);
                    }
                }
            }
        }
        if ((((!((*((*(sde_enc)).cur_master)).hw_ctl).is_null()) && ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_intf_cfg_v1).is_some()))) && ((!((*((*(sde_enc)).cur_master)).cont_splash_enabled)))) {
            ((((*((*((*(sde_enc)).cur_master)).hw_ctl)).ops).setup_intf_cfg_v1).unwrap_unchecked())((*((*(sde_enc)).cur_master)).hw_ctl, (((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1));
        }
        if !((*((*(sde_enc)).cur_master)).hw_ctl).is_null() {
            sde_fence_output_hw_fence_dir_write_init((*((*(sde_enc)).cur_master)).hw_ctl);
        }
        _sde_encoder_update_vsync_source(sde_enc, (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info));
        if (((*(sde_enc)).disp_info).vrr_caps).arp_support {
            sde_encoder_control_te(sde_enc, ((1 as i32)) != 0);
        }
    } // label: update_ppb
    if (!((sde_encoder_in_cont_splash(drm_enc)) != 0)) {
        _sde_encoder_update_ppb_size(drm_enc);
    }
    memset((((((&raw mut (*(sde_enc)).prv_conn_roi)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (*(sde_enc)).cur_conn_roi)) as *mut sde_rect)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    _sde_encoder_control_fal10_veto(drm_enc, ((1 as i32)) != 0);
    c_state = { {
}
((((((((*((*((*(sde_enc)).cur_master)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector state\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_virt_enable_helper\0".as_ptr()) as *const u8), (4050 as i32)) };
        return;
    }
    _sde_encoder_misr_reconfigure(sde_enc);
}

// source line 4061
unsafe extern "C" fn _sde_encoder_setup_dither(mut phys: *mut sde_encoder_phys) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dither_cfg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut len: u64 = (0 as u64);
    let mut topology: u32 = 0 as u32;
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut dsc: *mut msm_display_dsc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_dsc_info);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut hw_pp: *mut sde_hw_pingpong = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
    let mut bpp: u32 = 0 as u32;
    let mut bpc: u32 = 0 as u32;
    let mut num_lm: i32 = 0 as i32;
    if (((((((((!(!(phys).is_null()))) || ((!(!((*(phys)).connector).is_null()))))) || ((!(!((*(phys)).hw_pp).is_null()))))) || ((!((((*((*(phys)).hw_pp)).ops).setup_dither).is_some()))))) || ((!(!((*(phys)).parent).is_null())))) {
        return;
    }
    sde_kms = sde_encoder_get_kms((*(phys)).parent);
    if (!(!(sde_kms).is_null())) {
        return;
    }
    topology = ((sde_connector_get_topology_name((*(phys)).connector)) as u32);
    if ((((topology) == ((0 as u32)))) || (((((topology) == ((((10 as i32)) as u32)))) && ((((*(phys)).split_role) == ((((3 as i32)) as u32))))))) {
        return;
    }
    drm_enc = (*(phys)).parent;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    dsc = (((&raw mut (((*(sde_enc)).mode_info).comp_info).dsc_info)) as *mut msm_display_dsc_info);
    bpc = ((((*(dsc)).config).bits_per_component) as u32);
    bpp = ((((*(dsc)).config).bits_per_pixel) as u32);
    if ((((((bpp) == ((((10 as i32)) as u32)))) || (((bpc) == ((((10 as i32)) as u32)))))) || (((((*(sde_enc)).mode_info).bpp) == ((((30 as i32)) as u32))))) {
        num_lm = sde_rm_topology_get_num_lm((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), topology);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_lm))) { break '__kf_loop_1; }
                hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
                ((((*((*(phys)).hw_pp)).ops).setup_dither).unwrap_unchecked())(hw_pp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u64));
            }
        }
        return;
    }
    ret = sde_connector_get_dither_cfg((*(phys)).connector, (*((*(phys)).connector)).state, (((&raw mut (dither_cfg))) as *mut *mut core::ffi::c_void), (((&raw mut (len))) as *mut u64), (*(sde_enc)).idle_pc_restore);
    if (((ret) != 0) && (((ret) == (((61 as i32)).wrapping_neg())))) {
        return;
    }
    num_lm = sde_rm_topology_get_num_lm((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), topology);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_lm))) { break '__kf_loop_2; }
            hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            ((((*((*(phys)).hw_pp)).ops).setup_dither).unwrap_unchecked())(hw_pp, dither_cfg, len);
        }
    }
}

// source line 4122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_virt_restore(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_restore\0".as_ptr()) as *const u8), (4128 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"virt encoder has no master\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    memset((((((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    (*(sde_enc)).idle_pc_restore = ((1 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(!(phys).is_null())) {
                continue '__kf_loop_1;
            }
            if ((!((*(phys)).hw_ctl).is_null()) && ((((*((*(phys)).hw_ctl)).ops).clear_pending_flush).is_some())) {
                ((((*((*(phys)).hw_ctl)).ops).clear_pending_flush).unwrap_unchecked())((*(phys)).hw_ctl);
            }
            if ((((phys) != ((*(sde_enc)).cur_master))) && ((((*(phys)).ops).restore).is_some())) {
                ((((*(phys)).ops).restore).unwrap_unchecked())(phys);
            }
            _sde_encoder_setup_dither(phys);
        }
    }
    if (((*((*(sde_enc)).cur_master)).ops).restore).is_some() {
        ((((*((*(sde_enc)).cur_master)).ops).restore).unwrap_unchecked())((*(sde_enc)).cur_master);
    }
    _sde_encoder_virt_enable_helper(drm_enc);
    sde_encoder_control_te(sde_enc, ((1 as i32)) != 0);
}

// source line 4165
unsafe extern "C" fn sde_encoder_populate_encoder_phys(mut drm_enc: *mut drm_encoder, mut sde_enc: *mut sde_encoder_virt, mut msm_mode: *mut msm_display_mode) {
    let mut comp_info: *mut msm_compression_info = (((&raw mut ((*(sde_enc)).mode_info).comp_info)) as *mut msm_compression_info);
    let mut disp_info: *mut msm_display_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(!(phys).is_null())) {
                continue '__kf_loop_1;
            }
            (*(phys)).comp_type = (*(comp_info)).comp_type;
            (*(phys)).comp_ratio = (*(comp_info)).comp_ratio;
            (*(phys)).frame_trigger_mode = (*(sde_enc)).frame_trigger_mode;
            (*(phys)).poms_align_vsync = (*(disp_info)).poms_align_vsync;
            if (((*(phys)).comp_type) == ((((1 as i32)) as u32))) {
                (*(phys)).dsc_extra_pclk_cycle_cnt = ((((*(comp_info)).dsc_info).pclk_per_line) as u32);
                (*(phys)).dsc_extra_disp_width = ((*(comp_info)).dsc_info).extra_width;
                (*(phys)).dce_bytes_per_line = ((((((*(comp_info)).dsc_info).bytes_per_pkt).wrapping_mul(((*(comp_info)).dsc_info).pkt_per_line))) as u32);
            } else {
                if (((*(phys)).comp_type) == ((((2 as i32)) as u32))) {
                    (*(phys)).dce_bytes_per_line = ((((core::ptr::read_unaligned(((&raw mut (*((msm_compression_info::__fld_ptr_vdc_info(((comp_info) as *mut msm_compression_info))) as *mut msm_display_vdc_info)).bytes_per_pkt)) as *const i32)).wrapping_mul(core::ptr::read_unaligned(((&raw mut (*((msm_compression_info::__fld_ptr_vdc_info(((comp_info) as *mut msm_compression_info))) as *mut msm_display_vdc_info)).pkt_per_line)) as *const i32)))) as u32);
                }
            }
            if ((phys) != ((*(sde_enc)).cur_master)) {
                if (((((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) && ((((*(phys)).ops).restore).is_some())) {
                    ((((*(phys)).ops).restore).unwrap_unchecked())(phys);
                } else {
                    if (((*(phys)).ops).enable).is_some() {
                        ((((*(phys)).ops).enable).unwrap_unchecked())(phys);
                    }
                }
            }
            if (((((atomic_read((((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t)) as *const atomic_t))) != 0) && ((((*(phys)).ops).setup_misr).is_some()))) && ((((sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32))) as i32)) != 0)) {
                ((((*(phys)).ops).setup_misr).unwrap_unchecked())(phys, ((1 as i32)) != 0, (*(sde_enc)).misr_frame_count);
            }
        }
    }
    if (((((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) && ((((*((*(sde_enc)).cur_master)).ops).restore).is_some())) {
        ((((*((*(sde_enc)).cur_master)).ops).restore).unwrap_unchecked())((*(sde_enc)).cur_master);
    } else {
        if (((*((*(sde_enc)).cur_master)).ops).enable).is_some() {
            ((((*((*(sde_enc)).cur_master)).ops).enable).unwrap_unchecked())((*(sde_enc)).cur_master);
        }
    }
}

// source line 4224
unsafe extern "C" fn sde_encoder_off_work(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((816 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_off_work\0".as_ptr()) as *const u8), (4231 as i32)) };
        return;
    }
    drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_encoder_off_work\0".as_ptr()) as *const u8), (0 as i32));
    sde_encoder_idle_request(drm_enc);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_encoder_off_work\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4241
unsafe extern "C" fn sde_encoder_virt_enable(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut has_master_enc: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut cur_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    if (((!(!(drm_enc).is_null()))) || ((!(!((*(drm_enc)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4251 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(sde_kms_power_resource_is_enabled((*(drm_enc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4257 as i32)) };
        return;
    }
    if (!(!((*(sde_enc)).crtc).is_null())) {
        (*(sde_enc)).crtc = (*(drm_enc)).crtc;
    }
    cur_mode = (((&raw mut (*((*(((*(sde_enc)).base).crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4267 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(cur_mode)).hdisplay) as i32), (((*(cur_mode)).vdisplay) as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((((!(phys).is_null()) && ((((*(phys)).ops).is_master).is_some()))) && ((((((((*(phys)).ops).is_master).unwrap_unchecked())(phys)) as i32)) != 0)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d master is now idx %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i);
                    } else {
                        (0 as i32);
                    }
                }
                (*(sde_enc)).cur_master = phys;
                has_master_enc = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(has_master_enc)) {
        (*(sde_enc)).cur_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]virt encoder has no master! num_phys %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4282 as i32), i) };
        return;
    }
    _sde_encoder_input_handler_register(drm_enc);
    c_state = { {
}
((((((((*((*((*(sde_enc)).cur_master)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4289 as i32)) };
        return;
    }
    msm_mode = (((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode);
    if (((((((drm_crtc_state::__bf_get_connectors_changed((((*((*(drm_enc)).crtc)).state) as *const drm_crtc_state))) as i32)) != 0) && ((((sde_encoder_in_clone_mode(drm_enc)) as i32)) != 0))) || ((!((((((((msm_is_mode_seamless_vrr(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0))) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0)))))) {
        {
            memset((((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(sde_encoder_off_work);
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    ret = sde_encoder_resource_control(drm_enc, (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d sde resource control failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_enable\0".as_ptr()) as *const u8), (4305 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return;
    }
    if (((((sde_encoder_is_built_in_display(drm_enc)) as i32)) != 0) && ((((msm_is_mode_seamless_poms((((((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))) as i32)) != 0)) {
        drm_crtc_vblank_put((*(sde_enc)).crtc);
    }
    memset((((((&raw mut (*((*(sde_enc)).cur_master)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    sde_encoder_control_te(sde_enc, ((0 as i32)) != 0);
    sde_encoder_populate_encoder_phys(drm_enc, sde_enc, msm_mode);
    _sde_encoder_virt_enable_helper(drm_enc);
    sde_encoder_control_te(sde_enc, ((1 as i32)) != 0);
}

// source line 4324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_virt_reset(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms(drm_enc);
    let mut sde_crtc_state: *mut sde_crtc_state = { {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut i: i32 = (0 as i32);
    _sde_encoder_control_fal10_veto(drm_enc, ((0 as i32)) != 0);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize))).is_null() {
                (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).cont_splash_enabled = ((0 as i32)) != 0;
                (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
                (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
            }
            atomic_set((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t), (0 as i32));
        }
    }
    (*(sde_enc)).cur_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    (*(sde_enc)).crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    memset((((((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info)) as *mut core::ffi::c_void), (0 as i32), (928u64));
    (*(sde_crtc_state)).cached_cwb_enc_mask = (0 as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d encoder disabled\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_rm_release((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), drm_enc, ((0 as i32)) != 0);
}

// source line 4355
unsafe extern "C" fn _sde_encoder_helper_virt_disable(mut drm_enc: *mut drm_encoder) {
    let mut i: i32 = 0 as i32;
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(sde_encoder_in_clone_mode(drm_enc))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if ((((!(phys).is_null()) && ((((*(phys)).ops).disable_autorefresh).is_some()))) && ((((*(phys)).ops).wait_for_vsync_on_autorefresh_busy).is_some())) {
                    ((((*(phys)).ops).disable_autorefresh).unwrap_unchecked())(phys);
                    ((((*(phys)).ops).wait_for_vsync_on_autorefresh_busy).unwrap_unchecked())(phys);
                }
            }
        }
        sde_encoder_wait_for_event(drm_enc, (((1 as i32)) as u32));
    }
}

// source line 4377
unsafe extern "C" fn sde_encoder_virt_disable(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut intf_mode: u32 = 0 as u32;
    let mut drm_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4389 as i32)) };
        return;
    } else {
        if (!(!((*(drm_enc)).dev).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dev\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4392 as i32)) };
            return;
        } else {
            if (!(!((*((*(drm_enc)).dev)).dev_private).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dev_private\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4395 as i32)) };
                return;
            }
        }
    }
    if (!(sde_kms_power_resource_is_enabled((*(drm_enc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4400 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid cur_master\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4406 as i32)) };
        return;
    }
    sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        return;
    }
    c_state = { {
}
((((((((*((*((*(sde_enc)).cur_master)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4418 as i32)) };
        return;
    }
    intf_mode = sde_encoder_get_intf_mode(drm_enc);
    drm_crtc = (*(drm_enc)).crtc;
    r#priv = (((*((*(drm_crtc)).dev)).dev_private) as *mut msm_drm_private);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4427 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    _sde_encoder_helper_virt_disable(drm_enc);
    _sde_encoder_input_handler_unregister(drm_enc);
    sde_encoder_cancel_vrr_timers(drm_enc);
    if (!(sde_encoder_is_loopback_display(drm_enc))) {
        flush_delayed_work((((&raw mut (*(sde_conn)).status_work)) as *mut delayed_work));
    }
    if (((((sde_encoder_is_built_in_display(drm_enc)) as i32)) != 0) && ((((msm_is_mode_seamless_poms((((((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))) as i32)) != 0)) {
        drm_crtc_vblank_get((*(sde_enc)).crtc);
    }
    if ((((((*(sde_enc)).disp_info).display_type) == ((((1 as i32)) as u32)))) && (((((intf_mode) == ((((1 as i32)) as u32)))) || (((intf_mode) == ((((2 as i32)) as u32))))))) {
        sde_encoder_resource_control(drm_enc, (((2 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if ((!(phys).is_null()) && ((((*(phys)).ops).disable).is_some())) {
                    ((((*(phys)).ops).disable).unwrap_unchecked())(phys);
                }
            }
        }
    } else {
        sde_encoder_resource_control(drm_enc, (((1 as i32)) as u32));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if ((!(phys).is_null()) && ((((*(phys)).ops).disable).is_some())) {
                    ((((*(phys)).ops).disable).unwrap_unchecked())(phys);
                }
            }
        }
        sde_encoder_resource_control(drm_enc, (((2 as i32)) as u32));
    }
    if ((((!(drm_crtc).is_null()) && (((((*(sde_enc)).vblank_enabled) as i32)) != 0))) && ((!(msm_is_mode_seamless_poms((((((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode)))))) {
        drm_crtc_vblank_off(drm_crtc);
        kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((*(drm_crtc)).index) as isize))).worker)) as *mut kthread_worker));
    }
    if (!(sde_in_trusted_vm(((sde_kms) as *const sde_kms)))) {
        sde_encoder_dce_disable(sde_enc);
    }
    sde_encoder_resource_control(drm_enc, (((3 as i32)) as u32));
    if ((((((!((*(sde_enc)).cur_master).is_null()) && (!((*((*(sde_enc)).cur_master)).connector).is_null()))) && (!((*(sde_enc)).crtc).is_null()))) && ((((drm_crtc_state::__bf_get_active_changed((((*((*(sde_enc)).crtc)).state) as *const drm_crtc_state))) as i32)) != 0)) {
        ret = sde_rm_update_topology((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (*((*((*(sde_enc)).cur_master)).connector)).state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d RM failed to update topology, rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_disable\0".as_ptr()) as *const u8), (4497 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
            return;
        }
    }
    if (!(sde_encoder_in_clone_mode(drm_enc))) {
        sde_encoder_virt_reset(drm_enc);
    }
}

// source line 4506
unsafe extern "C" fn _trigger_encoder_hw_fences_override(mut sde_kms: *mut sde_kms, mut ctl: *mut sde_hw_ctl) {
    if ((((!(sde_kms).is_null()) && (((((*((*(sde_kms)).catalog)).hw_fence_rev) != 0) || (((((*((*(sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0))))) && ((((*(ctl)).ops).hw_fence_trigger_sw_override).is_some())) {
        ((((*(ctl)).ops).hw_fence_trigger_sw_override).unwrap_unchecked())(ctl);
    }
}

// source line 4515
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_phys_disable(mut phys_enc: *mut sde_encoder_phys, mut wb_enc: *mut sde_encoder_phys_wb) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut cfg: sde_ctl_flush_cfg = core::mem::zeroed::<sde_ctl_flush_cfg>();
    let mut hw_dsc: *mut sde_hw_dsc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
    let mut i: i32 = 0 as i32;
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((((*(phys_enc)).ops).is_master).is_some()) && ((((((((*(phys_enc)).ops).is_master).unwrap_unchecked())(phys_enc)) as i32)) != 0)) {
        _sde_encoder_cesta_update((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((4 as i32)) as u32));
    }
    ((((*(ctl)).ops).reset).unwrap_unchecked())(ctl);
    sde_encoder_helper_reset_mixers(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer));
    if !(wb_enc).is_null() {
        if (((*((*(wb_enc)).hw_wb)).ops).bind_pingpong_blk).is_some() {
            ((((*((*(wb_enc)).hw_wb)).ops).bind_pingpong_blk).unwrap_unchecked())((*(wb_enc)).hw_wb, ((0 as i32)) != 0, (*((*(phys_enc)).hw_pp)).idx);
            if (((*(ctl)).ops).update_bitmask).is_some() {
                ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (0 as u32), (((*((*(wb_enc)).hw_wb)).idx) as u32), ((1 as i32)) != 0);
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                if ((!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize))).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).bind_pingpong_blk).is_some())) {
                    ((((*((*(phys_enc)).hw_intf)).ops).bind_pingpong_blk).unwrap_unchecked())((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).hw_intf, ((0 as i32)) != 0, (*((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).hw_pp)).idx);
                    if (((*(ctl)).ops).update_bitmask).is_some() {
                        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).hw_intf)).idx, ((1 as i32)) != 0);
                    }
                }
            }
        }
    }
    if ((!((*(phys_enc)).hw_pp).is_null()) && ((((*((*(phys_enc)).hw_pp)).ops).reset_3d_mode).is_some())) {
        ((((*((*(phys_enc)).hw_pp)).ops).reset_3d_mode).unwrap_unchecked())((*(phys_enc)).hw_pp);
        if (((((*(ctl)).ops).update_bitmask).is_some()) && (!((*((*(phys_enc)).hw_pp)).merge_3d).is_null())) {
            ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((3 as i32)) as u32), (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx, ((1 as i32)) != 0);
        }
    }
    if ((((!((*(phys_enc)).hw_cdm).is_null()) && ((((*((*(phys_enc)).hw_cdm)).ops).bind_pingpong_blk).is_some()))) && (!((*(phys_enc)).hw_pp).is_null())) {
        ((((*((*(phys_enc)).hw_cdm)).ops).bind_pingpong_blk).unwrap_unchecked())((*(phys_enc)).hw_cdm, ((0 as i32)) != 0, (*((*(phys_enc)).hw_pp)).idx);
        if (((*(ctl)).ops).update_bitmask).is_some() {
            ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((4 as i32)) as u32), (*((*(phys_enc)).hw_cdm)).idx, ((1 as i32)) != 0);
        }
    }
    if ((((!((*(phys_enc)).hw_dnsc_blur).is_null()) && ((((*((*(phys_enc)).hw_dnsc_blur)).ops).bind_pingpong_blk).is_some()))) && (!((*(phys_enc)).hw_pp).is_null())) {
        ((((*((*(phys_enc)).hw_dnsc_blur)).ops).bind_pingpong_blk).unwrap_unchecked())((*(phys_enc)).hw_dnsc_blur, ((0 as i32)) != 0, (*((*(phys_enc)).hw_pp)).idx, (*(phys_enc)).in_clone_mode);
        if (((*(ctl)).ops).update_dnsc_blur_bitmask).is_some() {
            ((((*(ctl)).ops).update_dnsc_blur_bitmask).unwrap_unchecked())(ctl, (*((*(phys_enc)).hw_dnsc_blur)).idx, ((1 as i32)) != 0);
        }
    }
    if ((((((phys_enc) == ((*(sde_enc)).cur_master))) && (!((*(phys_enc)).hw_pp).is_null()))) && ((((*(ctl)).ops).reset_post_disable).is_some())) {
        ((((*(ctl)).ops).reset_post_disable).unwrap_unchecked())(ctl, (((&raw mut (*(phys_enc)).intf_cfg_v1)) as *mut sde_hw_intf_cfg_v1), (if !((*((*(phys_enc)).hw_pp)).merge_3d).is_null() { (*((*((*(phys_enc)).hw_pp)).merge_3d)).idx } else { (0 as u32) }));
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            hw_dsc = (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize));
            if ((!(hw_dsc).is_null()) && ((((*(hw_dsc)).ops).bind_pingpong_blk).is_some())) {
                ((((*(hw_dsc)).ops).bind_pingpong_blk).unwrap_unchecked())(hw_dsc, ((0 as i32)) != 0, (((14 as i32)) as u32));
                if (((*(ctl)).ops).update_bitmask).is_some() {
                    ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((1 as i32)) as u32), (*(hw_dsc)).idx, ((1 as i32)) != 0);
                }
            }
        }
    }
    _trigger_encoder_hw_fences_override((*(phys_enc)).sde_kms, ctl);
    sde_crtc_disable_cp_features(((*(sde_enc)).base).crtc);
    ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_flush_cfg));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_phys_disable\0".as_ptr()) as *const u8), (4603 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).pending_flush_mask, (3235823343 as u32));
    ((((*(ctl)).ops).trigger_flush).unwrap_unchecked())(ctl);
    ((((*(ctl)).ops).trigger_start).unwrap_unchecked())(ctl);
    ((((*(ctl)).ops).clear_pending_flush).unwrap_unchecked())(ctl);
}

// source line 4609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_phys_reset(mut phys_enc: *mut sde_encoder_phys) {
    let mut ctl: *mut sde_hw_ctl = (*(phys_enc)).hw_ctl;
    let mut cfg: sde_ctl_flush_cfg = core::mem::zeroed::<sde_ctl_flush_cfg>();
    ((((*(ctl)).ops).reset).unwrap_unchecked())(ctl);
    sde_encoder_helper_reset_mixers(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer));
    ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_flush_cfg));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_phys_reset\0".as_ptr()) as *const u8), (4617 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).pending_flush_mask, (3235823343 as u32));
    ((((*(ctl)).ops).trigger_flush).unwrap_unchecked())(ctl);
    ((((*(ctl)).ops).trigger_start).unwrap_unchecked())(ctl);
}

// source line 4622
unsafe extern "C" fn sde_encoder_get_intf(mut catalog: *mut sde_mdss_cfg, mut r#type: u32, mut controller_id: u32) -> u32 {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(catalog)).intf_count))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (*(catalog)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).r#type) == (r#type))) && (((((*((((&raw mut (*(catalog)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).controller_id) == (controller_id)))) {
                return ((*((((&raw mut (*(catalog)).intf)) as *mut sde_intf_cfg)).wrapping_offset((i) as isize))).id;
            }
        }
    }
    return (((13 as i32)) as u32);
}

// source line 4637
unsafe extern "C" fn sde_encoder_get_wb(mut catalog: *mut sde_mdss_cfg, mut r#type: u32, mut controller_id: u32) -> u32 {
    if ((controller_id) < ((*(catalog)).wb_count)) {
        return ((*((((&raw mut (*(catalog)).wb)) as *mut sde_wb_cfg)).wrapping_offset((controller_id) as isize))).id;
    }
    return (((5 as i32)) as u32);
}

// source line 4646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_hw_fence_status(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut hw_ctl: *mut sde_hw_ctl) {
    let mut start_timestamp: u64 = 0 as u64;
    let mut end_timestamp: u64 = 0 as u64;
    if (((((!(!(sde_kms).is_null()))) || ((!(!(hw_ctl).is_null()))))) || ((!(!((*(sde_kms)).hw_mdp).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid inputs\n\0".as_ptr()) as *const u8), ((b"sde_encoder_hw_fence_status\0".as_ptr()) as *const u8), (4652 as i32)) };
        return;
    }
    if ((((((((*(sde_kms)).debugfs_hw_fence) as u64)) & ((1 as u64)))) != 0) && ((((*((*(sde_kms)).hw_mdp)).ops).hw_fence_input_status).is_some())) {
        ((((*((*(sde_kms)).hw_mdp)).ops).hw_fence_input_status).unwrap_unchecked())((*(sde_kms)).hw_mdp, (((&raw mut (start_timestamp))) as *mut u64), (((&raw mut (end_timestamp))) as *mut u64));
        trace_sde_hw_fence_status(((*(crtc)).base).id, ((b"input\0".as_ptr()) as *mut u8), ((start_timestamp) as u32), ((end_timestamp) as u32));
    }
    if ((((((((*(sde_kms)).debugfs_hw_fence) as u64)) & ((2 as u64)))) != 0) && ((((*(hw_ctl)).ops).hw_fence_output_status).is_some())) {
        ((((*(hw_ctl)).ops).hw_fence_output_status).unwrap_unchecked())(hw_ctl, (((&raw mut (start_timestamp))) as *mut u64), (((&raw mut (end_timestamp))) as *mut u64));
        trace_sde_hw_fence_status(((*(crtc)).base).id, ((b"output\0".as_ptr()) as *mut u8), ((start_timestamp) as u32), ((end_timestamp) as u32));
    }
}

// source line 4675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_perf_uidle_status(mut sde_kms: *mut sde_kms, mut crtc: *mut drm_crtc) {
    let mut uidle: *mut sde_hw_uidle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_uidle);
    let mut cntr: sde_uidle_cntr = core::mem::zeroed::<sde_uidle_cntr>();
    let mut status: sde_uidle_status = core::mem::zeroed::<sde_uidle_status>();
    if (((((!(!(sde_kms).is_null()))) || ((!(!(crtc).is_null()))))) || ((!(!((*(sde_kms)).hw_uidle).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params %d %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_perf_uidle_status\0".as_ptr()) as *const u8), (4684 as i32), (((!(!(sde_kms).is_null()))) as i32), (((!(!(crtc).is_null()))) as i32)) };
        return;
    }
    if (!(((*((*(sde_kms)).catalog)).uidle_cfg).perf_cntr_en)) {
        return;
    }
    uidle = (*(sde_kms)).hw_uidle;
    if (((((((((*((*(sde_kms)).catalog)).uidle_cfg).debugfs_perf) as u64)) & ((2 as u64)))) != 0) && ((((*(uidle)).ops).uidle_get_status).is_some())) {
        ((((*(uidle)).ops).uidle_get_status).unwrap_unchecked())(uidle, (((&raw mut (status))) as *mut sde_uidle_status));
        trace_sde_perf_uidle_status(((*(crtc)).base).id, (status).uidle_danger_status_0, (status).uidle_danger_status_1, (status).uidle_safe_status_0, (status).uidle_safe_status_1, (status).uidle_idle_status_0, (status).uidle_idle_status_1, (status).uidle_fal_status_0, (status).uidle_fal_status_1, (status).uidle_status, (status).uidle_en_fal10);
    }
    if (((((((((*((*(sde_kms)).catalog)).uidle_cfg).debugfs_perf) as u64)) & ((2 as u64)))) != 0) && ((((*(uidle)).ops).uidle_get_status_ext1).is_some())) {
        ((((*(uidle)).ops).uidle_get_status_ext1).unwrap_unchecked())(uidle, (((&raw mut (status))) as *mut sde_uidle_status));
        trace_sde_perf_uidle_status_v1(((*(crtc)).base).id, (status).uidle_danger_status_2, (status).uidle_danger_status_3, (status).uidle_safe_status_2, (status).uidle_safe_status_3, (status).uidle_idle_status_2, (status).uidle_idle_status_3, (status).uidle_fal_status_2, (status).uidle_fal_status_3);
    }
    if (((((((((*((*(sde_kms)).catalog)).uidle_cfg).debugfs_perf) as u64)) & ((1 as u64)))) != 0) && ((((*(uidle)).ops).uidle_get_cntr).is_some())) {
        ((((*(uidle)).ops).uidle_get_cntr).unwrap_unchecked())(uidle, (((&raw mut (cntr))) as *mut sde_uidle_cntr));
        trace_sde_perf_uidle_cntr(((*(crtc)).base).id, (cntr).fal1_gate_cntr, (cntr).fal10_gate_cntr, (cntr).fal_wait_gate_cntr, (cntr).fal1_num_transitions_cntr, (cntr).fal10_num_transitions_cntr, (cntr).min_gate_cntr, (cntr).max_gate_cntr);
    }
}

// source line 4743
unsafe extern "C" fn sde_encoder_vblank_callback(mut drm_enc: *mut drm_encoder, mut phy_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut lock_flags: u64 = 0 as u64;
    let mut ts: i64 = (0 as i64);
    if (((((!(!(drm_enc).is_null()))) || ((!(!(phy_enc).is_null()))))) || ((!(!((*(phy_enc)).sde_kms).is_null())))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_vblank_callback\0".as_ptr()) as *const u8), (0 as i32));
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*((*(phy_enc)).sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*((*(phy_enc)).sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*((*(phy_enc)).sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ts = sde_encoder_calc_last_vsync_timestamp(drm_enc);
    }
    if (!((ts) != 0)) {
        ts = ktime_get();
    }
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(phy_enc)).last_vsync_timestamp = ts;
    if (((((*(phy_enc)).ops).is_master).is_some()) && ((((((((*(phy_enc)).ops).is_master).unwrap_unchecked())(phy_enc)) as i32)) != 0)) {
        atomic_inc((((&raw mut (*(sde_enc)).vsync_cnt)) as *mut atomic_t));
    }
    atomic_inc((((&raw mut (*(phy_enc)).vsync_cnt)) as *mut atomic_t));
    if ((((*(sde_enc)).crtc_vblank_cb).is_some()) && ((!((((*(sde_enc)).disp_info).vrr_caps).video_psr_support)))) {
        (((*(sde_enc)).crtc_vblank_cb).unwrap_unchecked())((*(sde_enc)).crtc_vblank_cb_data, ts);
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock), lock_flags);
    if (((*((*((*(phy_enc)).sde_kms)).catalog)).uidle_cfg).debugfs_perf) != 0 {
        sde_encoder_perf_uidle_status((*(phy_enc)).sde_kms, (*(sde_enc)).crtc);
    }
    if ((*((*(phy_enc)).sde_kms)).debugfs_hw_fence) != 0 {
        sde_encoder_hw_fence_status((*(phy_enc)).sde_kms, (*(sde_enc)).crtc, (*(phy_enc)).hw_ctl);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_vblank_callback\0".as_ptr()) as *const u8), (4788 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ktime_to_us(ts), atomic_read((((((&raw mut (*(sde_enc)).vsync_cnt)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_vblank_callback\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4792
unsafe extern "C" fn sde_encoder_empulse_callback(mut drm_enc: *mut drm_encoder, mut phy_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut lock_flags: u64 = 0 as u64;
    let mut ts: i64 = (0 as i64);
    if (((((!(!(drm_enc).is_null()))) || ((!(!(phy_enc).is_null()))))) || ((!(!((*(phy_enc)).sde_kms).is_null())))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_empulse_callback\0".as_ptr()) as *const u8), (0 as i32));
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    ts = sde_encoder_calc_last_empulse_timestamp(drm_enc);
    if (!((ts) != 0)) {
        ts = ktime_get();
    }
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(phy_enc)).last_vsync_timestamp = ts;
    atomic_inc((((&raw mut (*(phy_enc)).empulse_count)) as *mut atomic_t));
    if ((*(sde_enc)).crtc_vblank_cb).is_some() {
        (((*(sde_enc)).crtc_vblank_cb).unwrap_unchecked())((*(sde_enc)).crtc_vblank_cb_data, ts);
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock), lock_flags);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_empulse_callback\0".as_ptr()) as *const u8), (4820 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ktime_to_us(ts), atomic_read((((((&raw mut (*(phy_enc)).empulse_count)) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_empulse_callback\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4824
unsafe extern "C" fn sde_encoder_underrun_callback(mut drm_enc: *mut drm_encoder, mut phy_enc: *mut sde_encoder_phys) {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(phy_enc).is_null())) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_underrun_callback\0".as_ptr()) as *const u8), (0 as i32));
    atomic_inc((((&raw mut (*(phy_enc)).underrun_cnt)) as *mut atomic_t));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_underrun_callback\0".as_ptr()) as *const u8), (4837 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), atomic_read((((((&raw mut (*(phy_enc)).underrun_cnt)) as *mut atomic_t)) as *const atomic_t)), (*((*((*(drm_enc)).dev)).primary)).index, (3235823343 as u32));
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s underrun count %d!\n\0".as_ptr()) as *const u8), ((b"sde_encoder_underrun_callback\0".as_ptr()) as *const u8), (4840 as i32), (if !(drm_enc).is_null() { (*(drm_enc)).name } else { ((b"null\0".as_ptr()) as *mut u8) }), atomic_read((((((&raw mut (*(phy_enc)).underrun_cnt)) as *mut atomic_t)) as *const atomic_t))) };
    sde_conn = { {
}
((((((((*(phy_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if sde_encoder_is_dsi_display(drm_enc) {
        display = (((*(sde_conn)).display) as *mut dsi_display);
    }
    if ((!((*(sde_enc)).cur_master).is_null()) && ((((*((*(sde_enc)).cur_master)).ops).get_underrun_line_count).is_some())) {
        ((((*((*(sde_enc)).cur_master)).ops).get_underrun_line_count).unwrap_unchecked())((*(sde_enc)).cur_master);
    }
    trace_sde_encoder_underrun((if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((atomic_read((((((&raw mut (*(phy_enc)).underrun_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32));
    if ((!((*(phy_enc)).sde_kms).is_null()) && ((((*((*((*(phy_enc)).sde_kms)).catalog)).uidle_cfg).debugfs_perf) != 0)) {
        sde_encoder_perf_uidle_status((*(phy_enc)).sde_kms, (*(sde_enc)).crtc);
    }
    sde_dbg_ctrl(((b"sde_encoder_underrun_callback\0".as_ptr()) as *const u8), ((b"stop_ftrace\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    sde_dbg_ctrl(((b"sde_encoder_underrun_callback\0".as_ptr()) as *const u8), ((b"panic_underrun\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_underrun_callback\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_register_vblank_callback(mut drm_enc: *mut drm_encoder, mut vbl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, i64)>, mut vbl_data: *mut core::ffi::c_void) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut lock_flags: u64 = 0 as u64;
    let mut enable: bool = false;
    let mut i: i32 = 0 as i32;
    enable = ((if (vbl_cb).is_some() { (1 as i32) } else { (0 as i32) })) != 0;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_register_vblank_callback\0".as_ptr()) as *const u8), (4875 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d enable:%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_register_vblank_callback\0".as_ptr()) as *const u8), (4880 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (3235823343 as u32));
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(sde_enc)).crtc_vblank_cb = vbl_cb;
    (*(sde_enc)).crtc_vblank_cb_data = vbl_data;
    spin_unlock_irqrestore((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock), lock_flags);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(!(phys).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*(sde_enc)).disp_info).vrr_caps).vrr_support {
                if ((((((((*(sde_enc)).disp_info).vrr_caps).video_mrr_support) as i32)) != 0) && ((((*(phys)).ops).control_esync_vsync_irq).is_some())) {
                    ((((*(phys)).ops).control_esync_vsync_irq).unwrap_unchecked())(phys, enable, ((1 as i32)) != 0);
                } else {
                    if (((*(phys)).ops).control_empulse_irq).is_some() {
                        ((((*(phys)).ops).control_empulse_irq).unwrap_unchecked())(phys, enable);
                    }
                }
            } else {
                if (((*(phys)).ops).control_vblank_irq).is_some() {
                    ((((*(phys)).ops).control_vblank_irq).unwrap_unchecked())(phys, enable);
                }
            }
        }
    }
    (*(sde_enc)).vblank_enabled = enable;
}

// source line 4907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_register_frame_event_callback(mut drm_enc: *mut drm_encoder, mut frame_event_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, i64)>, mut crtc: *mut drm_crtc) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut lock_flags: u64 = 0 as u64;
    let mut enable: bool = ((if (frame_event_cb).is_some() { (1 as i32) } else { (0 as i32) })) != 0;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_register_frame_event_callback\0".as_ptr()) as *const u8), (4918 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_register_frame_event_callback\0".as_ptr()) as *const u8), (4922 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (0 as i32), (3235823343 as u32));
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(sde_enc)).crtc_frame_event_cb = frame_event_cb;
    ((*(sde_enc)).crtc_frame_event_cb_data).crtc = crtc;
    spin_unlock_irqrestore((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock), lock_flags);
}

// source line 4930
unsafe extern "C" fn sde_encoder_frame_done_callback(mut drm_enc: *mut drm_encoder, mut ready_phys: *mut sde_encoder_phys, mut event: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    let mut i: u32 = 0 as u32;
    let mut trigger: bool = ((1 as i32)) != 0;
    let mut is_cmd_mode: bool = ((0 as i32)) != 0;
    let mut topology: u32 = (0 as u32);
    let mut ts: i64 = (0 as i64);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param: sde_kms %pK, cur_master %pK\n\0".as_ptr()) as *const u8), ((b"sde_encoder_frame_done_callback\0".as_ptr()) as *const u8), (4944 as i32), sde_kms, (*(sde_enc)).cur_master) };
        return;
    }
    ((*(sde_enc)).crtc_frame_event_cb_data).connector = (*((*(sde_enc)).cur_master)).connector;
    if sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32)) {
        is_cmd_mode = ((1 as i32)) != 0;
    }
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((((event) as u64)) & ((16 as u64)))) != 0))) && ((!((((((event) as u64)) & ((6 as u64)))) != 0)))) {
        ts = sde_encoder_calc_last_vsync_timestamp(drm_enc);
    }
    if (!((ts) != 0)) {
        ts = ktime_get();
    }
    if (((((((((event) as u64)) & ((7 as u64)))) != 0) && ((((is_cmd_mode) as i32)) != 0))) && ((!(sde_encoder_check_ctl_done_support(drm_enc))))) {
        if !((*(ready_phys)).connector).is_null() {
            topology = ((sde_connector_get_topology_name((*(ready_phys)).connector)) as u32);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                if (((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize))) == (ready_phys)) {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_frame_done_callback\0".as_ptr()) as *const u8), (4979 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, atomic_read((((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t)) as *const atomic_t)), (3235823343 as u32));
                    if (!(atomic_add_unless((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t), (1 as i32), (2 as i32)))) {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_frame_done_callback\0".as_ptr()) as *const u8), (4984 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event, (*(ready_phys)).intf_idx, (60333 as i32), (3235823343 as u32));
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf idx:%d, event:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_frame_done_callback\0".as_ptr()) as *const u8), (4987 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ready_phys)).intf_idx, event) };
                        return;
                    }
                }
                if ((((topology) != ((((10 as i32)) as u32)))) && (((atomic_read((((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
                    trigger = ((0 as i32)) != 0;
                }
            }
        }
        if trigger {
            if ((*(sde_enc)).crtc_frame_event_cb).is_some() {
                (((*(sde_enc)).crtc_frame_event_cb).unwrap_unchecked())((((((&raw mut (*(sde_enc)).crtc_frame_event_cb_data)) as *mut sde_kms_frame_event_cb_data)) as *mut core::ffi::c_void), event, ts);
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                    atomic_add_unless((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
                }
            }
        }
    } else {
        if ((*(sde_enc)).crtc_frame_event_cb).is_some() {
            (((*(sde_enc)).crtc_frame_event_cb).unwrap_unchecked())((((((&raw mut (*(sde_enc)).crtc_frame_event_cb_data)) as *mut sde_kms_frame_event_cb_data)) as *mut core::ffi::c_void), event, ts);
        }
    }
}

// source line 5010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_idle_request(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_idle_request\0".as_ptr()) as *const u8), (5015 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_encoder_resource_control((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((6 as i32)) as u32));
    return (0 as i32);
}

// source line 5031
#[inline(always)]
unsafe extern "C" fn _sde_encoder_update_retire_txq(mut phys: *mut sde_encoder_phys, mut sde_kms: *mut sde_kms) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut line_count: i32 = 0 as i32;
    c_conn = { {
}
((((((((*(phys)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(c_conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\0".as_ptr()) as *const u8), ((b"_sde_encoder_update_retire_txq\0".as_ptr()) as *const u8), (5039 as i32)) };
        return;
    }
    line_count = (((if ((!((*((*(phys)).connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(phys)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((26 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if (*(c_conn)).hwfence_wb_retire_fences_enable {
        sde_fence_update_hw_fences_txq((*(c_conn)).retire_fence, ((0 as i32)) != 0, ((line_count) as u32), (*(sde_kms)).debugfs_hw_fence);
    }
}

// source line 5050
unsafe extern "C" fn sde_encoder_wait_for_esync_vsync(mut phys: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut empulse_irq_refcount: u32 = 0 as u32;
    let mut empulse_notification_sim: u32 = 0 as u32;
    let mut video_mrr_support: bool = ((0 as i32)) != 0;
    if (((!(!(phys).is_null()))) || ((!(!((*(phys)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_wait_for_esync_vsync\0".as_ptr()) as *const u8), (5058 as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(sde_encoder_check_curr_mode((*(phys)).parent, (((1 as i32)) as u32))))) || ((!((*(phys)).wait_esync_vsync_irq)))) {
        return;
    }
    video_mrr_support = (((*(sde_enc)).disp_info).vrr_caps).video_mrr_support;
    mutex_lock((*(phys)).vblank_ctl_lock);
    empulse_irq_refcount = ((atomic_read((((((&raw mut (*(phys)).empulse_irq_refcount)) as *mut atomic_t)) as *const atomic_t))) as u32);
    empulse_notification_sim = (((*(phys)).empulse_notification_sim) as u32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_wait_for_esync_vsync\0".as_ptr()) as *const u8), (5073 as i32), ((-1i128) as i32), ((video_mrr_support) as i32), empulse_notification_sim, empulse_irq_refcount, (3235823343 as u32));
    if (((((((video_mrr_support) as i32)) != 0) && ((empulse_notification_sim) != 0))) && (((empulse_irq_refcount) == ((((1 as i32)) as u32))))) {
        if (((*(phys)).ops).control_esync_vsync_irq).is_some() {
            ((((*(phys)).ops).control_esync_vsync_irq).unwrap_unchecked())(phys, ((0 as i32)) != 0, ((0 as i32)) != 0);
        }
        if (((*(phys)).ops).control_esync_vsync_irq).is_some() {
            ((((*(phys)).ops).control_esync_vsync_irq).unwrap_unchecked())(phys, ((1 as i32)) != 0, ((0 as i32)) != 0);
        }
    } else {
        if (((((video_mrr_support) as i32)) != 0) && (((empulse_irq_refcount) > ((((1 as i32)) as u32))))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_wait_for_esync_vsync\0".as_ptr()) as *const u8), (5084 as i32), ((-1i128) as i32), empulse_notification_sim, empulse_irq_refcount, (60333 as i32), (3235823343 as u32));
        }
    }
    if (((*(phys)).ops).control_esync_vsync_irq).is_some() {
        ((((*(phys)).ops).control_esync_vsync_irq).unwrap_unchecked())(phys, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    mutex_unlock((*(phys)).vblank_ctl_lock);
    sde_encoder_phys_vid_wait_for_esync_vsync(phys);
    if (((*(phys)).ops).control_esync_vsync_irq).is_some() {
        ((((*(phys)).ops).control_esync_vsync_irq).unwrap_unchecked())(phys, ((0 as i32)) != 0, ((1 as i32)) != 0);
    }
}

// source line 5099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_check_prog_fetch_region(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut mode_info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut cur_master: *mut sde_encoder_phys = (*(sde_enc)).cur_master;
    let mut disp_info: *mut msm_display_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut is_vid: bool = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    let mut intf_status: intf_status = { let mut __init: intf_status = core::mem::zeroed();
__init.is_en = (0 as u8);
__init };
    let mut u_bound: u32 = 0 as u32;
    let mut l_bound: u32 = 0 as u32;
    let mut line_count: u32 = 0 as u32;
    let mut qsync_mode: u32 = 0 as u32;
    let mut trial: u32 = (0 as u32);
    let mut porch_margin: u32 = (((20 as i32)) as u32);
    let mut max_trials: u32 = (((20 as i32)) as u32);
    if (((((((((((((*(disp_info)).intf_type) != ((16 as i32)))) || ((!(is_vid))))) || ((!(!((*(sde_enc)).cesta_client).is_null()))))) || ((!(!((*(cur_master)).hw_intf).is_null()))))) || ((!((((*((*(cur_master)).hw_intf)).ops).get_status).is_some()))))) || ((!((((*((*(cur_master)).hw_intf)).ops).get_line_count).is_some())))) {
        return;
    }
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    qsync_mode = (((if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    ((((*((*(cur_master)).hw_intf)).ops).get_status).unwrap_unchecked())((*(cur_master)).hw_intf, (((&raw mut (intf_status))) as *mut intf_status));
    if (((!((intf_status).is_prog_fetch_en))) || ((!((qsync_mode) != 0)))) {
        return;
    }
    l_bound = (((((*(mode_info)).vtotal).wrapping_sub((*(cur_master)).prog_fetch_start))).wrapping_sub(porch_margin));
    u_bound = (*(mode_info)).vtotal;
    line_count = (intf_status).line_count;
    if ((((line_count) < (l_bound))) || (((line_count) > (u_bound)))) {
        return;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            usleep_range((((20 as i32)) as u64), (((25 as i32)) as u64));
            line_count = ((((*((*(cur_master)).hw_intf)).ops).get_line_count).unwrap_unchecked())((*(cur_master)).hw_intf);
            { let __old = trial; let __nv = (__old).wrapping_add(1); trial = __nv; __old };
        }
        if !(((((((line_count) >= (l_bound))) && (((line_count) <= (u_bound))))) && (((trial) < (max_trials))))) { break '__kf_loop_1; }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_check_prog_fetch_region\0".as_ptr()) as *const u8), (5142 as i32), ((-1i128) as i32), line_count, l_bound, u_bound, (*(mode_info)).vtotal, (*(cur_master)).prog_fetch_start, (if ((trial) == (max_trials)) { (((60333 as i32)) as u32) } else { trial }), (3235823343 as u32));
}

// source line 5145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_post_commit_bl_sr_work(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        return;
    }
    if ((((*(sde_enc)).vrr_info).vhm_cmd_in_progress) != ((0 as u32))) {
        ((*(sde_enc)).vrr_info).vhm_cmd_in_progress = (((2 as i32)) as u32);
    }
    kthread_cancel_delayed_work_sync((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work));
}

// source line 5157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_complete_commit(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut phys_enc: *mut sde_encoder_phys = (*(sde_enc)).cur_master;
    let mut ctrl_cfg: sde_cesta_ctrl_cfg = { let mut __init: sde_cesta_ctrl_cfg = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
    let mut intf_ts: intf_timestamps = { let mut __init: intf_timestamps = core::mem::zeroed();
__init.panel_vsync_counter = (0 as u64);
__init };
    let mut req_flush: bool = ((0 as i32)) != 0;
    let mut req_scc: bool = ((0 as i32)) != 0;
    let mut is_cmd: bool = false;
    is_cmd = sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_complete_commit\0".as_ptr()) as *const u8), (5166 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_enc)).cesta_scc_override) as i32), (4369 as i32), (3235823343 as u32));
    if ((((!((*(sde_enc)).cesta_client).is_null()) && (((((*(sde_enc)).cesta_scc_override) as i32)) != 0))) && ((((*(phys_enc)).ops).cesta_ctrl_cfg).is_some())) {
        ((((*(phys_enc)).ops).cesta_ctrl_cfg).unwrap_unchecked())(phys_enc, (((&raw mut (ctrl_cfg))) as *mut sde_cesta_ctrl_cfg), (((&raw mut (req_flush))) as *mut bool), (((&raw mut (req_scc))) as *mut bool));
        sde_cesta_force_db_update((*(sde_enc)).cesta_client, (ctrl_cfg).auto_active_on_panic, (ctrl_cfg).req_mode, (ctrl_cfg).hw_sleep_enable, ((1 as i32)) != 0, is_cmd);
        (*(sde_enc)).cesta_scc_override = ((0 as i32)) != 0;
    }
    (*(sde_enc)).mode_switch = (0 as u32);
    _sde_encoder_cesta_update(drm_enc, (((2 as i32)) as u32));
    if ((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && ((((*(phys_enc)).ops).get_intf_ts).is_some())) {
        ((((*(phys_enc)).ops).get_intf_ts).unwrap_unchecked())(phys_enc, (((&raw mut (intf_ts))) as *mut intf_timestamps));
    }
}

// source line 5184
#[inline(always)]
unsafe extern "C" fn _sde_encoder_trigger_flush_helper(mut drm_enc: *mut drm_encoder, mut phys: *mut sde_encoder_phys, mut ctl: *mut sde_hw_ctl, mut c_conn: *mut sde_connector, mut is_vid_mode: bool, mut is_dp: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((((((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && ((!(((*((*((*(phys)).sde_kms)).catalog)).hw_fence_rev) != 0))))) || ((((((*(sde_enc)).disp_info).hwfence_sw_override_always) as i32)) != 0))) && ((((*(ctl)).ops).hw_fence_trigger_sw_override).is_some())) {
        ((((*(ctl)).ops).hw_fence_trigger_sw_override).unwrap_unchecked())(ctl);
    }
    if ((((((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && (((((*(phys)).esync_pc_exit) as i32)) != 0))) && ((!((((*(sde_enc)).vrr_info).vhm_cmd_in_progress) != 0))))) && ((((*(c_conn)).ops).avoid_cmd_transfer).is_some())) {
        ((((*(c_conn)).ops).avoid_cmd_transfer).unwrap_unchecked())((*(c_conn)).display, ((1 as i32)) != 0);
    }
    if ((((((((!((*(sde_enc)).cesta_client).is_null()) && (!((*(phys)).hw_intf).is_null()))) && ((((is_vid_mode) as i32)) != 0))) && ((((*(ctl)).ops).bitmask_has_bit).is_some()))) && ((((((((is_dp) as i32)) != 0) || ((((((((*(ctl)).ops).bitmask_has_bit).unwrap_unchecked())(ctl, (((6 as i32)) as u32), (*((*(phys)).hw_intf)).idx)) as i32)) != 0))) || ((((((((*(ctl)).ops).bitmask_has_bit).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*((*(phys)).hw_intf)).idx)) as i32)) != 0)))) {
        sde_cesta_poll_handshake((*(sde_enc)).cesta_client);
    }
    if sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32)) {
        sde_encoder_check_prog_fetch_region(drm_enc);
    }
    if ((((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0) && (((((*(phys)).wait_esync_vsync_irq) as i32)) != 0)) {
        sde_encoder_wait_for_esync_vsync(phys);
    }
}

// source line 5232
#[inline(always)]
unsafe extern "C" fn _sde_encoder_trigger_flush(mut drm_enc: *mut drm_encoder, mut phys: *mut sde_encoder_phys, mut extra_flush: *mut sde_ctl_flush_cfg, mut config_changed: bool) {
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut lock_flags: u64 = 0 as u64;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut pend_ret_fence_cnt: i32 = 0 as i32;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut is_dp: bool = false;
    let mut is_hdmi: bool = false;
    let mut is_vid_mode: bool = false;
    if (((!(!(drm_enc).is_null()))) || ((!(!(phys).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), drm_enc %d, phys_enc %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5247 as i32), (((!(!(drm_enc).is_null()))) as i32), (((!(!(phys).is_null()))) as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    c_conn = { {
}
((((((((*(phys)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(phys)).hw_pp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pingpong hw\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5255 as i32)) };
        return;
    }
    ctl = (*(phys)).hw_ctl;
    if (((!(!(ctl).is_null()))) || ((!((((*(phys)).ops).trigger_flush).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]missing ctl/trigger cb\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5261 as i32)) };
        return;
    }
    if (((*(phys)).split_role) == ((((4 as i32)) as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d skip flush pp%d ctl%d\n\0".as_ptr()) as *const u8), (if !({ {
}
((((((((*(phys)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) }).is_null() { (((*({ {
}
((((((((*(phys)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(ctl)).idx).wrapping_sub((1 as i32))));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    is_dp = ((!((*(phys)).hw_intf).is_null()) && ((((*((*((*(phys)).hw_intf)).cap)).r#type) == ((((10 as i32)) as u32)))));
    is_hdmi = ((!((*(phys)).hw_intf).is_null()) && ((((*((*((*(phys)).hw_intf)).cap)).r#type) == ((((3 as i32)) as u32)))));
    is_vid_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    _sde_encoder_trigger_flush_helper(drm_enc, phys, ctl, c_conn, is_vid_mode, is_dp);
    {
        {
            (1 as i32);
            lock_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((((((*(phys)).ops).is_master).is_some()) && ((((((((*(phys)).ops).is_master).unwrap_unchecked())(phys)) as i32)) != 0))) && ((((config_changed) as i32)) != 0)) {
        atomic_inc((((&raw mut (*(phys)).pending_retire_fence_cnt)) as *mut atomic_t));
        atomic_inc((((&raw mut (*(phys)).pending_ctl_start_cnt)) as *mut atomic_t));
    }
    pend_ret_fence_cnt = atomic_read((((((&raw mut (*(phys)).pending_retire_fence_cnt)) as *mut atomic_t)) as *const atomic_t));
    if (((((((is_dp) as i32)) != 0) || ((((is_hdmi) as i32)) != 0))) && ((((*(ctl)).ops).update_bitmask).is_some())) {
        if (((((((*(phys)).comp_type) == ((((1 as i32)) as u32)))) && (((*(phys)).comp_ratio) != 0))) && ((((*(c_conn)).ops).update_pps).is_some())) {
            ((((*(c_conn)).ops).update_pps).unwrap_unchecked())((*(phys)).connector, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (*(c_conn)).display);
        }
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((6 as i32)) as u32), (*((*(phys)).hw_intf)).idx, ((1 as i32)) != 0);
    }
    if (((((*(ctl)).ops).clear_flush_mask).is_some()) && (((((*(phys)).fence_error_handle_in_progress) as i32)) != 0)) {
        ((((*(ctl)).ops).clear_flush_mask).unwrap_unchecked())(ctl, ((0 as i32)) != 0);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5302 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
    }
    if ((((!(extra_flush).is_null()) && (((*(extra_flush)).pending_flush_mask) != 0))) && ((((*(ctl)).ops).update_pending_flush).is_some())) {
        ((((*(ctl)).ops).update_pending_flush).unwrap_unchecked())(ctl, extra_flush);
    }
    ((((*(phys)).ops).trigger_flush).unwrap_unchecked())(phys);
    spin_unlock_irqrestore((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock), lock_flags);
    if (((*(ctl)).ops).get_pending_flush).is_some() {
        let mut pending_flush: sde_ctl_flush_cfg = { let mut __init: sde_ctl_flush_cfg = core::mem::zeroed();
__init.pending_flush_mask = (0 as u32);
__init };
        ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (pending_flush))) as *mut sde_ctl_flush_cfg));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5319 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((*(ctl)).idx).wrapping_sub((1 as i32))), (pending_flush).pending_flush_mask, pend_ret_fence_cnt, (*((*((*(drm_enc)).dev)).primary)).index, (13107 as i32), (3235823343 as u32));
    } else {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_trigger_flush\0".as_ptr()) as *const u8), (5322 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(phys)).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((*(ctl)).idx).wrapping_sub((1 as i32))), pend_ret_fence_cnt, (*((*((*(drm_enc)).dev)).primary)).index, (17476 as i32), (3235823343 as u32));
    }
}

// source line 5330
#[inline(always)]
unsafe extern "C" fn _sde_encoder_trigger_start(mut phys: *mut sde_encoder_phys) {
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(phys).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_start\0".as_ptr()) as *const u8), (5336 as i32)) };
        return;
    }
    if (!(!((*(phys)).hw_pp).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid pingpong hw\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_start\0".as_ptr()) as *const u8), (5341 as i32)) };
        return;
    }
    if (!(!((*(phys)).parent).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parent\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_trigger_start\0".as_ptr()) as *const u8), (5346 as i32)) };
        return;
    }
    if (*(phys)).in_clone_mode {
        return;
    }
    ctl = (*(phys)).hw_ctl;
    sde_enc = { {
}
((((((((*(phys)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((*(phys)).split_role) == ((((4 as i32)) as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d skip start pp%d ctl%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(ctl)).idx).wrapping_sub((1 as i32))));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (((((*(phys)).ops).trigger_start).is_some()) && ((((*(phys)).enable_state) != ((((1 as i32)) as u32))))) {
        ((((*(phys)).ops).trigger_start).unwrap_unchecked())(phys);
    }
}

// source line 5368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_trigger_flush(mut phys_enc: *mut sde_encoder_phys) {
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_trigger_flush\0".as_ptr()) as *const u8), (5373 as i32)) };
        return;
    }
    ctl = (*(phys_enc)).hw_ctl;
    if ((!(ctl).is_null()) && ((((*(ctl)).ops).trigger_flush).is_some())) {
        ((((*(ctl)).ops).trigger_flush).unwrap_unchecked())(ctl);
    }
}

// source line 5382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_trigger_start(mut phys_enc: *mut sde_encoder_phys) {
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_trigger_start\0".as_ptr()) as *const u8), (5387 as i32)) };
        return;
    }
    ctl = (*(phys_enc)).hw_ctl;
    if ((!(ctl).is_null()) && ((((*(ctl)).ops).trigger_start).is_some())) {
        ((((*(ctl)).ops).trigger_start).unwrap_unchecked())(ctl);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_trigger_start\0".as_ptr()) as *const u8), (5394 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), (*((*((*((*(phys_enc)).parent)).dev)).primary)).index, (3235823343 as u32));
    }
}

// source line 5398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_hw_reset(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_con: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_con_disp: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut rc: i32 = 0 as i32;
    if (!(!(phys_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_hw_reset\0".as_ptr()) as *const u8), (5407 as i32)) };
        return;
    }
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    ctl = (*(phys_enc)).hw_ctl;
    if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).reset).is_some())))) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d ctl %d reset\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctl)).idx);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_hw_reset\0".as_ptr()) as *const u8), (5417 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctl)).idx, (3235823343 as u32));
    if (((((((*(phys_enc)).ops).is_master).is_some()) && ((((((((*(phys_enc)).ops).is_master).unwrap_unchecked())(phys_enc)) as i32)) != 0))) && (!((*(phys_enc)).connector).is_null())) {
        sde_con = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        sde_con_disp = (if !((*(phys_enc)).connector).is_null() { (*({ {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).display } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) });
        if (((*(sde_con)).ops).soft_reset).is_some() {
            rc = ((((*(sde_con)).ops).soft_reset).unwrap_unchecked())(sde_con_disp);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d connector soft reset failure\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_hw_reset\0".as_ptr()) as *const u8), (5428 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                sde_dbg_dump((0 as u32), ((b"sde_encoder_helper_hw_reset\0".as_ptr()) as *const u8), (((16777215 as i32)) as u64), ((b"panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        }
    }
    (*(phys_enc)).enable_state = (((4 as i32)) as u32);
}

// source line 5437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_update_out_fence_txq(mut sde_enc: *mut sde_encoder_virt, mut is_vid: bool) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_update_out_fence_txq\0".as_ptr()) as *const u8), (5443 as i32), (((!(!(sde_enc).is_null()))) as i32)) };
        return;
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_update_out_fence_txq\0".as_ptr()) as *const u8), (5448 as i32)) };
        return;
    }
    sde_crtc = { {
}
((((((((*(sde_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_update_out_fence_txq\0".as_ptr()) as *const u8), (5454 as i32), ((-1i128) as i32), (if !((*(sde_enc)).crtc).is_null() { ((*((*(sde_enc)).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_vid) as i32), (3235823343 as u32));
    sde_fence_update_hw_fences_txq((*(sde_crtc)).output_fence, is_vid, (0 as u32), (if !(sde_kms).is_null() { (*(sde_kms)).debugfs_hw_fence } else { (0 as u32) }));
}

// source line 5459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_get_bw_update_time_lines(mut sde_enc: *mut sde_encoder_virt) -> u32 {
    let mut mode_info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut fps: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut line_time_ns: u64 = 0 as u64;
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_get_bw_update_time_lines\0".as_ptr()) as *const u8), (5469 as i32)) };
        return (0 as u32);
    }
    mode = (((&raw mut (*((*((*(sde_enc)).crtc)).state)).mode)) as *mut drm_display_mode);
    fps = sde_encoder_get_fps((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!((fps) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fps not set\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_get_bw_update_time_lines\0".as_ptr()) as *const u8), (5476 as i32)) };
        return (0 as u32);
    }
    if sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((2 as i32)) as u32)) {
        height = (((*(mode)).vdisplay) as u32);
    } else {
        height = (*(mode_info)).vtotal;
    }
    line_time_ns = (({ let __a: i64 = (((((1000000000 as i64)).wrapping_add(((((fps).wrapping_mul(height))) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ((((fps).wrapping_mul(height))) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    return (({ let __a: u64 = (((((((*((*(sde_kms)).catalog)).max_bw_upvote_threshold_ns) as u64)).wrapping_add(line_time_ns))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = line_time_ns; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
}

// source line 5490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_calc_vsync_count(mut drm_enc: *mut drm_encoder, mut vtotal: u32, mut vrefresh: u32) -> u32 {
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms(drm_enc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut vsync_hz: u32 = 0 as u32;
    let mut vsync_count: u32 = (0 as u32);
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_calc_vsync_count\0".as_ptr()) as *const u8), (5497 as i32)) };
        return (0 as u32);
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    vsync_hz = ((sde_power_clk_get_rate((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((b"vsync_clk\0".as_ptr()) as *mut u8))) as u32);
    if (((((!((vsync_hz) != 0))) || ((!((vtotal) != 0))))) || ((!((vrefresh) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params - vsync_hz:%u, vtotal:%u, vrefresh:%u\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_calc_vsync_count\0".as_ptr()) as *const u8), (5506 as i32), vsync_hz, vtotal, vrefresh) };
        return (0 as u32);
    }
    vsync_count = { let __a: u32 = vsync_hz; let __b: u32 = ((vtotal).wrapping_mul(vrefresh)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return vsync_count;
}

// source line 5526
unsafe extern "C" fn _sde_encoder_kickoff_phys(mut sde_enc: *mut sde_encoder_virt, mut config_changed: bool) {
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut i: u32 = 0 as u32;
    let mut pending_flush: sde_ctl_flush_cfg = core::mem::zeroed::<sde_ctl_flush_cfg>();
    let mut pending_kickoff_cnt: u32 = 0 as u32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut crtc_misr_info: sde_crtc_misr_info = core::mem::zeroed::<sde_crtc_misr_info>();
    let mut is_regdma_blocking: bool = false;
    let mut is_vid_mode: bool = false;
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut scc_status: sde_cesta_scc_status = core::mem::zeroed::<sde_cesta_scc_status>();
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut topology: u32 = 0 as u32;
    let mut phys__1: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    '__lbl_handle_elevated_ahb_vote: {
        pending_flush = { let mut __init: sde_ctl_flush_cfg = core::mem::zeroed();
__init.pending_flush_mask = (0 as u32);
__init };
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        crtc_misr_info = { let mut __init: sde_crtc_misr_info = core::mem::zeroed();
__init.misr_enable = ((0 as i32)) != 0;
__init.misr_frame_count = (0 as u32);
__init };
        is_regdma_blocking = ((0 as i32)) != 0;
        is_vid_mode = ((0 as i32)) != 0;
        scc_status = { let mut __init: sde_cesta_scc_status = core::mem::zeroed();
__init.frame_region = (0 as u32);
__init };
        if (!(!(sde_enc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_kickoff_phys\0".as_ptr()) as *const u8), (5542 as i32)) };
            return;
        }
        sde_crtc = { {
}
((((((((*(sde_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        phys_enc = (*(sde_enc)).cur_master;
        if ((!(sde_crtc).is_null()) && ((((*(sde_crtc)).input_fence_status) < ((0 as i32))))) {
            if (!(sde_encoder_in_clone_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)))) {
                (*(sde_crtc)).input_fence_status = (0 as i32);
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_kickoff_phys\0".as_ptr()) as *const u8), (5555 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((sde_encoder_in_clone_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))) as i32), (*(sde_crtc)).input_fence_status, (3235823343 as u32));
            break '__lbl_handle_elevated_ahb_vote;
        }
        if sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32)) {
            is_vid_mode = ((1 as i32)) != 0;
        }
        is_regdma_blocking = (((((is_vid_mode) as i32)) != 0) || ((((_sde_encoder_is_autorefresh_enabled(sde_enc)) as i32)) != 0));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                topology = (0 as u32);
                if (((!(!(phys).is_null()))) || ((((*(phys)).enable_state) == ((((1 as i32)) as u32))))) {
                    continue '__kf_loop_1;
                }
                ctl = (*(phys)).hw_ctl;
                if (!(!(ctl).is_null())) {
                    continue '__kf_loop_1;
                }
                if !((*(phys)).connector).is_null() {
                    topology = ((sde_connector_get_topology_name((*(phys)).connector)) as u32);
                }
                if (((!((((*(phys)).ops).needs_single_flush).is_some()))) || ((!(((((*(phys)).ops).needs_single_flush).unwrap_unchecked())(phys))))) {
                    if (((((config_changed) as i32)) != 0) && ((((*(ctl)).ops).reg_dma_flush).is_some())) {
                        ((((*(ctl)).ops).reg_dma_flush).unwrap_unchecked())(ctl, is_regdma_blocking);
                    }
                    _sde_encoder_trigger_flush((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), phys, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_ctl_flush_cfg), config_changed);
                } else {
                    if (((*(ctl)).ops).get_pending_flush).is_some() {
                        ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (pending_flush))) as *mut sde_ctl_flush_cfg));
                    }
                }
            }
        }
        if ((((pending_flush).pending_flush_mask) != 0) && (!((*(sde_enc)).cur_master).is_null())) {
            ctl = (*((*(sde_enc)).cur_master)).hw_ctl;
            if (((((config_changed) as i32)) != 0) && ((((*(ctl)).ops).reg_dma_flush).is_some())) {
                ((((*(ctl)).ops).reg_dma_flush).unwrap_unchecked())(ctl, is_regdma_blocking);
            }
            _sde_encoder_trigger_flush((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (*(sde_enc)).cur_master, (((&raw mut (pending_flush))) as *mut sde_ctl_flush_cfg), config_changed);
        }
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                phys__1 = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if (((!(!(phys__1).is_null()))) || ((((*(phys__1)).enable_state) == ((((1 as i32)) as u32))))) {
                    continue '__kf_loop_2;
                }
                if (((!((((*(phys__1)).ops).needs_single_flush).is_some()))) || ((!(((((*(phys__1)).ops).needs_single_flush).unwrap_unchecked())(phys__1))))) {
                    pending_kickoff_cnt = ((sde_encoder_phys_inc_pending(phys__1)) as u32);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_kickoff_phys\0".as_ptr()) as *const u8), (5614 as i32), ((-1i128) as i32), pending_kickoff_cnt, (13107 as i32), (3235823343 as u32));
                } else {
                    pending_kickoff_cnt = ((sde_encoder_phys_inc_pending(phys__1)) as u32);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_kickoff_phys\0".as_ptr()) as *const u8), (5619 as i32), ((-1i128) as i32), pending_kickoff_cnt, (pending_flush).pending_flush_mask, (17476 as i32), (3235823343 as u32));
                }
            }
        }
        if (atomic_read((((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            sde_encoder_misr_configure((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), ((1 as i32)) != 0, (*(sde_enc)).misr_frame_count);
        }
        sde_crtc_get_misr_info((*(sde_enc)).crtc, (((&raw mut (crtc_misr_info))) as *mut sde_crtc_misr_info));
        if ((((((((crtc_misr_info).misr_enable) as i32)) != 0) && (!(sde_crtc).is_null()))) && (((((*(sde_crtc)).misr_reconfigure) as i32)) != 0)) {
            sde_crtc_misr_setup((*(sde_enc)).crtc, ((1 as i32)) != 0, (crtc_misr_info).misr_frame_count);
            (*(sde_crtc)).misr_reconfigure = ((0 as i32)) != 0;
        }
        _sde_encoder_trigger_start((*(sde_enc)).cur_master);
        if !((*(sde_enc)).cesta_client).is_null() {
            sde_cesta_get_status((*(sde_enc)).cesta_client, (((&raw mut (scc_status))) as *mut sde_cesta_scc_status));
        }
    } // label: handle_elevated_ahb_vote
    if (*(sde_enc)).elevated_ahb_vote {
        sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
        r#priv = (((*(((*(sde_enc)).base).dev)).dev_private) as *mut msm_drm_private);
        if ((sde_kms) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms))) {
            sde_power_scale_reg_bus((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (((1 as i32)) as u32), ((0 as i32)) != 0);
        }
        (*(sde_enc)).elevated_ahb_vote = ((0 as i32)) != 0;
    }
}

// source line 5654
unsafe extern "C" fn _sde_encoder_ppsplit_swap_intf_for_right_only_update(mut drm_enc: *mut drm_encoder, mut affected_displays: *mut u64, mut num_active_phys: i32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut topology: u32 = 0 as u32;
    let mut is_right_only: bool = false;
    if (((!(!(drm_enc).is_null()))) || ((!(!(affected_displays).is_null())))) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    master = (*(sde_enc)).cur_master;
    if (((!(!(master).is_null()))) || ((!(!((*(master)).connector).is_null())))) {
        return;
    }
    topology = ((sde_connector_get_topology_name((*(master)).connector)) as u32);
    if ((topology) != ((((10 as i32)) as u32))) {
        return;
    }
    is_right_only = (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && (((((affected_displays) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), ((affected_displays) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), ((affected_displays) as *const u64))) as i32) })) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && (((((affected_displays) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), ((affected_displays) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), ((affected_displays) as *const u64))) as i32) })) != 0));
    if (((((is_right_only) as i32)) != 0) && ((!((*(sde_enc)).intfs_swapped)))) {
        {
            let mut __tmp: u32 = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx;
            (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx;
            (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx = __tmp;
        }
        (*(sde_enc)).intfs_swapped = ((1 as i32)) != 0;
    } else {
        if (((!(is_right_only))) && (((((*(sde_enc)).intfs_swapped) as i32)) != 0)) {
            {
                let mut __tmp: u32 = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx;
                (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx = (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx;
                (*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx = __tmp;
            }
            (*(sde_enc)).intfs_swapped = ((0 as i32)) != 0;
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d right_only %d swapped %d phys0->intf%d, phys1->intf%d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_right_only) as i32), (((*(sde_enc)).intfs_swapped) as i32), (((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_ppsplit_swap_intf_for_right_only_update\0".as_ptr()) as *const u8), (5706 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_right_only) as i32), (((*(sde_enc)).intfs_swapped) as i32), (((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).intf_idx).wrapping_sub((((1 as i32)) as u32))), (((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((1 as i32)) as isize)))).intf_idx).wrapping_sub((((1 as i32)) as u32))), (*(affected_displays)), (3235823343 as u32));
    if ((num_active_phys) == ((1 as i32))) {
        (*(affected_displays)) = (1 as u64);
    }
}

// source line 5713
unsafe extern "C" fn _sde_encoder_update_master(mut drm_enc: *mut drm_encoder, mut params: *mut sde_encoder_kickoff_params) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    let mut num_active_phys: i32 = 0 as i32;
    let mut master_assigned: bool = ((0 as i32)) != 0;
    if (((!(!(drm_enc).is_null()))) || ((!(!(params).is_null())))) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((*(sde_enc)).num_phys_encs) <= ((((1 as i32)) as u32))) {
        return;
    }
    if (*(sde_enc)).dpu_ctl_op_sync {
        return;
    }
    num_active_phys = ((hweight_long((*(params)).affected_displays)) as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d affected_displays 0x%lx num_active_phys %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(params)).affected_displays, num_active_phys);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_master\0".as_ptr()) as *const u8), (5739 as i32), (4 as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(params)).affected_displays, num_active_phys, (3235823343 as u32));
    _sde_encoder_ppsplit_swap_intf_for_right_only_update(drm_enc, (((&raw mut (*(params)).affected_displays)) as *mut u64), num_active_phys);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut prv_role: u32 = 0 as u32;
            let mut new_role: u32 = 0 as u32;
            let mut active: bool = ((0 as i32)) != 0;
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (((((!(!(phys).is_null()))) || ((!((((*(phys)).ops).update_split_role).is_some()))))) || ((!(!((*(phys)).hw_pp).is_null())))) {
                continue '__kf_loop_1;
            }
            active = (((generic_test_bit(((i) as u64), (((((&raw mut (*(params)).affected_displays)) as *mut u64)) as *const u64))) as i32)) != 0;
            prv_role = (*(phys)).split_role;
            if (((((active) as i32)) != 0) && (((num_active_phys) == ((1 as i32))))) {
                new_role = (0 as u32);
            } else {
                if (((((active) as i32)) != 0) && ((!(master_assigned)))) {
                    new_role = (((1 as i32)) as u32);
                } else {
                    if active {
                        new_role = (((3 as i32)) as u32);
                    } else {
                        new_role = (((4 as i32)) as u32);
                    }
                }
            }
            ((((*(phys)).ops).update_split_role).unwrap_unchecked())(phys, new_role);
            if ((((new_role) == ((0 as u32)))) || (((new_role) == ((((1 as i32)) as u32))))) {
                (*(sde_enc)).cur_master = phys;
                master_assigned = ((1 as i32)) != 0;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d pp %d role prv %d new %d active %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), prv_role, (*(phys)).split_role, ((active) as i32));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_update_master\0".as_ptr()) as *const u8), (5776 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(params)).affected_displays, (((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32))), prv_role, (*(phys)).split_role, ((active) as i32), num_active_phys, (3235823343 as u32));
        }
    }
}

// source line 5780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_check_curr_mode(mut drm_enc: *mut drm_encoder, mut mode: u32) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_check_curr_mode\0".as_ptr()) as *const u8), (5786 as i32)) };
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
    return (((*(disp_info)).curr_panel_mode) == (mode));
}

// source line 5796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_trigger_kickoff_pending(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: u32 = 0 as u32;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    '__lbl_end: {
        if (!(!(drm_enc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_trigger_kickoff_pending\0".as_ptr()) as *const u8), (5804 as i32)) };
            return;
        }
        sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if !((*(sde_enc)).cesta_client).is_null() {
            break '__lbl_end;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if ((((((!(phys).is_null()) && (!((*(phys)).hw_ctl).is_null()))) && (((phys) == ((*(sde_enc)).cur_master))))) && ((((sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32))) as i32)) != 0)) {
                    ctl = (*(phys)).hw_ctl;
                    if (((*(ctl)).ops).trigger_pending).is_some() {
                        ((((*(ctl)).ops).trigger_pending).unwrap_unchecked())(ctl);
                    }
                }
            }
        }
    } // label: end
    (*(sde_enc)).idle_pc_restore = ((0 as i32)) != 0;
}

// source line 5829
unsafe extern "C" fn sde_encoder_esd_trigger_work_handler(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((976 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_esd_trigger_work_handler\0".as_ptr()) as *const u8), (5835 as i32)) };
        return;
    }
    sde_encoder_resource_control((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
}

// source line 5843
unsafe extern "C" fn _sde_encoder_avoid_prog_fetch_region(mut phys_enc: *mut sde_encoder_phys, mut sde_enc: *mut sde_encoder_virt) {
    let mut panel_vsync_diff_us: u32 = 0 as u32;
    let mut buffer_time_us: u32 = 0 as u32;
    let mut line_count: u32 = 0 as u32;
    let mut buffer_lines: u32 = 0 as u32;
    let mut cut_off_lines: u32 = 0 as u32;
    buffer_time_us = (((500 as i32)) as u32);
    line_count = ((((*((*(phys_enc)).hw_intf)).ops).get_line_count).unwrap_unchecked())((*(phys_enc)).hw_intf);
    panel_vsync_diff_us = ((buffer_time_us).wrapping_add((*(phys_enc)).pf_time_in_us));
    buffer_lines = { let __a: u32 = ((((((((buffer_time_us).wrapping_mul(((((*(phys_enc)).cached_mode).vtotal) as u32)))).wrapping_mul(((*(sde_enc)).mode_info).frame_rate))).wrapping_add((((1000000 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    cut_off_lines = ((((((((*(phys_enc)).cached_mode).vtotal) as u32)).wrapping_sub(buffer_lines))).wrapping_sub((*(phys_enc)).prog_fetch_start));
    if ((panel_vsync_diff_us) > ((((2000 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Programmable fetch time check failed, panel_vsync_diff_us=%u\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_avoid_prog_fetch_region\0".as_ptr()) as *const u8), (5858 as i32), panel_vsync_diff_us) };
        panel_vsync_diff_us = (((2000 as i32)) as u32);
    }
    if ((line_count) > (cut_off_lines)) {
        usleep_range(((panel_vsync_diff_us) as u64), ((((panel_vsync_diff_us).wrapping_add((((10 as i32)) as u32)))) as u64));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_avoid_prog_fetch_region\0".as_ptr()) as *const u8), (5867 as i32), ((-1i128) as i32), line_count, cut_off_lines, ((*(sde_enc)).mode_info).frame_rate, (*(phys_enc)).pf_time_in_us, panel_vsync_diff_us, buffer_lines, (*(phys_enc)).prog_fetch_start, (3235823343 as u32));
}

// source line 5870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_video_psr_self_refresh(mut sde_enc: *mut sde_encoder_virt, mut send_still_cmd: bool) {
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut cfg: sde_ctl_flush_cfg = core::mem::zeroed::<sde_ctl_flush_cfg>();
    let mut pf_time_in_us: u32 = 0 as u32;
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut vm_req: u32 = 0 as u32;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5882 as i32), ((-1i128) as i32), (4369 as i32), ((send_still_cmd) as i32), (3235823343 as u32));
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        return;
    }
    crtc = (*(sde_enc)).crtc;
    phys_enc = (*(sde_enc)).cur_master;
    if (!(!((*(phys_enc)).connector).is_null())) {
        return;
    }
    vm_req = (((if ((!({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) == ((((1 as i32)) as u32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5894 as i32), ((-1i128) as i32), vm_req, (3235823343 as u32));
        return;
    }
    sde_conn = { {
}
((((((((*(phys_enc)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(sde_conn)).vrr_cmd_state) == ((((4 as i32)) as u32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5902 as i32), ((-1i128) as i32), (13107 as i32), (*(sde_conn)).last_vhm_cmd, (*(sde_conn)).vrr_cmd_state, (3235823343 as u32));
        return;
    }
    if ((((((((*(phys_enc)).sde_vrr_cfg).min_sr_state) as i32)) != ((2 as i32)))) && ((((send_still_cmd) as i32)) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5909 as i32), ((-1i128) as i32), (60333 as i32), (*(sde_conn)).last_vhm_cmd, (*(sde_conn)).vrr_cmd_state, (3235823343 as u32));
        return;
    }
    if (!(send_still_cmd)) {
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        if ((ktime_compare(hrtimer_get_expires((((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer)) as *const hrtimer)), ktime_get())) > ((0 as i32))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5917 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
            return;
        } else {
            if (((((((!(!(sde_crtc).is_null()))) || ((sde_crtc_frame_pending((*(sde_enc)).crtc)) != 0))) || (((((*(sde_crtc)).kickoff_in_progress) as i32)) != 0))) || ((atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5923 as i32), ((-1i128) as i32), (((*(sde_crtc)).kickoff_in_progress) as i32), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), (21845 as i32), (3235823343 as u32));
                return;
            }
        }
        _sde_encoder_avoid_prog_fetch_region(phys_enc, sde_enc);
    }
    ctl = (*(phys_enc)).hw_ctl;
    ((((*(ctl)).ops).clear_pending_flush).unwrap_unchecked())(ctl);
    _sde_encoder_cesta_update_self_refresh((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if send_still_cmd {
        sde_connector_update_cmd((*(phys_enc)).connector, (68719476736 as u64), ((1 as i32)) != 0);
        ((*(phys_enc)).sde_vrr_cfg).min_sr_state = (((1 as i32)) as u16);
    }
    if (((*(ctl)).ops).update_bitmask).is_some() {
        if send_still_cmd {
            ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((6 as i32)) as u32), (*((*(phys_enc)).hw_intf)).idx, ((1 as i32)) != 0);
        }
        ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((7 as i32)) as u32), (*((*(phys_enc)).hw_intf)).idx, ((1 as i32)) != 0);
    }
    _trigger_encoder_hw_fences_override((*(phys_enc)).sde_kms, (*(phys_enc)).hw_ctl);
    ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_flush_cfg));
    { let __lp = ((&raw mut ((*(ctl)).flush).pending_flush_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((131072 as u64)) as u32))); *__lp = __nv; __nv };
    sde_cesta_poll_handshake((*(sde_enc)).cesta_client);
    ((((*(ctl)).ops).trigger_flush).unwrap_unchecked())(ctl);
    ((((*(ctl)).ops).clear_pending_flush).unwrap_unchecked())(ctl);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5955 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (cfg).pending_flush_mask, (*(sde_conn)).vrr_cmd_state, (*(sde_conn)).last_vhm_cmd, (3235823343 as u32));
    if (((!((*((*((*(phys_enc)).sde_kms)).catalog)).is_vrr_hw_fence_enable))) && ((((*((*(phys_enc)).hw_intf)).ops).avr_trigger).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).avr_trigger).unwrap_unchecked())((*(phys_enc)).hw_intf);
    }
    sde_encoder_phys_inc_pending(phys_enc);
    sde_encoder_wait_for_event((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((2 as i32)) as u32));
    pf_time_in_us = (*(phys_enc)).pf_time_in_us;
    if ((pf_time_in_us) > ((((2000 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Programmable fetch time check failed, pf_time_in_us=%u\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5967 as i32), pf_time_in_us) };
        pf_time_in_us = (((2000 as i32)) as u32);
    }
    usleep_range(((pf_time_in_us) as u64), ((((pf_time_in_us).wrapping_add((((10 as i32)) as u32)))) as u64));
    if send_still_cmd {
        ((*(phys_enc)).sde_vrr_cfg).min_sr_state = (0 as u16);
        kthread_cancel_delayed_work_sync((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_video_psr_self_refresh\0".as_ptr()) as *const u8), (5979 as i32), ((-1i128) as i32), (8738 as i32), atomic_read((((((&raw mut (*(phys_enc)).pending_kickoff_cnt)) as *mut atomic_t)) as *const atomic_t)), ((send_still_cmd) as i32), (3235823343 as u32));
}

// source line 5982
unsafe extern "C" fn sde_encoder_handle_self_refresh(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    '__lbl_end: {
        sde_enc = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1016 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_self_refresh\0".as_ptr()) as *const u8), (5991 as i32)) };
            return;
        }
        sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
        c_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!(c_conn).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde connector\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_self_refresh\0".as_ptr()) as *const u8), (5998 as i32)) };
            return;
        }
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_self_refresh\0".as_ptr()) as *const u8), (6003 as i32)) };
            return;
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            break '__lbl_end;
        }
        if (((*(sde_enc)).disp_info).vrr_caps).video_psr_support {
            sde_connector_backlight_lock(c_conn, ((1 as i32)) != 0);
            sde_encoder_handle_video_psr_self_refresh(sde_enc, ((1 as i32)) != 0);
            sde_connector_backlight_lock(c_conn, ((0 as i32)) != 0);
        } else {
            sde_connector_trigger_cmd_self_refresh((*((*(sde_enc)).cur_master)).connector);
        }
    } // label: end
    sde_vm_unlock(sde_kms);
}

// source line 6023
unsafe extern "C" fn sde_encoder_cmd_backlight_update(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        sde_enc = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1056 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_cmd_backlight_update\0".as_ptr()) as *const u8), (6030 as i32)) };
            return;
        }
        sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_cmd_backlight_update\0".as_ptr()) as *const u8), (6036 as i32)) };
            return;
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            break '__lbl_end;
        }
        sde_connector_trigger_cmd_backlight_update((*((*(sde_enc)).cur_master)).connector);
    } // label: end
    sde_vm_unlock(sde_kms);
}

// source line 6050
unsafe extern "C" fn sde_encoder_cmd_backlight_sr_work_handler(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        sde_enc = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_cmd_backlight_sr_work_handler\0".as_ptr()) as *const u8), (6057 as i32)) };
            return;
        }
        sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_cmd_backlight_sr_work_handler\0".as_ptr()) as *const u8), (6063 as i32)) };
            return;
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            break '__lbl_end;
        }
        sde_connector_trigger_cmd_backlight_sr((*((*(sde_enc)).cur_master)).connector);
    } // label: end
    sde_vm_unlock(sde_kms);
}

// source line 6077
unsafe extern "C" fn sde_encoder_input_event_work_handler(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((936 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).input_handler).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args sde encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_input_event_work_handler\0".as_ptr()) as *const u8), (6083 as i32)) };
        return;
    }
    if (!(!((*((*(sde_enc)).input_handler)).private).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d input handler is unregistered\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_early_wakeup:input\0".as_ptr()) as *const u8), (0 as i32));
    sde_encoder_resource_control((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((7 as i32)) as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_early_wakeup:input\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 6102
unsafe extern "C" fn sde_encoder_early_wakeup_work_handler(mut work: *mut kthread_work) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((896 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut sde_kms: *mut sde_kms = { {
}
((((((((if ((!(((*(sde_enc)).base).dev).is_null()) && (!((*(((*(sde_enc)).base).dev)).dev_private).is_null())) { (*((((*(((*(sde_enc)).base).dev)).dev_private) as *mut msm_drm_private))).kms } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_kms) })) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!(!(sde_kms).is_null())) {
        return;
    }
    sde_vm_lock(sde_kms);
    if (!(sde_vm_owns_hw(sde_kms))) {
        sde_vm_unlock(sde_kms);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip early wakeup for ENC-%d, HW is owned by other VM\n\0".as_ptr()) as *const u8), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_early_wakeup:hint\0".as_ptr()) as *const u8), (0 as i32));
    sde_encoder_resource_control((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((7 as i32)) as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_early_wakeup:hint\0".as_ptr()) as *const u8), (0 as i32));
    sde_vm_unlock(sde_kms);
}

// source line 6134
unsafe extern "C" fn _is_sde_encoder_vrr_supported(mut phys_enc: *mut sde_encoder_phys) -> bool {
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    return (!((!(((*(c_conn)).frame_interval) != 0))));
}

// source line 6143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_freq_pattern(mut drm_enc: *mut drm_encoder, mut frame_interval: u32, mut usecase_idx: u32) -> *mut msm_freq_step_pattern {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut freq_step_list: *mut msm_freq_step_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_list);
    let mut i: i32 = 0 as i32;
    let mut min_cnt: i32 = ((1 as i32)).wrapping_neg();
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid Drm Encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_freq_pattern\0".as_ptr()) as *const u8), (6151 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    freq_step_list = ((*(sde_enc)).mode_info).freq_step_list;
    if (!(!(freq_step_list).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid freq_step_list\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_freq_pattern\0".as_ptr()) as *const u8), (6159 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(freq_step_list)).count))) { break '__kf_loop_1; }
            if ((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).usecase_idx) == (usecase_idx)) {
                if ((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).frame_interval) == (frame_interval)) {
                    min_cnt = i;
                    break '__kf_loop_1;
                }
                if ((min_cnt) < ((0 as i32))) {
                    min_cnt = i;
                }
                if ((((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).frame_interval) > (frame_interval))) && (((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).frame_interval) < (((*((*(freq_step_list)).freq_pattern).wrapping_offset((min_cnt) as isize))).frame_interval)))) {
                    min_cnt = i;
                }
            }
        }
    }
    if ((min_cnt) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]No pattern for given FI:%d and usecase_idx:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_freq_pattern\0".as_ptr()) as *const u8), (6189 as i32), frame_interval, usecase_idx) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    }
    return (((((*(freq_step_list)).freq_pattern).wrapping_offset((min_cnt) as isize))) as *mut msm_freq_step_pattern);
}

// source line 6196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_check_collision(mut phys_enc: *mut sde_encoder_phys, mut present_time_ns: u64) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut curr_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut interval_ns: u64 = 0 as u64;
    let mut self_refresh_in_ns: u64 = 0 as u64;
    let mut mdp_transfer_time_ns: u64 = 0 as u64;
    let mut qsync_min_fps: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    let mut collision_detected: bool = ((0 as i32)) != 0;
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*(phys_enc)).connector).is_null()))))) || ((!(!((*((*(phys_enc)).connector)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid encoder state\n\0".as_ptr()) as *const u8), ((b"sde_encoder_check_collision\0".as_ptr()) as *const u8), (6208 as i32)) };
        return (0 as i32);
    }
    vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    self_refresh_in_ns = (*(vrr_cfg)).last_image_ts_in_ns;
    curr_freq_pattern = (*(vrr_cfg)).curr_freq_pattern;
    if (!(!(curr_freq_pattern).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"curr_freq_pattern is not valid\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_check_collision\0".as_ptr()) as *const u8), (6218 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
        return (0 as i32);
    }
    ((((*(phys_enc)).parent_ops).get_qsync_fps).unwrap_unchecked())((*(phys_enc)).parent, (((&raw mut (qsync_min_fps))) as *mut u32), (*((*(phys_enc)).connector)).state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector));
    mdp_transfer_time_ns = (((((*(info)).mdp_transfer_time_us).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_check_collision\0".as_ptr()) as *const u8), (6227 as i32), ((-1i128) as i32), self_refresh_in_ns, present_time_ns, mdp_transfer_time_ns, (*(curr_freq_pattern)).length, (3235823343 as u32));
    '__kf_loop_1: while ((self_refresh_in_ns) < (((present_time_ns).wrapping_sub((((500000 as i32)) as u64))))) {
        if ((((i) as u32)) < ((*(curr_freq_pattern)).length)) {
            interval_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*((*(curr_freq_pattern)).freq_stepping_seq).wrapping_offset((i) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as u32)))) as u64);
        } else {
            interval_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = qsync_min_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_check_collision\0".as_ptr()) as *const u8), (6234 as i32), ((-1i128) as i32), interval_ns, ((interval_ns) >> (((32 as i32)) as u32)), (3235823343 as u32));
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        { let __old = self_refresh_in_ns; let __nv = __old.wrapping_add(interval_ns); self_refresh_in_ns = __nv; __nv };
        if ((((present_time_ns) > (((self_refresh_in_ns).wrapping_add((((500000 as i32)) as u64)))))) && (((present_time_ns) < (((((self_refresh_in_ns).wrapping_add(mdp_transfer_time_ns))).wrapping_sub((((500000 as i32)) as u64))))))) {
            collision_detected = ((1 as i32)) != 0;
            break '__kf_loop_1;
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_check_collision\0".as_ptr()) as *const u8), (6246 as i32), ((-1i128) as i32), ((collision_detected) as i32), (3235823343 as u32));
    return ((collision_detected) as i32);
}

// source line 6250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_next_backlight_update(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_vrr_cfg);
    let mut curr_time: u64 = 0 as u64;
    let mut blv_update_ts_in_ns: u64 = 0 as u64;
    let mut blv_cmd_heads_up: u64 = 0 as u64;
    let mut blv_prevention_trigger: u64 = 0 as u64;
    let mut next_frame_inteval_ts_in_ns: u64 = 0 as u64;
    let mut prev_frame_inteval_ts_in_ns: u64 = 0 as u64;
    let mut frame_inteval_in_ns: u64 = 0 as u64;
    let mut nominal_vsync_ns: u64 = 0 as u64;
    let mut avr_step_in_ns: u64 = 0 as u64;
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6261 as i32)) };
        return;
    }
    phys_enc = (*(sde_enc)).cur_master;
    vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    if kthread_cancel_delayed_work_sync((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6268 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
        _sde_encoder_rc_restart_delayed(sde_enc, (((1 as i32)) as u32));
    }
    if (((((!(((*(vrr_cfg)).curr_frame_interval_fps) != 0))) || ((!((((*(sde_enc)).mode_info).frame_rate) != 0))))) || ((!((((*(sde_enc)).mode_info).avr_step_fps) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid frame rate [FI:%d fps:%d avr:%d]\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6276 as i32), (((!(((*(vrr_cfg)).curr_frame_interval_fps) != 0))) as i32), (((!((((*(sde_enc)).mode_info).frame_rate) != 0))) as i32), (((!((((*(sde_enc)).mode_info).avr_step_fps) != 0))) as i32)) };
    }
    frame_inteval_in_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*(vrr_cfg)).curr_frame_interval_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    nominal_vsync_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    avr_step_in_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    curr_time = ((ktime_get()) as u64);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6286 as i32), ((-1i128) as i32), frame_inteval_in_ns, nominal_vsync_ns, avr_step_in_ns, ktime_to_us(((curr_time) as i64)), ktime_to_us((((*(vrr_cfg)).last_commit_ept_in_ns) as i64)), (3235823343 as u32));
    prev_frame_inteval_ts_in_ns = (*(vrr_cfg)).last_commit_ept_in_ns;
    blv_cmd_heads_up = (((3000000 as i64)) as u64);
    '__kf_loop_1: while ((((prev_frame_inteval_ts_in_ns).wrapping_add(frame_inteval_in_ns))) < (((curr_time).wrapping_add(blv_cmd_heads_up)))) {
        { let __old = prev_frame_inteval_ts_in_ns; let __nv = __old.wrapping_add(frame_inteval_in_ns); prev_frame_inteval_ts_in_ns = __nv; __nv };
    }
    next_frame_inteval_ts_in_ns = ((prev_frame_inteval_ts_in_ns).wrapping_add(frame_inteval_in_ns));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6300 as i32), ((-1i128) as i32), ktime_to_us(((prev_frame_inteval_ts_in_ns) as i64)), ktime_to_us(((next_frame_inteval_ts_in_ns) as i64)), (3235823343 as u32));
    blv_update_ts_in_ns = prev_frame_inteval_ts_in_ns;
    '__kf_loop_2: while ((blv_update_ts_in_ns) < (((curr_time).wrapping_add(blv_cmd_heads_up)))) {
        { let __old = blv_update_ts_in_ns; let __nv = __old.wrapping_add(nominal_vsync_ns); blv_update_ts_in_ns = __nv; __nv };
        if ((((blv_update_ts_in_ns).wrapping_add(nominal_vsync_ns))) > (next_frame_inteval_ts_in_ns)) {
            blv_update_ts_in_ns = next_frame_inteval_ts_in_ns;
        }
    }
    blv_prevention_trigger = ((((blv_update_ts_in_ns).wrapping_sub(blv_cmd_heads_up))).wrapping_sub(curr_time));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_next_backlight_update\0".as_ptr()) as *const u8), (6315 as i32), ((-1i128) as i32), ktime_to_us(((blv_update_ts_in_ns) as i64)), ktime_to_us(((blv_prevention_trigger) as i64)), (3235823343 as u32));
    hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer), ns_to_ktime(blv_prevention_trigger), (((1 as i32)) as u32));
}

// source line 6320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_early_ept_hint(mut drm_enc: *mut drm_encoder, mut frame_interval: u64, mut ept_ns: u64) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_vrr_cfg);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut curr_time: u64 = 0 as u64;
    let mut collision_prevention_trigger: u64 = 0 as u64;
    let mut nominal_vsync_ns: u64 = 0 as u64;
    let mut avr_step_in_ns: u64 = 0 as u64;
    let mut collision_detected: bool = false;
    let mut scheduled_timer: bool = false;
    let mut program_timer: bool = false;
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                sde_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
                r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
                collision_prevention_trigger = (0 as u64);
                collision_detected = ((0 as i32)) != 0;
                scheduled_timer = ((0 as i32)) != 0;
                program_timer = ((0 as i32)) != 0;
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6335 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
                sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
                if (((!(!(sde_enc).is_null()))) || ((!(!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6339 as i32)) };
                    return;
                }
                sde_kms = sde_encoder_get_kms(drm_enc);
                if (!(!(sde_kms).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6344 as i32)) };
                    return;
                }
                if ((((*(sde_kms)).debugfs_early_ept_handling) != 0) || ((!(((*((*(sde_kms)).catalog)).early_EPT_handling) != 0)))) {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6350 as i32), ((-1i128) as i32), (13107 as i32), (*(sde_kms)).debugfs_early_ept_handling, (3235823343 as u32));
                    return;
                }
                phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
                r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
                vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
                if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6360 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6363 as i32), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) })) };
                    return;
                }
                sde_encoder_early_wakeup(drm_enc);
                if (((((((*(vrr_cfg)).arp_transition_state) as i32)) == ((4 as i32)))) || ((((((*(vrr_cfg)).arp_transition_state) as i32)) == ((3 as i32))))) {
                    hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).arp_transition_timer)) as *mut hrtimer));
                    if ((ept_ns) < (((*(phys_enc)).sde_vrr_cfg).freq_step_timer_val_ns)) {
                        hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).freq_step_timer)) as *mut hrtimer));
                    }
                }
                if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((3 as i32))) {
                    (*(vrr_cfg)).arp_transition_state = (((4 as i32)) as u16);
                }
                if ((*((*(sde_kms)).catalog)).controlled_SR) != 0 {
                    collision_detected = (sde_encoder_check_collision(phys_enc, ept_ns)) != 0;
                }
                if (!((((!(((*((*(sde_kms)).catalog)).controlled_SR) != 0))) || ((((collision_detected) as i32)) != 0)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                nominal_vsync_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
                avr_step_in_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
                curr_time = ((ktime_get()) as u64);
                if ((ktime_compare(hrtimer_get_expires((((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer)) as *const hrtimer)), ((curr_time) as i64))) > ((0 as i32))) {
                    hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer));
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6389 as i32), ((-1i128) as i32), (21845 as i32), (3235823343 as u32));
                    scheduled_timer = ((1 as i32)) != 0;
                }
                sde_crtc = { {
}
((((((((*(sde_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
                if ((((((curr_time).wrapping_sub((*(vrr_cfg)).last_commit_ept_in_ns))) < ((((44000000 as i32)) as u64)))) || (((((*(sde_crtc)).kickoff_in_progress) as i32)) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid last_commit_ept_in_ns %llu ,EPt %llu, curr_time %llu\n\0".as_ptr()) as *const u8), ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6397 as i32), (*(vrr_cfg)).last_commit_ept_in_ns, ept_ns, curr_time) };
                    program_timer = ((0 as i32)) != 0;
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6400 as i32), ((-1i128) as i32), (((*(vrr_cfg)).last_commit_ept_in_ns) >> (((32 as i32)) as u32)), (*(vrr_cfg)).last_commit_ept_in_ns, (3235823343 as u32));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((ept_ns) > (((((((nominal_vsync_ns).wrapping_add(avr_step_in_ns))).wrapping_add((((1000000 as i32)) as u64)))).wrapping_add(curr_time)))) {
                    program_timer = ((1 as i32)) != 0;
                    collision_prevention_trigger = ((((((((ept_ns).wrapping_sub(nominal_vsync_ns))).wrapping_sub(avr_step_in_ns))).wrapping_sub((((1000000 as i32)) as u64)))).wrapping_sub(curr_time));
                } else {
                    if ((ept_ns) > (((((nominal_vsync_ns).wrapping_add((((1000000 as i32)) as u64)))).wrapping_add(curr_time)))) {
                        program_timer = ((1 as i32)) != 0;
                        collision_prevention_trigger = (0 as u64);
                    } else {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid EPT %llu, curr_time %llu\n\0".as_ptr()) as *const u8), ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6411 as i32), ept_ns, curr_time) };
                        program_timer = ((0 as i32)) != 0;
                    }
                }
                if program_timer {
                    hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer), ns_to_ktime(collision_prevention_trigger), (((1 as i32)) as u32));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: bypass_srtimer
            1 => {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_early_ept_hint\0".as_ptr()) as *const u8), (6423 as i32), ((-1i128) as i32), ((program_timer) as i32), ((*(sde_enc)).mode_info).frame_rate, ((*(sde_enc)).mode_info).avr_step_fps, ((collision_prevention_trigger) >> (((32 as i32)) as u32)), collision_prevention_trigger, ((ept_ns) >> (((32 as i32)) as u32)), ept_ns, ((curr_time) >> (((32 as i32)) as u32)), curr_time, (3235823343 as u32));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 6427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_arp_sw_timer_frequency_stepping(mut phys_enc: *mut sde_encoder_phys, mut new_commit: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut interval_ns: u64 = 0 as u64;
    let mut qsync_min_fps: u32 = (0 as u32);
    let mut avr_step_fps: u32 = (0 as u32);
    freq_pattern = (*(vrr_cfg)).curr_freq_pattern;
    avr_step_fps = ((*(sde_enc)).mode_info).avr_step_fps;
    qsync_min_fps = ((*(sde_enc)).mode_info).qsync_min_fps;
    if (!((qsync_min_fps) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid qsync_min_fps\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_arp_sw_timer_frequency_stepping\0".as_ptr()) as *const u8), (6441 as i32)) };
        return;
    }
    if (new_commit) != 0 {
        (*(vrr_cfg)).curr_index = (0 as u32);
        interval_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*((*(freq_pattern)).freq_stepping_seq).wrapping_offset(((*(vrr_cfg)).curr_index) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u64);
        { let __lp = ((&raw mut (*(vrr_cfg)).curr_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if (((*(vrr_cfg)).curr_index) < ((*(freq_pattern)).length)) {
            interval_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*((*(freq_pattern)).freq_stepping_seq).wrapping_offset(((*(vrr_cfg)).curr_index) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u64);
            { let __lp = ((&raw mut (*(vrr_cfg)).curr_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            interval_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = qsync_min_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u64);
        }
    }
    hrtimer_start((((&raw mut (*(vrr_cfg)).freq_step_timer)) as *mut hrtimer), ns_to_ktime(interval_ns), (((1 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_arp_sw_timer_frequency_stepping\0".as_ptr()) as *const u8), (6461 as i32), (2 as i32), new_commit, interval_ns, (*(vrr_cfg)).curr_index, qsync_min_fps, avr_step_fps, (3235823343 as u32));
}

// source line 6464
unsafe extern "C" fn sde_encoder_phys_update_last_image(mut phys_enc: *mut sde_encoder_phys, mut new_commit: u32) {
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut mdp_ts_in_ns: u64 = ((sde_encoder_calc_last_vsync_timestamp((*(phys_enc)).parent)) as u64);
    (*(vrr_cfg)).curr_image_ts_in_ns = mdp_ts_in_ns;
    if (((new_commit) != 0) || (((((*(vrr_cfg)).is_freq_pattern_altered) as i32)) != 0)) {
        (*(vrr_cfg)).last_image_ts_in_ns = mdp_ts_in_ns;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_update_last_image\0".as_ptr()) as *const u8), (6475 as i32), ((-1i128) as i32), (*(vrr_cfg)).last_image_ts_in_ns, (3235823343 as u32));
    (*(vrr_cfg)).is_freq_pattern_altered = ((0 as i32)) != 0;
}

// source line 6479
unsafe extern "C" fn sde_encoder_phys_update_curr_freq_pattern(mut phys_enc: *mut sde_encoder_phys, mut new_commit: u32) {
    let mut conn: *mut drm_connector = (*(phys_enc)).connector;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut new_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut old_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(vrr_cfg)).curr_frame_interval_fps = (*(c_conn)).frame_interval;
    new_freq_pattern = (*(c_conn)).freq_pattern;
    old_freq_pattern = (*(vrr_cfg)).curr_freq_pattern;
    if (((((((new_commit) != 0) && (!(new_freq_pattern).is_null()))) && (!(old_freq_pattern).is_null()))) && ((((((*(new_freq_pattern)).frame_interval) != ((*(old_freq_pattern)).frame_interval))) || ((((*(new_freq_pattern)).usecase_idx) != ((*(old_freq_pattern)).usecase_idx)))))) {
        (*(vrr_cfg)).curr_freq_pattern = new_freq_pattern;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_update_curr_freq_pattern\0".as_ptr()) as *const u8), (6498 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(new_freq_pattern)).frame_interval, (*(old_freq_pattern)).frame_interval, (*(new_freq_pattern)).usecase_idx, (*(old_freq_pattern)).usecase_idx, (3235823343 as u32));
    }
    if (!(!(old_freq_pattern).is_null())) {
        (*(vrr_cfg)).curr_freq_pattern = new_freq_pattern;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_update_curr_freq_pattern\0".as_ptr()) as *const u8), (6504 as i32), ((-1i128) as i32), (*(vrr_cfg)).curr_frame_interval_fps, (3235823343 as u32));
}

// source line 6507
unsafe extern "C" fn sde_encoder_handle_collision_prior_EPT(mut phys_enc: *mut sde_encoder_phys) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut next_frame_inteval_ts_in_ns: u64 = 0 as u64;
    let mut curr_time: u64 = 0 as u64;
    let mut collision_prevention_trigger: u64 = 0 as u64;
    let mut frame_inteval_in_ns: u64 = 0 as u64;
    let mut nominal_vsync_ns: u64 = 0 as u64;
    let mut avr_step_in_ns: u64 = 0 as u64;
    let mut collision_detected: bool = ((0 as i32)) != 0;
    frame_inteval_in_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*(vrr_cfg)).curr_frame_interval_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    nominal_vsync_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    avr_step_in_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).avr_step_fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    curr_time = ((ktime_get()) as u64);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"frame_inteval %llu nom %llu avrstep %llu curr %llu last_commit_ept %llu\n\0".as_ptr()) as *const u8), frame_inteval_in_ns, nominal_vsync_ns, avr_step_in_ns, curr_time, (*(vrr_cfg)).last_commit_ept_in_ns);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_collision_prior_EPT\0".as_ptr()) as *const u8), (6524 as i32), ((-1i128) as i32), frame_inteval_in_ns, nominal_vsync_ns, avr_step_in_ns, curr_time, (*(vrr_cfg)).last_commit_ept_in_ns, (3235823343 as u32));
    if ((curr_time) > ((((*(vrr_cfg)).last_commit_ept_in_ns).wrapping_add((((44000000 as i32)) as u64))))) {
        return;
    }
    next_frame_inteval_ts_in_ns = (*(vrr_cfg)).last_commit_ept_in_ns;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_collision_prior_EPT\0".as_ptr()) as *const u8), (6529 as i32), ((-1i128) as i32), (*(vrr_cfg)).last_commit_ept_in_ns, (((*(vrr_cfg)).last_commit_ept_in_ns) >> (((32 as i32)) as u32)), (3235823343 as u32));
    '__kf_loop_1: while ((((next_frame_inteval_ts_in_ns).wrapping_sub((*(vrr_cfg)).last_commit_ept_in_ns))) < ((((44000000 as i32)) as u64))) {
        { let __old = next_frame_inteval_ts_in_ns; let __nv = __old.wrapping_add(frame_inteval_in_ns); next_frame_inteval_ts_in_ns = __nv; __nv };
        if ((next_frame_inteval_ts_in_ns) > (curr_time)) {
            collision_detected = (sde_encoder_check_collision(phys_enc, next_frame_inteval_ts_in_ns)) != 0;
        }
    }
    if collision_detected {
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"cmd_self_refresh_avoid_collision\0".as_ptr()) as *const u8), (0 as i32));
        collision_prevention_trigger = ((((((((next_frame_inteval_ts_in_ns).wrapping_sub(nominal_vsync_ns))).wrapping_sub(avr_step_in_ns))).wrapping_sub((((1000000 as i32)) as u64)))).wrapping_sub(curr_time));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_collision_prior_EPT\0".as_ptr()) as *const u8), (6542 as i32), ((-1i128) as i32), ((collision_detected) as i32), ((collision_prevention_trigger) >> (((32 as i32)) as u32)), collision_prevention_trigger, (3235823343 as u32));
        hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer), ns_to_ktime(collision_prevention_trigger), (((1 as i32)) as u32));
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"cmd_self_refresh_avoid_collision\0".as_ptr()) as *const u8), (0 as i32));
    } else {
        hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer));
    }
}

// source line 6552
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_self_refresh_video_psr(mut phys_enc: *mut sde_encoder_phys, mut new_commit: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut dpu_min_trigger: u64 = 0 as u64;
    let mut dpu_min_ns: u64 = 0 as u64;
    let mut avr_step_in_ns: u64 = 0 as u64;
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut vm_req: u32 = 0 as u32;
    if (!((new_commit) != 0)) {
        return;
    }
    if ((!((*(sde_enc)).cur_master).is_null()) && (!((*((*(sde_enc)).cur_master)).connector).is_null())) {
        sde_conn = { {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((*(sde_conn)).vrr_cmd_state) == ((((3 as i32)) as u32))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_self_refresh_video_psr\0".as_ptr()) as *const u8), (6566 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
            return;
        }
    }
    vm_req = (((if ((!({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) == ((((1 as i32)) as u32))) {
        return;
    }
    if ((((((*(phys_enc)).sde_vrr_cfg).min_sr_state) as i32)) == ((1 as i32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_self_refresh_video_psr\0".as_ptr()) as *const u8), (6577 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
        return;
    }
    ((*(phys_enc)).sde_vrr_cfg).min_sr_state = (((2 as i32)) as u16);
    dpu_min_ns = (((({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = (*((*((*(vrr_cfg)).curr_freq_pattern)).freq_stepping_seq).wrapping_offset(((0 as i32)) as isize)); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    avr_step_in_ns = (((4166666 as i32)) as u64);
    dpu_min_trigger = ((((dpu_min_ns).wrapping_sub(avr_step_in_ns))).wrapping_add((((500000 as i32)) as u64)));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_self_refresh_video_psr\0".as_ptr()) as *const u8), (6585 as i32), ((-1i128) as i32), ((dpu_min_trigger) >> (((32 as i32)) as u32)), dpu_min_trigger, (3235823343 as u32));
    hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer), ns_to_ktime(dpu_min_trigger), (((1 as i32)) as u32));
}

// source line 6591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_frequency_stepping(mut phys_enc: *mut sde_encoder_phys, mut new_commit: u32) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (((&raw mut (*(phys_enc)).sde_vrr_cfg)) as *mut sde_encoder_vrr_cfg);
    let mut nominal_vsync_ns: u64 = 0 as u64;
    if (((((!((((*(sde_enc)).disp_info).vrr_caps).vrr_support))) || ((!(_is_sde_encoder_vrr_supported(phys_enc)))))) || (((phys_enc) != ((*(sde_enc)).cur_master)))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_frequency_stepping\0".as_ptr()) as *const u8), (6601 as i32), ((-1i128) as i32), ((*(sde_enc)).mode_info).frame_rate, (3235823343 as u32));
    nominal_vsync_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    if (new_commit) != 0 {
        (*(vrr_cfg)).last_commit_ept_in_ns = ((ktime_get()) as u64);
    }
    sde_encoder_phys_update_last_image(phys_enc, new_commit);
    sde_encoder_phys_update_curr_freq_pattern(phys_enc, new_commit);
    if (((*(sde_enc)).disp_info).vrr_caps).arp_support {
        if (*(vrr_cfg)).arp_mode_hw_te {
            if (((new_commit) != 0) && ((((((*(vrr_cfg)).arp_transition_state) as i32)) == ((1 as i32))))) {
                sde_encoder_handle_collision_prior_EPT(phys_enc);
                hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).arp_transition_timer)) as *mut hrtimer), ns_to_ktime((*(vrr_cfg)).arp_mode_off_time_ns), (((1 as i32)) as u32));
            }
            if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((2 as i32))) {
                (*(vrr_cfg)).arp_transition_state = (((3 as i32)) as u16);
            }
            if (((((*(vrr_cfg)).arp_transition_state) as i32)) == ((3 as i32))) {
                sde_encoder_phys_arp_sw_timer_frequency_stepping(phys_enc, (0 as u32));
                hrtimer_start((((&raw mut ((*(phys_enc)).sde_vrr_cfg).arp_transition_timer)) as *mut hrtimer), ns_to_ktime(nominal_vsync_ns), (((1 as i32)) as u32));
            }
        } else {
            if (*(vrr_cfg)).arp_mode_sw_timer_mode {
                sde_encoder_phys_arp_sw_timer_frequency_stepping(phys_enc, new_commit);
            }
        }
    } else {
        if (((*(sde_enc)).disp_info).vrr_caps).video_psr_support {
            sde_encoder_handle_self_refresh_video_psr(phys_enc, new_commit);
        } else {
            if (((*(sde_enc)).disp_info).vrr_caps).vrr_support {
                sde_encoder_handle_collision_prior_EPT(phys_enc);
            }
        }
    }
}

// source line 6636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_early_wakeup(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    r#priv = (((*((*(drm_enc)).dev)).dev_private) as *mut msm_drm_private);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d should only early wake up command mode display\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d invalid CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"queue_early_wakeup_work\0".as_ptr()) as *const u8), (0 as i32));
    kthread_queue_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).early_wakeup_work)) as *mut kthread_work));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"queue_early_wakeup_work\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 6667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_handle_hw_fence_error(mut ctl_idx: i32, mut sde_kms: *mut sde_kms, mut handle: u32, mut error: i32) {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut encoder_detected: bool = ((0 as i32)) != 0;
    let mut handle_fence_error: bool = false;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6677 as i32), ((-1i128) as i32), ctl_idx, handle, error, (4369 as i32), (3235823343 as u32));
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid sde_kms or sde_kms->dev\n\0".as_ptr()) as *const u8), ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6680 as i32)) };
        return;
    }
    {
        drm_enc = { {
}
((((((((*((((&raw mut ((*((*(sde_kms)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(sde_kms)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
            if ((((((!(sde_enc).is_null()) && (!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize))).is_null()))) && (!((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).hw_ctl).is_null()))) && ((((*((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize)))).hw_ctl)).idx) == (ctl_idx)))) {
                encoder_detected = ((1 as i32)) != 0;
                cur_master = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6691 as i32), ((-1i128) as i32), ctl_idx, (13107 as i32), (3235823343 as u32));
                break '__kf_loop_1;
            }
        }
    }
    if (!(encoder_detected)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to get the sde_encoder_phys.\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6698 as i32), ((-1i128) as i32), ctl_idx, (17476 as i32), (60333 as i32), (3235823343 as u32));
        return;
    }
    if (((((!(!((*(cur_master)).parent).is_null()))) || ((!(!((*((*(cur_master)).parent)).crtc).is_null()))))) || ((!(!((*((*((*(cur_master)).parent)).crtc)).state).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unexpected null pointer in cur_master.\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6704 as i32), ((-1i128) as i32), ctl_idx, (21845 as i32), (60333 as i32), (3235823343 as u32));
        return;
    }
    sde_crtc = { {
}
((((((((*((*(cur_master)).parent)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_crtc_state = { {
}
((((((((*((*((*(cur_master)).parent)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    handle_fence_error = ((if ((!(sde_crtc_state).is_null()) && (true)) { ((*((((&raw mut (*(sde_crtc_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((27 as i32)) as isize))).value } else { (0 as u64) })) != 0;
    if (!(handle_fence_error)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"userspace not enabled handle fence error in kernel.\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6713 as i32), ((-1i128) as i32), ctl_idx, (26214 as i32), (3235823343 as u32));
        return;
    }
    (*(cur_master)).sde_hw_fence_handle = ((handle) as u64);
    if (error) != 0 {
        (*(sde_crtc)).handle_fence_error_bw_update = ((1 as i32)) != 0;
        (*(cur_master)).sde_hw_fence_error_status = ((1 as i32)) != 0;
        (*(cur_master)).sde_hw_fence_error_value = error;
    }
    atomic_add_unless((((&raw mut (*(cur_master)).pending_retire_fence_cnt)) as *mut atomic_t), ((1 as i32)).wrapping_neg(), (0 as i32));
    __wake_up((((&raw mut (*(cur_master)).pending_kickoff_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_handle_hw_fence_error\0".as_ptr()) as *const u8), (6728 as i32), ((-1i128) as i32), ctl_idx, error, (8738 as i32), (3235823343 as u32));
}

// source line 6731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_poll_line_counts(mut drm_enc: *mut drm_encoder) -> i32 {
    static timeout_us: u64 = (((50000 as i32)) as u64);
    static sleep_us: u64 = (((20 as i32)) as u64);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cur_ktime: i64 = 0 as i64;
    let mut exp_ktime: i64 = 0 as i64;
    let mut line_count: u32 = 0 as u32;
    let mut tmp: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_poll_line_counts\0".as_ptr()) as *const u8), (6740 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).cur_master).is_null()))) || ((!((((*((*(sde_enc)).cur_master)).ops).get_line_count).is_some())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d can't get master line count\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_poll_line_counts\0".as_ptr()) as *const u8), (6747 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    exp_ktime = ktime_add_ms(ktime_get(), { let __a: u64 = timeout_us; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    line_count = ((((((*((*(sde_enc)).cur_master)).ops).get_line_count).unwrap_unchecked())((*(sde_enc)).cur_master)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u64)) < ({ let __a: u64 = ((timeout_us).wrapping_mul((((2 as i32)) as u64))); let __b: u64 = sleep_us; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            tmp = line_count;
            line_count = ((((((*((*(sde_enc)).cur_master)).ops).get_line_count).unwrap_unchecked())((*(sde_enc)).cur_master)) as u32);
            if ((line_count) < (tmp)) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_poll_line_counts\0".as_ptr()) as *const u8), (6761 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), line_count, (3235823343 as u32));
                return (0 as i32);
            }
            cur_ktime = ktime_get();
            if ((ktime_compare(((exp_ktime).wrapping_sub(cur_ktime)), ktime_set((0 as i64), (0 as u64)))) <= ((0 as i32))) {
                break '__kf_loop_1;
            }
            usleep_range({ let __a: u64 = sleep_us; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, sleep_us);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_poll_line_counts\0".as_ptr()) as *const u8), (6772 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), line_count, (60333 as i32), (3235823343 as u32));
    return ((110 as i32)).wrapping_neg();
}

// source line 6776
unsafe extern "C" fn _helper_flush_qsync(mut phys_enc: *mut sde_encoder_phys) -> i32 {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut rm_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut lm_valid: bool = ((0 as i32)) != 0;
    let mut intf_valid: bool = ((0 as i32)) != 0;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_helper_flush_qsync\0".as_ptr()) as *const u8), (6784 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    drm_enc = (*(phys_enc)).parent;
    if (((((*(phys_enc)).intf_mode) == ((((2 as i32)) as u32)))) || ((((((*(phys_enc)).intf_mode) == ((((1 as i32)) as u32)))) && (((((*(phys_enc)).has_intf_te) as i32)) != 0)))) {
        sde_rm_init_hw_iter((((&raw mut (rm_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((8 as i32)) as u32));
        '__kf_loop_1: while sde_rm_get_hw((((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm), (((&raw mut (rm_iter))) as *mut sde_rm_hw_iter)) {
            let mut hw_intf: *mut sde_hw_intf = to_sde_hw_intf((rm_iter).hw);
            if (!(!(hw_intf).is_null())) {
                continue '__kf_loop_1;
            }
            if (((*((*(phys_enc)).hw_ctl)).ops).update_bitmask).is_some() {
                ((((*((*(phys_enc)).hw_ctl)).ops).update_bitmask).unwrap_unchecked())((*(phys_enc)).hw_ctl, (((7 as i32)) as u32), (*(hw_intf)).idx, ((1 as i32)) != 0);
            }
            intf_valid = ((1 as i32)) != 0;
        }
        if (!(intf_valid)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf not found to flush\n\0".as_ptr()) as *const u8), ((b"_helper_flush_qsync\0".as_ptr()) as *const u8), (6813 as i32), (if !({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) }).is_null() { (((*({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((14 as i32)).wrapping_neg();
        }
    } else {
        sde_rm_init_hw_iter((((&raw mut (rm_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((2 as i32)) as u32));
        '__kf_loop_2: while sde_rm_get_hw((((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm), (((&raw mut (rm_iter))) as *mut sde_rm_hw_iter)) {
            let mut hw_lm: *mut sde_hw_mixer = to_sde_hw_mixer((rm_iter).hw);
            if (!(!(hw_lm).is_null())) {
                continue '__kf_loop_2;
            }
            if (((*((*(phys_enc)).hw_ctl)).ops).update_bitmask_mixer).is_some() {
                ((((*((*(phys_enc)).hw_ctl)).ops).update_bitmask_mixer).unwrap_unchecked())((*(phys_enc)).hw_ctl, (*(hw_lm)).idx, ((1 as i32)) != 0);
            }
            lm_valid = ((1 as i32)) != 0;
        }
        if (!(lm_valid)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d lm not found to flush\n\0".as_ptr()) as *const u8), ((b"_helper_flush_qsync\0".as_ptr()) as *const u8), (6835 as i32), (if !({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) }).is_null() { (((*({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            return ((14 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 6843
unsafe extern "C" fn _sde_encoder_helper_hdr_plus_mempool_update(mut sde_enc: *mut sde_encoder_virt) {
    let mut dhdr_meta: *mut sde_connector_dyn_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_dyn_hdr_metadata);
    let mut mdptop: *mut sde_hw_mdp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mdp);
    (*(sde_enc)).dynamic_hdr_updated = ((0 as i32)) != 0;
    if !((*(sde_enc)).cur_master).is_null() {
        mdptop = (*((*(sde_enc)).cur_master)).hw_mdptop;
        dhdr_meta = sde_connector_get_dyn_hdr_meta((*((*(sde_enc)).cur_master)).connector);
    }
    if (((((!(!(mdptop).is_null()))) || ((!(!(dhdr_meta).is_null()))))) || ((!((*(dhdr_meta)).dynamic_hdr_update)))) {
        return;
    }
    if (((*(mdptop)).ops).set_hdr_plus_metadata).is_some() {
        (*(sde_enc)).dynamic_hdr_updated = ((1 as i32)) != 0;
        ((((*(mdptop)).ops).set_hdr_plus_metadata).unwrap_unchecked())(mdptop, (((&raw mut (*(dhdr_meta)).dynamic_hdr_payload)) as *mut u8), (((*(dhdr_meta)).dynamic_hdr_payload_size) as u32), (((if (((*((*(sde_enc)).cur_master)).intf_idx) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32));
    }
}

// source line 6869
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_needs_hw_reset(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).hw_reset).is_some())) {
                ((((*(phys)).ops).hw_reset).unwrap_unchecked())(phys);
            }
        }
    }
}

// source line 6882
unsafe extern "C" fn _sde_encoder_prepare_for_kickoff_processing(mut drm_enc: *mut drm_encoder, mut params: *mut sde_encoder_kickoff_params, mut sde_enc: *mut sde_encoder_virt, mut sde_kms: *mut sde_kms, mut needs_hw_reset: bool, mut is_cmd_mode: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if needs_hw_reset {
        sde_encoder_needs_hw_reset(drm_enc);
    }
    _sde_encoder_update_master(drm_enc, params);
    _sde_encoder_update_roi(drm_enc);
    if ((!((*(sde_enc)).cur_master).is_null()) && (!((*((*(sde_enc)).cur_master)).connector).is_null())) {
        rc = sde_connector_pre_kickoff((*((*(sde_enc)).cur_master)).connector);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d kickoff conn%d failed rc %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_prepare_for_kickoff_processing\0".as_ptr()) as *const u8), (6902 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*((*((*(sde_enc)).cur_master)).connector)).base).id, rc) };
            ret = rc;
        }
    }
    if ((!((*(sde_enc)).cur_master).is_null()) && ((((((((is_cmd_mode) as i32)) != 0) && (((((*((*(sde_enc)).cur_master)).cont_splash_enabled) as i32)) != 0))) || ((!((*((*(sde_enc)).cur_master)).cont_splash_enabled)))))) {
        rc = sde_encoder_dce_setup(sde_enc, params);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to setup DSC: %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_prepare_for_kickoff_processing\0".as_ptr()) as *const u8), (6912 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
            ret = rc;
        }
    }
    sde_encoder_dce_flush(sde_enc);
    if ((!((*(sde_enc)).cur_master).is_null()) && ((!((*((*(sde_enc)).cur_master)).cont_splash_enabled)))) {
        sde_configure_qdss(sde_enc, (*((*(sde_enc)).cur_master)).hw_qdss, (*(sde_enc)).cur_master, (*(sde_kms)).qdss_enabled);
    }
    return ret;
}

// source line 6926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_encoder_delay_kickoff_processing(mut sde_enc: *mut sde_encoder_virt) {
    let mut current_ts: i64 = 0 as i64;
    let mut ept_ts: i64 = 0 as i64;
    let mut avr_step_fps: u32 = 0 as u32;
    let mut min_fps: u32 = (0 as u32);
    let mut qsync_mode: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut timeout_us: u64 = (0 as u64);
    let mut ept: u64 = 0 as u64;
    let mut next_vsync_time_ns: u64 = 0 as u64;
    let mut is_cmd_mode: bool = false;
    let mut is_vid_mode: bool = false;
    let mut atrace_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut drm_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut info: *mut msm_mode_info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    let mut sde_kms: *mut sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    let mut phy_enc: *mut sde_encoder_phys = (*(sde_enc)).cur_master;
    if (((((!(!((*(sde_enc)).cur_master).is_null()))) || ((!(!((*((*(sde_enc)).cur_master)).connector).is_null()))))) || ((!(!(sde_kms).is_null())))) {
        return;
    }
    drm_conn = (*((*(sde_enc)).cur_master)).connector;
    ept = (if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((38 as i32)) as isize))).value } else { (0 as u64) });
    if (!((ept) != 0)) {
        return;
    }
    qsync_mode = (((if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if (((((qsync_mode) != 0) || (((((((*(sde_enc)).disp_info).vrr_caps).arp_support) as i32)) != 0))) || (((((((*(sde_enc)).disp_info).vrr_caps).video_psr_support) as i32)) != 0)) {
        _sde_encoder_get_qsync_fps_callback((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((&raw mut (min_fps))) as *mut u32), (*(drm_conn)).state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector));
    }
    min_fps = (if (min_fps) != 0 { min_fps } else { (((10 as i32)) as u32) });
    fps = sde_encoder_get_fps((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    min_fps = { let mut __UNIQUE_ID_x__763: u32 = min_fps;
let mut __UNIQUE_ID_y__764: u32 = fps;
{
    {
    }
}
(if ((__UNIQUE_ID_x__763) < (__UNIQUE_ID_y__764)) { __UNIQUE_ID_x__763 } else { __UNIQUE_ID_y__764 }) };
    is_cmd_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((2 as i32)) as u32));
    is_vid_mode = sde_encoder_check_curr_mode((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder), (((1 as i32)) as u32));
    if ((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((((is_cmd_mode) as i32)) != 0))) && ((qsync_mode) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc:%d, ept:%llu not applicable for cmd mode with qsync enabled\0".as_ptr()) as *const u8), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ept);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    avr_step_fps = (*(info)).avr_step_fps;
    if (((((avr_step_fps) != 0) && ((((is_vid_mode) as i32)) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*((*(sde_enc)).cur_master)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw const (*((*((*((*(sde_enc)).cur_master)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw const (*((*((*((*(sde_enc)).cur_master)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    current_ts = ((ktime_get_ns()) as i64);
    ept_ts = (((if (avr_step_fps) != 0 { ((((ept).wrapping_sub((({ let __a: i64 = (((((1000000000 as i64)).wrapping_add(((avr_step_fps) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ((avr_step_fps) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64)))).wrapping_add((((1000000 as i64)) as u64))) } else { ((ept).wrapping_sub((((3000000 as i64)) as u64))) })) as i64);
    if ((ept_ts) <= (current_ts)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc:%d, ept elapsed; ept:%llu, ept_ts:%llu, current_ts:%llu\n\0".as_ptr()) as *const u8), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ept, ept_ts, current_ts);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8), (6988 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_mode, avr_step_fps, min_fps, fps, ktime_to_us(current_ts), ktime_to_us(ept_ts), (13107 as i32), (3235823343 as u32));
        return;
    }
    next_vsync_time_ns = (((({ let __a: i64 = (((((1000000000 as i64)).wrapping_add(((fps) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = ((fps) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((*(phy_enc)).last_vsync_timestamp))) as u64);
    if (((!((((qsync_mode) != 0) || ((avr_step_fps) != 0))))) && (((((ept_ts) as u64)) < (next_vsync_time_ns)))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8), (6997 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_mode, avr_step_fps, min_fps, fps, ktime_to_us(current_ts), ktime_to_us(((ept) as i64)), ktime_to_us(ept_ts), ktime_to_us(((next_vsync_time_ns) as i64)), ((is_cmd_mode) as i32), (17476 as i32), (3235823343 as u32));
        return;
    }
    timeout_us = (({ let __a: i64 = ((((((ept_ts).wrapping_sub(current_ts))).wrapping_add((((1000 as i32)) as i64)))).wrapping_sub((((1 as i32)) as i64))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    if ((timeout_us) > ((((10000000 as i64)) as u64))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[drm:%s:%d] enc:%d, invalid timeout_us:%llu; ept:%llu, ept_ts:%llu, cur_ts:%llu min_fps:%d, fps:%d, qsync_mode:%d, avr_step_fps:%d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8), (7007 as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), timeout_us, ept, ept_ts, current_ts, min_fps, fps, qsync_mode, avr_step_fps) };
}
 };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8), (7010 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_mode, avr_step_fps, min_fps, fps, ktime_to_us(current_ts), ktime_to_us(ept_ts), timeout_us, (60333 as i32), (3235823343 as u32));
        return;
    }
    snprintf((((&raw mut (atrace_buf))) as *mut u8), (64u64), ((b"schedule_timeout_%llu\0".as_ptr()) as *const u8), ept);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
    usleep_range((if ((timeout_us) > ((((1000 as i64)) as u64))) { ((timeout_us).wrapping_sub((((1000 as i64)) as u64))) } else { (0 as u64) }), timeout_us);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_delay_kickoff_processing\0".as_ptr()) as *const u8), (7020 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder)).is_null() { ((*((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), qsync_mode, avr_step_fps, min_fps, fps, ktime_to_us(current_ts), ktime_to_us(ept_ts), timeout_us, (21845 as i32), (3235823343 as u32));
}

// source line 7024
unsafe extern "C" fn mi_validate_mafr_panel(mut dsi_display: *mut dsi_display) -> i32 {
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        return ((1 as i32)).wrapping_neg();
    }
    if ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_switch {
        return ((1 as i32)).wrapping_neg();
    }
    if (((!(((((mi_get_panel_id_by_dsi_panel((*(dsi_display)).panel)) == ((((3 as i32)) as u32)))) && (((((((*((*(dsi_display)).panel)).id_config).build_id) as i32)) >= ((18 as i32)))))))) || ((((((*((*(dsi_display)).panel)).power_mode) == ((1 as i32)))) || ((((*((*(dsi_display)).panel)).power_mode) == ((2 as i32))))))) {
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 7042
unsafe extern "C" fn mi_update_mafr_status(mut dsi_display: *mut dsi_display, mut mafr_enable_flag: bool) -> i32 {
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid input for updating MAFR status\n\0".as_ptr()) as *const u8), ((b"mi_update_mafr_status\0".as_ptr()) as *const u8), (7045 as i32)) };
        return ((1 as i32)).wrapping_neg();
    }
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*((*(dsi_display)).panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((((((mafr_enable_flag) as i32)) != ((((*(mi_cfg)).mafr_enable_flag_) as i32)))) || (((((((*((*((*(dsi_display)).panel)).cur_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0) && ((((mafr_enable_flag) as i32)) != 0)))) {
        (*(mi_cfg)).last_mafr_enable_flag_ = (*(mi_cfg)).mafr_enable_flag_;
        (*(mi_cfg)).mafr_enable_flag_ = mafr_enable_flag;
        let mut ret: i32 = mi_dsi_panel_update_mafr_status((*(dsi_display)).panel, (((&raw mut (*(mi_cfg)).last_surface_view_roi)) as *mut dsi_rect));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Inval Param!\0".as_ptr()) as *const u8), ((b"mi_update_mafr_status\0".as_ptr()) as *const u8), (7059 as i32)) };
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] mafr state change from %d -> %d. change mode flag = %d.\n\0".as_ptr()) as *const u8), (((*(mi_cfg)).last_mafr_enable_flag_) as i32), (((*(mi_cfg)).mafr_enable_flag_) as i32), (((*((*((*(dsi_display)).panel)).cur_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s:%d] mafr state change from %d -> %d. change mode flag = %d.\n\0".as_ptr()) as *const u8), ((b"mi_update_mafr_status\0".as_ptr()) as *const u8), (7063 as i32), (((*(mi_cfg)).last_mafr_enable_flag_) as i32), (((*(mi_cfg)).mafr_enable_flag_) as i32), (((*((*((*(dsi_display)).panel)).cur_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) };
            }
        }
    }
    return ((mafr_enable_flag) as i32);
}

// source line 7069
unsafe extern "C" fn mi_sde_encoder_is_mafr_enabled(mut drm_enc: *mut drm_encoder) -> bool {
    let mut bridge: *mut drm_bridge = drm_bridge_chain_get_first_bridge(drm_enc);
    if (!(!(bridge).is_null())) {
        return ((0 as i32)) != 0;
    }
    let mut c_bridge: *mut dsi_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
    if (((!(!(c_bridge).is_null()))) || (((mi_validate_mafr_panel((*(c_bridge)).display)) != ((0 as i32))))) {
        return ((0 as i32)) != 0;
    }
    let mut sde_enc: *mut sde_encoder_virt = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((((((*(sde_enc)).disp_info).intf_type) != ((16 as i32)))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid interface type\n\0".as_ptr()) as *const u8), ((b"mi_sde_encoder_is_mafr_enabled\0".as_ptr()) as *const u8), (7085 as i32)) };
        return ((0 as i32)) != 0;
    }
    let mut drm_conn: *mut drm_connector = (*((*(sde_enc)).cur_master)).connector;
    if (((!(!(drm_conn).is_null()))) || ((!(!((*(drm_conn)).state).is_null())))) {
        return ((0 as i32)) != 0;
    }
    let mut mafr_enable_flag: bool = ((if ((if ((!((*(drm_conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(drm_conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((11 as i32)) as isize))).value } else { (0 as u64) })) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (mi_update_mafr_status((*(c_bridge)).display, mafr_enable_flag)) != 0;
}

// source line 7099
unsafe extern "C" fn sde_encoder_set_flush_sync_mode(mut sde_enc: *mut sde_encoder_virt) {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut async_flush_en: bool = ((0 as i32)) != 0;
    cstate = { {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    cur_master = (*(sde_enc)).cur_master;
    if (((((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_ctl).is_null()))))) || ((!((((*((*(cur_master)).hw_ctl)).ops).enable_sync_mode).is_some())))) {
        return;
    }
    async_flush_en = ((if ((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((29 as i32)) as isize))).value } else { (0 as u64) })) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    if (((((drm_crtc_state::__bf_get_active_changed((((*((*(sde_enc)).crtc)).state) as *const drm_crtc_state))) as i32)) != 0) || (((((*(cur_master)).cont_splash_enabled) as i32)) != 0)) {
        async_flush_en = ((1 as i32)) != 0;
    }
    ((((*((*(cur_master)).hw_ctl)).ops).enable_sync_mode).unwrap_unchecked())((*(cur_master)).hw_ctl, async_flush_en);
}

// source line 7122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_prepare_for_kickoff(mut drm_enc: *mut drm_encoder, mut params: *mut sde_encoder_kickoff_params) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut needs_hw_reset: bool = false;
    let mut is_cmd_mode: bool = false;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut disp_info: *mut msm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_info);
    '__lbl_end: {
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        needs_hw_reset = ((0 as i32)) != 0;
        ret = (0 as i32);
        if (((((((!(!(drm_enc).is_null()))) || ((!(!(params).is_null()))))) || ((!(!((*(drm_enc)).dev).is_null()))))) || ((!(!((*((*(drm_enc)).dev)).dev_private).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (7135 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        sde_kms = sde_encoder_get_kms(drm_enc);
        if (!(!(sde_kms).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        disp_info = (((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info);
        sde_crtc = { {
}
((((((((*(sde_enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (7147 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*((*(drm_enc)).dev)).primary)).index, (3235823343 as u32));
        cur_master = (*(sde_enc)).cur_master;
        is_cmd_mode = sde_encoder_check_curr_mode(drm_enc, (((2 as i32)) as u32));
        if ((!(cur_master).is_null()) && (!((*(cur_master)).connector).is_null())) {
            (*(sde_enc)).frame_trigger_mode = (((if ((!((*((*(cur_master)).connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(cur_master)).connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((35 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        }
        _sde_encoder_helper_hdr_plus_mempool_update(sde_enc);
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (0 as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                (*(params)).frame_trigger_mode = (*(sde_enc)).frame_trigger_mode;
                (*(params)).recovery_events_enabled = (*(sde_enc)).recovery_events_enabled;
                if !(phys).is_null() {
                    if ((((((((*(sde_enc)).disp_info).vrr_caps).vrr_support) as i32)) != 0) && (((ktime_compare(hrtimer_get_expires((((((&raw mut ((*(phys)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer)) as *const hrtimer)), ktime_get())) > ((0 as i32))))) {
                        hrtimer_cancel((((&raw mut ((*(phys)).sde_vrr_cfg).self_refresh_timer)) as *mut hrtimer));
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (7170 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
                    }
                    if (((*(phys)).ops).prepare_for_kickoff).is_some() {
                        rc = ((((*(phys)).ops).prepare_for_kickoff).unwrap_unchecked())(phys, params);
                        if (rc) != 0 {
                            ret = rc;
                        }
                    }
                    if (((*(phys)).enable_state) == ((((5 as i32)) as u32))) {
                        needs_hw_reset = ((1 as i32)) != 0;
                    }
                    _sde_encoder_setup_dither(phys);
                    if ((!((*(sde_enc)).cur_master).is_null()) && (((if !((*((*(sde_enc)).cur_master)).connector).is_null() { (((*({ {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0)) {
                        _helper_flush_qsync(phys);
                    }
                }
            }
        }
        if sde_encoder_has_dpu_ctl_op_sync(drm_enc) {
            sde_encoder_set_flush_sync_mode(sde_enc);
        }
        if (((((((is_cmd_mode) as i32)) != 0) && (!((*(sde_enc)).cur_master).is_null()))) && (((((if !((*((*(sde_enc)).cur_master)).connector).is_null() { (((*({ {
}
((((((((*((*(sde_enc)).cur_master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_updated) as i32) } else { (0 as i32) })) != 0) || ((((_sde_encoder_is_autorefresh_enabled(sde_enc)) as i32)) != 0)))) {
            _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
        }
        rc = sde_encoder_resource_control(drm_enc, (((1 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d resource kickoff failed rc %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (7200 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
            ret = rc;
            break '__lbl_end;
        }
        ret = _sde_encoder_prepare_for_kickoff_processing(drm_enc, params, sde_enc, sde_kms, needs_hw_reset, is_cmd_mode);
    } // label: end
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_encoder_prepare_for_kickoff\0".as_ptr()) as *const u8), (0 as i32));
    return ret;
    0 as i32
}

// source line 7214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_vid_wait_for_active(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut mode: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut ln_cnt: i32 = 0 as i32;
    let mut min_ln_cnt: u32 = 0 as u32;
    let mut active_mark_region: u32 = 0 as u32;
    let mut vrefresh: u32 = 0 as u32;
    let mut frame_us: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut retry: u32 = 0 as u32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_vid_wait_for_active\0".as_ptr()) as *const u8), (7224 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (((!(!(phys).is_null()))) || ((((((*(phys)).ops).is_master).is_some()) && ((!(((((*(phys)).ops).is_master).unwrap_unchecked())(phys))))))) {
                continue '__kf_loop_1;
            }
            if (!((((*(phys)).ops).get_line_count).is_some())) {
                return ((22 as i32)).wrapping_neg();
            }
            mode = (*(phys)).cached_mode;
            if (((((((mode).vtotal) as i32)) <= ((((mode).vsync_start) as i32)))) || ((!(((mode).vdisplay) != 0)))) {
                return ((22 as i32)).wrapping_neg();
            }
            min_ln_cnt = (((((((mode).vtotal) as i32)).wrapping_sub((((mode).vsync_start) as i32)))) as u32);
            active_mark_region = ((((min_ln_cnt).wrapping_add((((mode).vdisplay) as u32)))).wrapping_sub((({ let __a: i32 = (((mode).vdisplay) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)));
            vrefresh = ((drm_mode_vrefresh((((((&raw mut (mode))) as *mut drm_display_mode)) as *const drm_display_mode))) as u32);
            frame_us = (if (vrefresh) != 0 { { let __a: u32 = (((((1000000 as u32)).wrapping_add(vrefresh))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = vrefresh; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { (16667 as u32) });
            retry = { let mut __UNIQUE_ID_v__766: u32 = { let __a: u32 = ((((frame_us).wrapping_add((200 as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (200 as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __UNIQUE_ID_l__767: u32 = (50 as u32);
let mut __UNIQUE_ID_h__768: u32 = (150 as u32);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__766) >= (__UNIQUE_ID_h__768)) { __UNIQUE_ID_h__768 } else { (if ((__UNIQUE_ID_v__766) <= (__UNIQUE_ID_l__767)) { __UNIQUE_ID_l__767 } else { __UNIQUE_ID_v__766 }) }) };
            '__kf_loop_2: while ({ let __old = retry; let __nv = (__old).wrapping_sub(1); retry = __nv; __old }) != 0 {
                ln_cnt = ((((*(phys)).ops).get_line_count).unwrap_unchecked())(phys);
                if ((ln_cnt) < ((0 as i32))) {
                    return ln_cnt;
                }
                if ((((((ln_cnt) as u32)) >= (min_ln_cnt))) && (((((ln_cnt) as u32)) < (active_mark_region)))) {
                    return (0 as i32);
                }
                usleep_range((((150 as i32)) as u64), (((250 as i32)) as u64));
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 7270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_kickoff(mut drm_enc: *mut drm_encoder, mut config_changed: bool) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut i: u32 = 0 as u32;
    let mut c_bridge: *mut dsi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut adj_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_kickoff\0".as_ptr()) as *const u8), (7284 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_kickoff\0".as_ptr()) as *const u8), (0 as i32));
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    bridge = drm_bridge_chain_get_first_bridge(drm_enc);
    if ((((((*(sde_enc)).disp_info).intf_type) == ((16 as i32)))) && (!(bridge).is_null())) {
        c_bridge = { {
}
(((((((bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_bridge) };
        if !(c_bridge).is_null() {
            dsi_display = (*(c_bridge)).display;
            adj_mode = (*(c_bridge)).dsi_mode;
        }
    }
    if (*(sde_enc)).delay_kickoff {
        let mut loop_count: u32 = (((20 as i32)) as u32);
        let mut sleep: u32 = { let __a: u32 = (((100000 as i32)) as u32); let __b: u32 = loop_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (loop_count))) { break '__kf_loop_1; }
                usleep_range(((sleep) as u64), ((((sleep).wrapping_mul((((2 as i32)) as u32)))) as u64));
                if (!((*(sde_enc)).delay_kickoff)) {
                    break '__kf_loop_1;
                }
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_kickoff\0".as_ptr()) as *const u8), (7312 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (13107 as i32), (3235823343 as u32));
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_kickoff\0".as_ptr()) as *const u8), (7318 as i32)) };
        return;
    }
    if !((*(sde_enc)).cur_master).is_null() {
        _sde_encoder_update_retire_txq((*(sde_enc)).cur_master, sde_kms);
    }
    if ((((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && (((((*(sde_enc)).disp_info).intf_type) == ((16 as i32)))))) && (((((adj_mode).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0)) {
        if ((((mi_get_panel_id_by_dsi_panel((*(dsi_display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(dsi_display)).panel)) == ((((8 as i32)) as u32))))) {
            mutex_lock((((&raw mut (*((*(dsi_display)).panel)).panel_lock)) as *mut mutex));
            sde_encoder_vid_wait_for_active(drm_enc);
        }
    }
    _sde_encoder_delay_kickoff_processing(sde_enc);
    _sde_encoder_kickoff_phys(sde_enc, config_changed);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).handle_post_kickoff).is_some())) {
                ((((*(phys)).ops).handle_post_kickoff).unwrap_unchecked())(phys);
            }
        }
    }
    if ((((((*(sde_enc)).autorefresh_solver_disable) as i32)) != 0) && ((!(_sde_encoder_is_autorefresh_enabled(sde_enc))))) {
        _sde_encoder_update_rsc_client(drm_enc, ((1 as i32)) != 0);
    }
    if ((((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && (((((*(sde_enc)).disp_info).intf_type) == ((16 as i32)))))) && (((((adj_mode).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0)) {
        if ((((mi_get_panel_id_by_dsi_panel((*(dsi_display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(dsi_display)).panel)) == ((((8 as i32)) as u32))))) {
            dsi_panel_video_mode_pre_aod_locked((*(dsi_display)).panel);
            dsi_panel_gamma_switch_locked((*(dsi_display)).panel);
            dsi_panel_video_mode_post_aod_locked((*(dsi_display)).panel);
            mutex_unlock((((&raw mut (*((*(dsi_display)).panel)).panel_lock)) as *mut mutex));
            if (((((((mi_disp_lhbm_fod_enabled((*(dsi_display)).panel)) as i32)) != 0) && (((((adj_mode).timing).refresh_rate) != ((((30 as i32)) as u32)))))) && ((((is_aod_and_panel_initialized((*(dsi_display)).panel)) as i32)) != 0)) {
                mi_disp_lhbm_fod_allow_tx_lhbm(dsi_display, ((1 as i32)) != 0);
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"encoder_kickoff\0".as_ptr()) as *const u8), (0 as i32));
    if sde_encoder_is_built_in_display(drm_enc) {
        mi_sde_encoder_is_mafr_enabled(drm_enc);
    }
}

// source line 7381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_get_pp_line_count(mut drm_enc: *mut drm_encoder, mut info: *mut sde_hw_pp_vsync_info) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((!(!(drm_enc).is_null()))) || ((!(!(info).is_null())))) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((((((!(phys).is_null()) && (!((*(phys)).hw_intf).is_null()))) && (!((*(phys)).hw_pp).is_null()))) && ((((*((*(phys)).hw_intf)).ops).get_vsync_info).is_some())) {
                ret = ((((*((*(phys)).hw_intf)).ops).get_vsync_info).unwrap_unchecked())((*(phys)).hw_intf, ((((info).wrapping_offset((i) as isize))) as *mut sde_hw_pp_vsync_info));
                if (!((ret) != 0)) {
                    ((*(info).wrapping_offset((i) as isize))).pp_idx = (((*((*(phys)).hw_pp)).idx).wrapping_sub((((1 as i32)) as u32)));
                    ((*(info).wrapping_offset((i) as isize))).intf_idx = (((*((*(phys)).hw_intf)).idx).wrapping_sub((((1 as i32)) as u32)));
                }
            }
        }
    }
}

// source line 7407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_transfer_time(mut drm_enc: *mut drm_encoder, mut transfer_time_us: *mut u32) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    if (((!(!(drm_enc).is_null()))) || ((!(!(transfer_time_us).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]bad arg: encoder:%d transfer_time:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_transfer_time\0".as_ptr()) as *const u8), (7415 as i32), (((!(!(drm_enc).is_null()))) as i32), (((!(!(transfer_time_us).is_null()))) as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    info = (((&raw mut (*(sde_enc)).mode_info)) as *mut msm_mode_info);
    (*(transfer_time_us)) = (*(info)).mdp_transfer_time_us;
}

// source line 7425
unsafe extern "C" fn sde_encoder_get_idle_fps(mut sde_enc: *mut sde_encoder_virt) -> u32 {
    let mut curr_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut fps: u32 = 0 as u32;
    if (!((((*(sde_enc)).disp_info).vrr_caps).video_psr_support)) {
        return ((*(sde_enc)).mode_info).frame_rate;
    }
    phys_enc = (*(sde_enc)).cur_master;
    if (((!(!(phys_enc).is_null()))) || ((!(!(((*(phys_enc)).sde_vrr_cfg).curr_freq_pattern).is_null())))) {
        return (((1 as i32)) as u32);
    }
    curr_freq_pattern = ((*(phys_enc)).sde_vrr_cfg).curr_freq_pattern;
    fps = { let __a: u32 = (*((*(curr_freq_pattern)).freq_stepping_seq).wrapping_offset(((((*(curr_freq_pattern)).length).wrapping_sub((((1 as i32)) as u32)))) as isize)); let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return fps;
}

// source line 7444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_get_kickoff_timeout_ms(mut drm_enc: *mut drm_encoder) -> u32 {
    let mut src_enc: *mut drm_encoder = drm_enc;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut fps: u32 = 0 as u32;
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_get_kickoff_timeout_ms\0".as_ptr()) as *const u8), (7452 as i32)) };
        return (((84 as i32)) as u32);
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        return (((84 as i32)) as u32);
    }
    if sde_encoder_in_clone_mode(drm_enc) {
        src_enc = sde_crtc_get_src_encoder_of_clone((*(drm_enc)).crtc);
    }
    if (!(!(src_enc).is_null())) {
        return (((84 as i32)) as u32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((43 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (((100000 as i32)) as u32);
    }
    sde_enc = { {
}
(((((((src_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    fps = sde_encoder_get_idle_fps(sde_enc);
    if (((!((fps) != 0))) || (((fps) >= ((((24 as i32)) as u32))))) {
        return (((84 as i32)) as u32);
    } else {
        return (({ let __a: u32 = (((1000 as i32)) as u32); let __b: u32 = fps; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((2 as i32)) as u32)));
    }
    0 as u32
}

// source line 7478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_avr_status(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut is_vid_mode: bool = false;
    if (!(!(drm_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    master = (*(sde_enc)).cur_master;
    is_vid_mode = sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32));
    if (((((!(!(master).is_null()))) || ((!(is_vid_mode))))) || ((!(((if !((*(master)).connector).is_null() { (*({ {
}
((((((((*(master)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).qsync_mode } else { (0 as u32) })) != 0)))) {
        return ((61 as i32)).wrapping_neg();
    }
    if (!((((*((*(master)).hw_intf)).ops).get_avr_status).is_some())) {
        return ((95 as i32)).wrapping_neg();
    }
    return ((((((*((*(master)).hw_intf)).ops).get_avr_status).unwrap_unchecked())((*(master)).hw_intf)) as i32);
}

// source line 7499
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_reset_mixers(mut phys_enc: *mut sde_encoder_phys, mut fb: *mut drm_framebuffer) -> i32 {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut mixer: sde_hw_mixer_cfg = core::mem::zeroed::<sde_hw_mixer_cfg>();
    let mut lm_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut lm_valid: bool = ((0 as i32)) != 0;
    if (((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_reset_mixers\0".as_ptr()) as *const u8), (7508 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    drm_enc = (*(phys_enc)).parent;
    memset((((((&raw mut (mixer))) as *mut sde_hw_mixer_cfg)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    if (((*((*(phys_enc)).hw_ctl)).ops).clear_all_blendstages).is_some() {
        ((((*((*(phys_enc)).hw_ctl)).ops).clear_all_blendstages).unwrap_unchecked())((*(phys_enc)).hw_ctl);
    }
    sde_rm_init_hw_iter((((&raw mut (lm_iter))) as *mut sde_rm_hw_iter), ((*(drm_enc)).base).id, (((2 as i32)) as u32));
    '__kf_loop_1: while sde_rm_get_hw((((&raw mut (*((*(phys_enc)).sde_kms)).rm)) as *mut sde_rm), (((&raw mut (lm_iter))) as *mut sde_rm_hw_iter)) {
        let mut hw_lm: *mut sde_hw_mixer = to_sde_hw_mixer((lm_iter).hw);
        if (!(!(hw_lm).is_null())) {
            continue '__kf_loop_1;
        }
        if (((*((*(phys_enc)).hw_ctl)).ops).update_bitmask_mixer).is_some() {
            ((((*((*(phys_enc)).hw_ctl)).ops).update_bitmask_mixer).unwrap_unchecked())((*(phys_enc)).hw_ctl, (*(hw_lm)).idx, ((1 as i32)) != 0);
        }
        if !(fb).is_null() {
            if lm_valid {
                continue '__kf_loop_1;
            }
            (mixer).out_height = (*(fb)).height;
            (mixer).out_width = (*(fb)).width;
            if (((*(hw_lm)).ops).setup_mixer_out).is_some() {
                ((((*(hw_lm)).ops).setup_mixer_out).unwrap_unchecked())(hw_lm, (((&raw mut (mixer))) as *mut sde_hw_mixer_cfg));
            }
        }
        lm_valid = ((1 as i32)) != 0;
        if (((*((*(phys_enc)).hw_ctl)).ops).setup_blendstage).is_some() {
            ((((*((*(phys_enc)).hw_ctl)).ops).setup_blendstage).unwrap_unchecked())((*(phys_enc)).hw_ctl, (*(hw_lm)).idx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_stage_cfg), ((0 as i32)) != 0);
        }
        if (((*(hw_lm)).ops).clear_all_blendstages).is_some() {
            ((((*(hw_lm)).ops).clear_all_blendstages).unwrap_unchecked())(hw_lm);
        }
        if (((*((*(phys_enc)).hw_ctl)).ops).set_active_lms).is_some() {
            ((((*((*(phys_enc)).hw_ctl)).ops).set_active_lms).unwrap_unchecked())((*(phys_enc)).hw_ctl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        }
        if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).set_active_fetch_pipes).is_some())) {
            ((((*((*(phys_enc)).hw_ctl)).ops).set_active_fetch_pipes).unwrap_unchecked())((*(phys_enc)).hw_ctl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        }
        if ((!((*(phys_enc)).hw_ctl).is_null()) && ((((*((*(phys_enc)).hw_ctl)).ops).set_active_pipes).is_some())) {
            ((((*((*(phys_enc)).hw_ctl)).ops).set_active_pipes).unwrap_unchecked())((*(phys_enc)).hw_ctl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        }
    }
    if (!(lm_valid)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d lm not found\n\0".as_ptr()) as *const u8), ((b"sde_encoder_helper_reset_mixers\0".as_ptr()) as *const u8), (7565 as i32), (if !({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) }).is_null() { (((*({ {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) })).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 7571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_hw_fence_sw_override(mut phys_enc: *mut sde_encoder_phys, mut ctl: *mut sde_hw_ctl) {
    if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).hw_fence_trigger_sw_override).is_some())))) {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_helper_hw_fence_sw_override\0".as_ptr()) as *const u8), (7578 as i32), ((-1i128) as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(ctl)).idx, (if (((*(ctl)).ops).get_hw_fence_status).is_some() { ((((*(ctl)).ops).get_hw_fence_status).unwrap_unchecked())(ctl) } else { (60333 as i32) }), (3235823343 as u32));
    sde_encoder_helper_reset_mixers(phys_enc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer));
    ((((*(ctl)).ops).hw_fence_trigger_sw_override).unwrap_unchecked())(ctl);
}

// source line 7583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_update_periph_flush(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_periph_flush\0".as_ptr()) as *const u8), (7591 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*((*(phys)).hw_intf)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw const (*((*((*(phys)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw const (*((*((*(phys)).hw_intf)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0)) {
                return ((95 as i32)).wrapping_neg();
            }
            if ((!(phys).is_null()) && (!((*(phys)).hw_ctl).is_null())) {
                ctl = (*(phys)).hw_ctl;
                ((((*(ctl)).ops).update_bitmask).unwrap_unchecked())(ctl, (((6 as i32)) as u32), (*((*(phys)).hw_intf)).idx, ((1 as i32)) != 0);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_update_periph_flush\0".as_ptr()) as *const u8), (7606 as i32), ((-1i128) as i32), (*((*(phys)).hw_intf)).idx, (3235823343 as u32));
            }
        }
    }
    return (0 as i32);
}

// source line 7613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_prepare_commit(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_prepare_commit\0".as_ptr()) as *const u8), (7621 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if !((*(sde_enc)).cur_master).is_null() {
        sde_connector_set_qsync_params((*((*(sde_enc)).cur_master)).connector);
        sde_connector_set_vrr_params((*((*(sde_enc)).cur_master)).connector);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys).is_null()) && ((((*(phys)).ops).prepare_commit).is_some())) {
                ((((*(phys)).ops).prepare_commit).unwrap_unchecked())(phys);
            }
            if ((!(phys).is_null()) && ((((*(phys)).enable_state) == ((((5 as i32)) as u32))))) {
                ret = ((110 as i32)).wrapping_neg();
            }
            if ((!(phys).is_null()) && (!((*(phys)).hw_ctl).is_null())) {
                ctl = (*(phys)).hw_ctl;
                if (((!((*(sde_enc)).idle_pc_restore))) && ((((*(ctl)).ops).clear_pending_flush).is_some())) {
                    ((((*(ctl)).ops).clear_pending_flush).unwrap_unchecked())(ctl);
                }
            }
        }
    }
    if ((!((*(sde_enc)).cur_master).is_null()) && (!((*((*(sde_enc)).cur_master)).connector).is_null())) {
        rc = sde_connector_prepare_commit((*((*(sde_enc)).cur_master)).connector);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d prepare commit failed conn %d rc %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_prepare_commit\0".as_ptr()) as *const u8), (7660 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*((*((*(sde_enc)).cur_master)).connector)).base).id, rc) };
        }
    }
    return ret;
}

// source line 7666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_setup_misr(mut phys_enc: *mut sde_encoder_phys, mut enable: bool, mut frame_count: u32) {
    if (!(!(phys_enc).is_null())) {
        return;
    }
    if ((!((*(phys_enc)).hw_intf).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).setup_misr).is_some())) {
        ((((*((*(phys_enc)).hw_intf)).ops).setup_misr).unwrap_unchecked())((*(phys_enc)).hw_intf, enable, frame_count);
    }
}

// source line 7677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_collect_misr(mut phys_enc: *mut sde_encoder_phys, mut nonblock: bool, mut misr_value: *mut u32) -> i32 {
    if (!(!(phys_enc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return (if ((!((*(phys_enc)).hw_intf).is_null()) && ((((*((*(phys_enc)).hw_intf)).ops).collect_misr).is_some())) { ((((*((*(phys_enc)).hw_intf)).ops).collect_misr).unwrap_unchecked())((*(phys_enc)).hw_intf, nonblock, misr_value) } else { ((524 as i32)).wrapping_neg() });
}

// source line 7689
unsafe extern "C" fn _sde_encoder_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = (((*(s)).private) as *mut sde_encoder_virt);
    mutex_lock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(!(phys).is_null())) {
                continue '__kf_loop_1;
            }
            seq_printf(s, ((b"intf:%d    vsync:%8d     underrun:%8d    \0".as_ptr()) as *const u8), (((*(phys)).intf_idx).wrapping_sub((((1 as i32)) as u32))), atomic_read((((((&raw mut (*(phys)).vsync_cnt)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(phys)).underrun_cnt)) as *mut atomic_t)) as *const atomic_t)));
            match (((*(phys)).intf_mode) as i128) {
                2 => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: video\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: command\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: wb block\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: wb line\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                0 => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: none\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    seq_puts(s, ((b"mode: ???\n\0".as_ptr()) as *const u8));
                    break '__kf_sw_2;
                },
            }
        }
    }
    mutex_unlock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 7737
unsafe extern "C" fn _sde_encoder_debugfs_status_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_encoder_status_show), (*(inode)).i_private);
}

// source line 7743
unsafe extern "C" fn _sde_encoder_arp_sim_mode_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut buff_copy: u64 = 0 as u64;
    let mut sim_mode: u32 = (0 as u32);
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
    if (!(!(sde_enc).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buff_copy = { let mut __UNIQUE_ID_x__771: u64 = count;
let mut __UNIQUE_ID_y__772: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__771) < (__UNIQUE_ID_y__772)) { __UNIQUE_ID_x__771 } else { __UNIQUE_ID_y__772 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buff_copy)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buff_copy) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (sim_mode))) as *mut u32))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode = sim_mode;
    if (((((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode) >= ((((3 as i32)) as u32))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (((((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode) == ((0 as u32))) {
        ((*(sde_enc)).vrr_info).debugfs_arp_te_in_ms = (((*(sde_enc)).vrr_info).sim_arp_panel_mode).arp_te_time_in_ms;
    }
    return ((count) as i64);
}

// source line 7778
unsafe extern "C" fn _sde_encoder_parse_freq_step_table(mut sde_enc: *mut sde_encoder_virt) -> i64 {
    let mut length: u32 = (0 as u32);
    let mut count: u32 = (0 as u32);
    let mut freq_pattern_arr32: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u32 = (0 as u32);
    let mut k: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut freq_pattern: *mut msm_debugfs_freq_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_debugfs_freq_pattern);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset((i) as isize))) == ((0 as u32))) {
                break '__kf_loop_1;
            }
            { let __old = length; let __nv = (__old).wrapping_add(1); length = __nv; __old };
        }
    }
    count = { let __a: u32 = length; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (!(!(((*(sde_enc)).vrr_info).debugfs_freq_pattern).is_null())) {
        freq_pattern = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_debugfs_freq_pattern);
        if (!(!(freq_pattern).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate freq_pattern memory\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_parse_freq_step_table\0".as_ptr()) as *const u8), (7799 as i32)) };
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        ((*(sde_enc)).vrr_info).debugfs_freq_pattern = freq_pattern;
    } else {
        freq_pattern = ((*(sde_enc)).vrr_info).debugfs_freq_pattern;
    }
    (*(((*(sde_enc)).mode_info).freq_step_list)).count = count;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
            if !(((((i) as u32)) < (length))) { break '__kf_loop_2; }
            (*(freq_pattern)).frame_interval = (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset((i) as isize));
            (*(freq_pattern)).num_freq_steps = (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize));
            { let __old = len; let __nv = __old.wrapping_add((*(freq_pattern)).num_freq_steps); len = __nv; __nv };
            { let __old = freq_pattern; let __nv = (__old).wrapping_offset(1); freq_pattern = __nv; __old };
        }
    }
    if (!(!((*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).freq_stepping_seq).is_null())) {
        freq_pattern_arr32 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((len) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(freq_pattern_arr32).is_null())) {
            kfree(((freq_pattern) as *const core::ffi::c_void));
            ((*(sde_enc)).vrr_info).debugfs_freq_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_debugfs_freq_pattern);
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_parse_freq_step_table\0".as_ptr()) as *const u8), (7820 as i32)) };
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
    } else {
        freq_pattern_arr32 = (*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).freq_stepping_seq;
    }
    freq_pattern = ((*(sde_enc)).vrr_info).debugfs_freq_pattern;
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_3; }
            {
                j = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(freq_pattern).wrapping_offset((i) as isize))).num_freq_steps))) { break '__kf_loop_4; }
                    (*(freq_pattern_arr32).wrapping_offset((k) as isize)) = ((*(freq_pattern).wrapping_offset((i) as isize))).frame_interval;
                    { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old };
                }
            }
        }
    }
    (*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).freq_stepping_seq = freq_pattern_arr32;
    (*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).index = (0 as u32);
    (*(((*(sde_enc)).vrr_info).debugfs_freq_pattern)).length = len;
    return (0 as i64);
}

// source line 7843
unsafe extern "C" fn _sde_encoder_arp_freq_steps_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut buff_copy: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__773: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__774: u64 = 0 as u64;
    static mut freq_patterrn_arr32: [u32; 5] = [0 as u32; 5];
    '__lbl_out: {
        buff_copy = (0 as u64);
        rc = (0 as i32);
        buff_copy = { let mut __UNIQUE_ID_x__773: u64 = count;
let mut __UNIQUE_ID_y__774: u64 = (((512 as i32)) as u64);
(if ((__UNIQUE_ID_x__773) < (__UNIQUE_ID_y__774)) { __UNIQUE_ID_x__773 } else { __UNIQUE_ID_y__774 }) };
        if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
        if (!(!(sde_enc).is_null())) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buff_copy)) != 0 {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buff_copy) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%u %u %u %u %u\0".as_ptr()) as *const u8), (((((((&raw mut (freq_patterrn_arr32))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (freq_patterrn_arr32))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32), (((((((&raw mut (freq_patterrn_arr32))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32), (((((((&raw mut (freq_patterrn_arr32))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32), (((((((&raw mut (freq_patterrn_arr32))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as *mut u32))) > ((5 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] Frequency pattern exceeding count\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_arp_freq_steps_write\0".as_ptr()) as *const u8), (7871 as i32)) };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ((*(sde_enc)).vrr_info).debugfs_freq_array = (((&raw mut (freq_patterrn_arr32))) as *mut u32);
        rc = ((_sde_encoder_parse_freq_step_table(sde_enc)) as i32);
        return ((count) as i64);
    } // label: out
    return ((rc) as i64);
    0 as i64
}

// source line 7882
unsafe extern "C" fn _sde_encoder_misr_setup(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut buff_copy: u64 = 0 as u64;
    let mut frame_count: u32 = 0 as u32;
    let mut enable: u32 = 0 as u32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
    if (!(!(sde_enc).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
    if sde_kms_is_secure_session_inprogress(sde_kms) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d misr enable/disable not allowed\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return ((((524 as i32)).wrapping_neg()) as i64);
    }
    buff_copy = { let mut __UNIQUE_ID_x__775: u64 = count;
let mut __UNIQUE_ID_y__776: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__775) < (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buff_copy)) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buff_copy) as isize)) = (0 as u8);
    if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%u %u\0".as_ptr()) as *const u8), (((&raw mut (enable))) as *mut u32), (((&raw mut (frame_count))) as *mut u32))) != ((2 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    atomic_set((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t), ((enable) as i32));
    (*(sde_enc)).misr_reconfigure = ((1 as i32)) != 0;
    (*(sde_enc)).misr_frame_count = frame_count;
    return ((count) as i64);
}

// source line 7925
unsafe extern "C" fn _sde_encoder_arp_sim_mode_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 257] = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
    len = scnprintf((((&raw mut (buf))) as *mut u8), (257u64), ((b"mode %d arp_te_time_in_ms %u\n\0".as_ptr()) as *const u8), (((*(sde_enc)).vrr_info).sim_arp_panel_mode).mode, (((*(sde_enc)).vrr_info).sim_arp_panel_mode).arp_te_time_in_ms);
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((257u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((257u64)))) || ((copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 7955
unsafe extern "C" fn _sde_encoder_arp_freq_steps_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 21] = { let mut __init: [u8; 21] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
    if (!(!(((*(sde_enc)).vrr_info).debugfs_freq_array).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    len = scnprintf((((&raw mut (buf))) as *mut u8), (21u64), ((b"%u %u %u %u %u\n\0".as_ptr()) as *const u8), (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset(((0 as i32)) as isize)), (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset(((1 as i32)) as isize)), (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset(((2 as i32)) as isize)), (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset(((3 as i32)) as isize)), (*(((*(sde_enc)).vrr_info).debugfs_freq_array).wrapping_offset(((4 as i32)) as isize)));
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((21u64))))) {
        return (0 as i64);
    }
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 7991
unsafe extern "C" fn _sde_encoder_misr_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut i: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut rc: i32 = 0 as i32;
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut misr_value: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_buff_check: {
            sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
            i = (0 as i32);
            len = (0 as i32);
            buf = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            sde_enc = (((*(file)).private_data) as *mut sde_encoder_virt);
            sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
            if (!(!(sde_kms).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if sde_kms_is_secure_session_inprogress(sde_kms) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d misr read not allowed\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                return ((((524 as i32)).wrapping_neg()) as i64);
            }
            drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
            rc = pm_runtime_resume_and_get((*((*(drm_enc)).dev)).dev);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_misr_read\0".as_ptr()) as *const u8), (8020 as i32), rc) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_encoder_misr_read\0".as_ptr()) as *const u8), (8021 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                return ((rc) as i64);
            }
            sde_vm_lock(sde_kms);
            if (!(sde_vm_owns_hw(sde_kms))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (!((atomic_read((((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"disabled\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                break '__lbl_buff_check;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                    phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                    misr_value = (0 as u32);
                    if (((!(!(phys).is_null()))) || ((!((((*(phys)).ops).collect_misr).is_some())))) {
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"invalid\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid misr ops\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_misr_read\0".as_ptr()) as *const u8), (8045 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        continue '__kf_loop_1;
                    }
                    rc = ((((*(phys)).ops).collect_misr).unwrap_unchecked())(phys, ((0 as i32)) != 0, (((&raw mut (misr_value))) as *mut u32));
                    if (rc) != 0 {
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"invalid\n\0".as_ptr()) as *const u8))); len = __nv; __nv };
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to collect misr %d\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_misr_read\0".as_ptr()) as *const u8), (8054 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                        continue '__kf_loop_1;
                    } else {
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"Intf idx:%d\n\0".as_ptr()) as *const u8), (((*(phys)).intf_idx).wrapping_sub((((1 as i32)) as u32))))); len = __nv; __nv };
                        { let __old = len; let __nv = __old.wrapping_add(scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((256 as i32)).wrapping_sub(len))) as u64), ((b"0x%x\n\0".as_ptr()) as *const u8), misr_value)); len = __nv; __nv };
                    }
                }
            }
        } // label: buff_check
        if ((count) <= (((len) as u64))) {
            len = (0 as i32);
            break '__lbl_end;
        }
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            len = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: end
    sde_vm_unlock(sde_kms);
    pm_runtime_put_sync((*((*(drm_enc)).dev)).dev);
    return ((len) as i64);
    0 as i64
}

// source line 8084
unsafe extern "C" fn _sde_encoder_init_debugfs(mut drm_enc: *mut drm_encoder) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut i: i32 = 0 as i32;
    static debugfs_status_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_encoder_debugfs_status_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    static sde_arp_sim_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_encoder_arp_sim_mode_read);
__init.write = Some(_sde_encoder_arp_sim_mode_write);
__init } };
    static debugfs_arp_freq_steps_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_encoder_arp_freq_steps_read);
__init.write = Some(_sde_encoder_arp_freq_steps_write);
__init } };
    static debugfs_misr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_encoder_misr_read);
__init.write = Some(_sde_encoder_misr_setup);
__init } };
    let mut name: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_init_debugfs\0".as_ptr()) as *const u8), (8118 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_encoder_init_debugfs\0".as_ptr()) as *const u8), (8125 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (name))) as *mut u8), (((12 as i32)) as u64), ((b"encoder%u\0".as_ptr()) as *const u8), ((*(drm_enc)).base).id);
    (*(sde_enc)).debugfs_root = debugfs_create_dir((((((&raw mut (name))) as *mut u8)) as *const u8), (*((*((*(drm_enc)).dev)).primary)).debugfs_root);
    if (!(!((*(sde_enc)).debugfs_root).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    debugfs_create_file_full(((b"status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_enc)).debugfs_root, ((sde_enc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_status_fops))) as *const file_operations));
    debugfs_create_file_full(((b"sim_arp_panel_mode\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, ((sde_enc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_arp_sim_mode_fops))) as *const file_operations));
    debugfs_create_u32(((b"arp_te_time_in_ms\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, (((&raw mut (((*(sde_enc)).vrr_info).sim_arp_panel_mode).arp_te_time_in_ms)) as *mut u32));
    debugfs_create_file_full(((b"arp_freq_steps\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, ((sde_enc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_arp_freq_steps_fops))) as *const file_operations));
    debugfs_create_file_full(((b"misr_data\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, ((sde_enc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_misr_fops))) as *const file_operations));
    debugfs_create_bool(((b"idle_power_collapse\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, (((&raw mut (*(sde_enc)).idle_pc_enabled)) as *mut bool));
    debugfs_create_u32(((b"frame_trigger_mode\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_enc)).debugfs_root, (((&raw mut (*(sde_enc)).frame_trigger_mode)) as *mut u32));
    debugfs_create_x32(((b"dynamic_irqs_config\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_enc)).debugfs_root, (((((&raw mut (*(sde_enc)).dynamic_irqs_config)) as *mut u64)) as *mut u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            if ((!((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize))).is_null()) && ((((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).ops).late_register).is_some())) {
                ((((*((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)))).ops).late_register).unwrap_unchecked())((*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize)), (*(sde_enc)).debugfs_root);
            }
        }
    }
    return (0 as i32);
}

// source line 8172
unsafe extern "C" fn _sde_encoder_destroy_debugfs(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    debugfs_remove((*(sde_enc)).debugfs_root);
}

// source line 8193
unsafe extern "C" fn sde_encoder_late_register(mut encoder: *mut drm_encoder) -> i32 {
    return _sde_encoder_init_debugfs(encoder);
}

// source line 8198
unsafe extern "C" fn sde_encoder_early_unregister(mut encoder: *mut drm_encoder) {
    _sde_encoder_destroy_debugfs(encoder);
}

// source line 8203
unsafe extern "C" fn sde_encoder_virt_add_phys_encs(mut disp_info: *mut msm_display_info, mut sde_enc: *mut sde_encoder_virt, mut params: *mut sde_enc_phys_init_params) -> i32 {
    let mut enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut display_caps: u32 = (*(disp_info)).capabilities;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (((((((*(sde_enc)).num_phys_encs).wrapping_add((((2 as i32)) as u32)))) as u64)) >= ((4 as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d too many physical encoders %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_encs\0".as_ptr()) as *const u8), (8220 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_enc)).num_phys_encs) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((display_caps) & ((((128 as i32)) as u32)))) != 0 {
        enc = sde_encoder_phys_vid_init(params, ((1 as i32)) != 0);
        if IS_ERR_OR_NULL(((enc) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to init lb enc %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_encs\0".as_ptr()) as *const u8), (8228 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err(((enc) as *const core::ffi::c_void))) };
            return (((if (!(!(enc).is_null())) { ((((22 as i32)).wrapping_neg()) as i64) } else { __kforge_ptr_err(((enc) as *const core::ffi::c_void)) })) as i32);
        }
        (*((((&raw mut (*(sde_enc)).phys_lb_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = enc;
    }
    if (((display_caps) & ((((1 as i32)) as u32)))) != 0 {
        enc = sde_encoder_phys_vid_init(params, ((0 as i32)) != 0);
        if IS_ERR_OR_NULL(((enc) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to init vid enc: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_encs\0".as_ptr()) as *const u8), (8240 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err(((enc) as *const core::ffi::c_void))) };
            return (((if (!(!(enc).is_null())) { ((((22 as i32)).wrapping_neg()) as i64) } else { __kforge_ptr_err(((enc) as *const core::ffi::c_void)) })) as i32);
        }
        (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = enc;
    }
    if (((display_caps) & ((((2 as i32)) as u32)))) != 0 {
        enc = sde_encoder_phys_cmd_init(params);
        if IS_ERR_OR_NULL(((enc) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to init cmd enc: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_encs\0".as_ptr()) as *const u8), (8252 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err(((enc) as *const core::ffi::c_void))) };
            return (((if (!(!(enc).is_null())) { ((((22 as i32)).wrapping_neg()) as i64) } else { __kforge_ptr_err(((enc) as *const core::ffi::c_void)) })) as i32);
        }
        (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = enc;
    }
    if (((*(disp_info)).curr_panel_mode) == ((((1 as i32)) as u32))) {
        (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize));
    } else {
        if (((*(disp_info)).curr_panel_mode) == ((((2 as i32)) as u32))) {
            (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize));
        } else {
            (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = (*((((&raw mut (*(sde_enc)).phys_lb_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize));
        }
    }
    { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 8278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_clones(mut drm_enc: *mut drm_encoder) -> u32 {
    let mut curr: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut r#type: i32 = (*(drm_enc)).encoder_type;
    let mut clone_mask: u32 = drm_encoder_mask(((drm_enc) as *const drm_encoder));
    {
        curr = { {
}
((((((((*((((&raw mut ((*((*(drm_enc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(curr)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; curr = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(drm_enc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((r#type) == ((5 as i32)))) && ((((*(curr)).encoder_type) != ((5 as i32)))))) || (((((r#type) != ((5 as i32)))) && ((((*(curr)).encoder_type) == ((5 as i32))))))) {
                { let __old = clone_mask; let __nv = (__old | (drm_encoder_mask(((curr) as *const drm_encoder)))); clone_mask = __nv; __nv };
            }
        }
    }
    return clone_mask;
}

// source line 8305
unsafe extern "C" fn sde_encoder_virt_add_phys_enc_wb(mut sde_enc: *mut sde_encoder_virt, mut params: *mut sde_enc_phys_init_params) -> i32 {
    let mut enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_enc_wb\0".as_ptr()) as *const u8), (8311 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    if (((((((*(sde_enc)).num_phys_encs).wrapping_add((((1 as i32)) as u32)))) as u64)) >= ((4 as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d too many physical encoders %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_enc_wb\0".as_ptr()) as *const u8), (8319 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_enc)).num_phys_encs) };
        return ((22 as i32)).wrapping_neg();
    }
    enc = sde_encoder_phys_wb_init(params);
    if IS_ERR_OR_NULL(((enc) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to init wb enc: %ld\n\0".as_ptr()) as *const u8), ((b"sde_encoder_virt_add_phys_enc_wb\0".as_ptr()) as *const u8), (8327 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), __kforge_ptr_err(((enc) as *const core::ffi::c_void))) };
        return (((if (!(!(enc).is_null())) { ((((22 as i32)).wrapping_neg()) as i64) } else { __kforge_ptr_err(((enc) as *const core::ffi::c_void)) })) as i32);
    }
    (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = enc;
    { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 8337
unsafe extern "C" fn sde_encoder_setup_display(mut sde_enc: *mut sde_encoder_virt, mut sde_kms: *mut sde_kms, mut disp_info: *mut msm_display_info, mut drm_enc_mode: *mut i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut intf_type: u32 = 0 as u32;
    let mut parent_ops: sde_encoder_virt_ops = { let mut __init: sde_encoder_virt_ops = core::mem::zeroed();
__init.handle_vblank_virt = Some(sde_encoder_vblank_callback);
__init.handle_empulse_virt = Some(sde_encoder_empulse_callback);
__init.handle_underrun_virt = Some(sde_encoder_underrun_callback);
__init.handle_frame_done = Some(sde_encoder_frame_done_callback);
__init.get_qsync_fps = Some(_sde_encoder_get_qsync_fps_callback);
__init };
    let mut phys_params: sde_enc_phys_init_params = core::mem::zeroed::<sde_enc_phys_init_params>();
    let mut is_lb_encoder: bool = ((0 as i32)) != 0;
    if (((!(!(sde_enc).is_null()))) || ((!(!(sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arg(s), enc %d kms %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8357 as i32), (((!(!(sde_enc).is_null()))) as i32), (((!(!(sde_kms).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    is_lb_encoder = ((((*(disp_info)).capabilities) & ((((128 as i32)) as u32)))) != 0;
    memset((((((&raw mut (phys_params))) as *mut sde_enc_phys_init_params)) as *mut core::ffi::c_void), (0 as i32), (88u64));
    (phys_params).sde_kms = sde_kms;
    (phys_params).parent = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
    if (!(is_lb_encoder)) {
        (phys_params).parent_ops = parent_ops;
    }
    (phys_params).enc_spinlock = (((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock);
    (phys_params).vblank_ctl_lock = (((&raw mut (*(sde_enc)).vblank_ctl_lock)) as *mut mutex);
    atomic_set((((&raw mut (*(sde_enc)).vsync_cnt)) as *mut atomic_t), (0 as i32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (((*(disp_info)).intf_type) == ((16 as i32))) {
        (*(drm_enc_mode)) = (6 as i32);
        intf_type = (((1 as i32)) as u32);
    } else {
        if (((*(disp_info)).intf_type) == ((14 as i32))) {
            (*(drm_enc_mode)) = (2 as i32);
            intf_type = (((10 as i32)) as u32);
        } else {
            if (((*(disp_info)).intf_type) == ((11 as i32))) {
                (*(drm_enc_mode)) = (2 as i32);
                intf_type = (((3 as i32)) as u32);
            } else {
                if (((*(disp_info)).intf_type) == ((10 as i32))) {
                    if ((((*(disp_info)).capabilities) & ((((32 as i32)) as u32)))) != 0 {
                        (*(drm_enc_mode)) = (7 as i32);
                    } else {
                        (*(drm_enc_mode)) = (2 as i32);
                    }
                    intf_type = (((10 as i32)) as u32);
                } else {
                    if (((*(disp_info)).intf_type) == ((15 as i32))) {
                        (*(drm_enc_mode)) = (5 as i32);
                        intf_type = (((if (((is_lb_encoder) as i32)) != 0 { (257 as i32) } else { (256 as i32) })) as u32);
                    } else {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d unsupported display interface type\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8394 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    { let mut __ret_warn_on: i32 = (((!((!((((*(disp_info)).num_of_h_tiles) < ((((1 as i32)) as u32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_encoder_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (*(sde_enc)).display_num_of_h_tiles = (*(disp_info)).num_of_h_tiles;
    (*(sde_enc)).te_source = (*(disp_info)).te_source;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dsi_info->num_of_h_tiles %d\n\0".as_ptr()) as *const u8), (*(disp_info)).num_of_h_tiles);
        } else {
            (0 as i32);
        }
    }
    if (!(is_lb_encoder)) {
        (*(sde_enc)).idle_pc_enabled = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(sde_enc)).dpu_ctl_op_sync = (*(disp_info)).ctl_op_sync;
        }
        (*(sde_enc)).input_event_enabled = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    }
    (*(sde_enc)).ctl_done_supported = ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((39 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((39 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0;
    mutex_lock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(disp_info)).num_of_h_tiles))) && ((!((ret) != 0))))) { break '__kf_loop_1; }
            let mut controller_id: u32 = (*((((&raw mut (*(disp_info)).h_tile_instance)) as *mut u32)).wrapping_offset((i) as isize));
            if (((*(disp_info)).num_of_h_tiles) > ((((1 as i32)) as u32))) {
                if ((((((i) == ((0 as i32)))) && (((((*(sde_enc)).dpu_ctl_op_sync) as i32)) != 0))) && ((!((*(disp_info)).is_master)))) {
                    (phys_params).split_role = (((2 as i32)) as u32);
                } else {
                    if ((i) == ((0 as i32))) {
                        (phys_params).split_role = (((1 as i32)) as u32);
                    } else {
                        (phys_params).split_role = (((3 as i32)) as u32);
                    }
                }
            } else {
                if (*(sde_enc)).dpu_ctl_op_sync {
                    (phys_params).split_role = (((if ((((*(disp_info)).is_master) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
                } else {
                    (phys_params).split_role = (0 as u32);
                }
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"h_tile_instance %d = %d, split_role %d\n\0".as_ptr()) as *const u8), i, controller_id, (phys_params).split_role);
                } else {
                    (0 as i32);
                }
            }
            if (((*(sde_enc)).ops).phys_init).is_some() {
                let mut enc: *mut sde_encoder_phys = ((((((*(sde_enc)).ops).phys_init).unwrap_unchecked())(intf_type, controller_id, (((((&raw mut (phys_params))) as *mut sde_enc_phys_init_params)) as *mut core::ffi::c_void))) as *mut sde_encoder_phys);
                if !(enc).is_null() {
                    (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((*(sde_enc)).num_phys_encs) as isize)) = enc;
                    { let __lp = ((&raw mut (*(sde_enc)).num_phys_encs)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                } else {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to add phys encs\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8454 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                }
                continue '__kf_loop_1;
            }
            if ((intf_type) == ((((257 as i32)) as u32))) {
                (phys_params).intf_idx = (((13 as i32)) as u32);
                (phys_params).wb_idx = (((5 as i32)) as u32);
            } else {
                if ((intf_type) == ((((256 as i32)) as u32))) {
                    (phys_params).intf_idx = (((13 as i32)) as u32);
                    (phys_params).wb_idx = sde_encoder_get_wb((*(sde_kms)).catalog, intf_type, controller_id);
                    if (((phys_params).wb_idx) == ((((5 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d could not get wb: type %d, id %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8470 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intf_type, controller_id) };
                        ret = ((22 as i32)).wrapping_neg();
                    }
                } else {
                    (phys_params).wb_idx = (((5 as i32)) as u32);
                    (phys_params).intf_idx = sde_encoder_get_intf((*(sde_kms)).catalog, intf_type, controller_id);
                    if (((phys_params).intf_idx) == ((((13 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d could not get wb: type %d, id %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8481 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), intf_type, controller_id) };
                        ret = ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if (!((ret) != 0)) {
                if ((intf_type) == ((((256 as i32)) as u32))) {
                    ret = sde_encoder_virt_add_phys_enc_wb(sde_enc, (((&raw mut (phys_params))) as *mut sde_enc_phys_init_params));
                } else {
                    ret = sde_encoder_virt_add_phys_encs(disp_info, sde_enc, (((&raw mut (phys_params))) as *mut sde_enc_phys_init_params));
                }
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to add phys encs\n\0".as_ptr()) as *const u8), ((b"sde_encoder_setup_display\0".as_ptr()) as *const u8), (8497 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
            let mut vid_phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            let mut cmd_phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if !(vid_phys).is_null() {
                atomic_set((((&raw mut (*(vid_phys)).vsync_cnt)) as *mut atomic_t), (0 as i32));
                atomic_set((((&raw mut (*(vid_phys)).underrun_cnt)) as *mut atomic_t), (0 as i32));
            }
            if !(cmd_phys).is_null() {
                atomic_set((((&raw mut (*(cmd_phys)).vsync_cnt)) as *mut atomic_t), (0 as i32));
                atomic_set((((&raw mut (*(cmd_phys)).underrun_cnt)) as *mut atomic_t), (0 as i32));
            }
        }
    }
    mutex_unlock((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex));
    return ret;
}

// source line 8521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_cancel_backlight_timer(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!(sde_enc).is_null()))) || ((!(!((*(sde_enc)).cur_master).is_null())))) {
        return;
    }
    phys_enc = (*(sde_enc)).cur_master;
    if ((ktime_compare(hrtimer_get_expires((((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer)) as *const hrtimer)), ktime_get())) > ((0 as i32))) {
        hrtimer_cancel((((&raw mut ((*(phys_enc)).sde_vrr_cfg).backlight_timer)) as *mut hrtimer));
    }
}

// source line 8536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_backlight_timer_cb(mut timer: *mut hrtimer) -> u32 {
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_vrr_cfg);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut event_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    vrr_cfg = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((312 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_vrr_cfg) };
    phys_enc = { {
}
(((((((vrr_cfg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2360 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys) };
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).dev).is_null()))))) || ((!(!((*((*((*(phys_enc)).parent)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_backlight_timer_cb\0".as_ptr()) as *const u8), (8548 as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_backlight_timer_cb\0".as_ptr()) as *const u8), (8549 as i32), (2 as i32), (13107 as i32), (3235823343 as u32));
        return (0 as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_backlight_timer_cb\0".as_ptr()) as *const u8), (8553 as i32), (2 as i32), (if !((*(phys_enc)).parent).is_null() { ((*((*(phys_enc)).parent)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    r#priv = (((*((*((*(phys_enc)).parent)).dev)).dev_private) as *mut msm_drm_private);
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid cached CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_backlight_timer_cb\0".as_ptr()) as *const u8), (8560 as i32), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) })) };
        return (0 as u32);
    }
    event_thread = (((((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    kthread_queue_work((((&raw mut (*(event_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).backlight_cmd_work)) as *mut kthread_work));
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    if ((!((*(sde_enc)).crtc).is_null()) && ((((sde_crtc_no_frame_in_progress((*(sde_enc)).crtc)) as i32)) != 0)) {
        kthread_mod_delayed_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
    }
    return (0 as u32);
}

// source line 8578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_phys_phys_self_refresh_helper(mut timer: *mut hrtimer) -> u32 {
    let mut vrr_cfg: *mut sde_encoder_vrr_cfg = { {
}
(((((((timer) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_vrr_cfg) };
    let mut phys_enc: *mut sde_encoder_phys = { {
}
(((((((vrr_cfg) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2360 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_phys) };
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_phys_self_refresh_helper\0".as_ptr()) as *const u8), (8588 as i32), (2 as i32), (4369 as i32), (3235823343 as u32));
    if (((((((!(!(phys_enc).is_null()))) || ((!(!((*(phys_enc)).parent).is_null()))))) || ((!(!((*((*(phys_enc)).parent)).dev).is_null()))))) || ((!(!((*((*((*(phys_enc)).parent)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_phys_phys_self_refresh_helper\0".as_ptr()) as *const u8), (8592 as i32)) };
        return (0 as u32);
    }
    r#priv = (((*((*((*(phys_enc)).parent)).dev)).dev_private) as *mut msm_drm_private);
    sde_enc = { {
}
((((((((*(phys_enc)).parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid cached CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_phys_phys_self_refresh_helper\0".as_ptr()) as *const u8), (8603 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
        return (0 as u32);
    }
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    kthread_queue_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).self_refresh_work)) as *mut kthread_work));
    return (0 as u32);
}

// source line 8628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_init(mut dev: *mut drm_device, mut disp_info: *mut msm_display_info, mut cesta_client: *mut sde_cesta_client) -> *mut drm_encoder {
    return sde_encoder_init_with_ops(dev, disp_info, (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_encoder_ops), cesta_client);
}

// source line 8634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_init_with_ops(mut dev: *mut drm_device, mut disp_info: *mut msm_display_info, mut ops: *const sde_encoder_ops, mut cesta_client: *mut sde_cesta_client) -> *mut drm_encoder {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut drm_enc_mode: i32 = 0 as i32;
    let mut name: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut intf_index: i32 = 0 as i32;
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut client_type: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail: {
        r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
        sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
        drm_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        sde_enc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
        drm_enc_mode = (0 as i32);
        ret = (0 as i32);
        intf_index = (13 as i32);
        phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
        sde_enc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4616u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4616u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_encoder_virt);
        if (!(!(sde_enc).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        if !(ops).is_null() {
            (*(sde_enc)).ops = (*(ops));
        }
        {
            __mutex_init((((&raw mut (*(sde_enc)).enc_lock)) as *mut mutex), ((b"&sde_enc->enc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        ret = sde_encoder_setup_display(sde_enc, sde_kms, disp_info, (((&raw mut (drm_enc_mode))) as *mut i32));
        if (ret) != 0 {
            break '__lbl_fail;
        }
        (*(sde_enc)).cur_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
        {
            spinlock_check((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock));
            (*((((&raw mut (*(sde_enc)).enc_spinlock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            __mutex_init((((&raw mut (*(sde_enc)).vblank_ctl_lock)) as *mut mutex), ((b"&sde_enc->vblank_ctl_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                atomic_set((((((((&raw mut (*(sde_enc)).frame_done_cnt)) as *mut atomic_t)).wrapping_offset((i) as isize))) as *mut atomic_t), (0 as i32));
            }
        }
        drm_enc = (((&raw mut (*(sde_enc)).base)) as *mut drm_encoder);
        drm_encoder_init(dev, drm_enc, (((&raw const (sde_encoder_funcs))) as *const drm_encoder_funcs), drm_enc_mode, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
        drm_encoder_helper_add(drm_enc, (((&raw const (sde_encoder_helper_funcs))) as *const drm_encoder_helper_funcs));
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
                phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if (!(!(phys).is_null())) {
                    continue '__kf_loop_2;
                }
                if (((((*(phys)).ops).is_master).is_some()) && ((((((((*(phys)).ops).is_master).unwrap_unchecked())(phys)) as i32)) != 0)) {
                    intf_index = (((((*(phys)).intf_idx).wrapping_sub((((1 as i32)) as u32)))) as i32);
                }
            }
        }
        if (((!((((*(sde_enc)).ops).phys_init).is_some()))) && ((!(((((*(disp_info)).capabilities) & ((((128 as i32)) as u32)))) != 0)))) {
            client_type = (((if (((*(disp_info)).display_type) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
            snprintf((((&raw mut (name))) as *mut u8), (((12 as i32)) as u64), ((b"rsc_enc%u\0".as_ptr()) as *const u8), ((*(drm_enc)).base).id);
            (*(sde_enc)).rsc_client = sde_rsc_client_create((((*((*(dev)).primary)).index) as u32), (((&raw mut (name))) as *mut u8), client_type, ((((intf_index).wrapping_add((1 as i32)))) as u32));
            if IS_ERR_OR_NULL((((*(sde_enc)).rsc_client) as *const core::ffi::c_void)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"sde rsc client create failed :%ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(sde_enc)).rsc_client) as *const core::ffi::c_void)));
                    } else {
                        (0 as i32);
                    }
                }
                (*(sde_enc)).rsc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_client);
            }
        }
        if ((((((((*(disp_info)).capabilities) & ((((2 as i32)) as u32)))) != 0) || ((((((*(disp_info)).vrr_caps).video_psr_support) as i32)) != 0))) && (((((*(sde_enc)).input_event_enabled) as i32)) != 0)) {
            ret = _sde_encoder_input_handler(sde_enc);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]input handler registration failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_init_with_ops\0".as_ptr()) as *const u8), (8699 as i32), ret) };
            }
        }
        if ((*((((&raw mut ((*((*(sde_kms)).catalog)).dma_cfg).reg_dma_blks)) as *mut sde_reg_dma_blk_info)).wrapping_offset(((1 as i32)) as isize))).valid {
            (*(sde_enc)).frame_trigger_mode = (((2 as i32)) as u32);
        }
        {
            __mutex_init((((&raw mut (*(sde_enc)).rc_lock)) as *mut mutex), ((b"&sde_enc->rc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        (*(sde_enc)).vblank_enabled = ((0 as i32)) != 0;
        (*(sde_enc)).qdss_status = ((0 as i32)) != 0;
        if (!(((((*(disp_info)).capabilities) & ((((128 as i32)) as u32)))) != 0)) {
            {
                {
                    memset((((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
                    (*((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(sde_encoder_off_work);
                }
                timer_init_key((((&raw mut (*((((&raw mut (*(sde_enc)).delayed_off_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            }
            {
                memset((((((&raw mut (*(sde_enc)).input_event_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sde_enc)).input_event_work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*(sde_enc)).input_event_work)) as *mut kthread_work))).func = Some(sde_encoder_input_event_work_handler);
            }
            {
                memset((((((&raw mut (*(sde_enc)).early_wakeup_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sde_enc)).early_wakeup_work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*(sde_enc)).early_wakeup_work)) as *mut kthread_work))).func = Some(sde_encoder_early_wakeup_work_handler);
            }
            {
                memset((((((&raw mut (*(sde_enc)).esd_trigger_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sde_enc)).esd_trigger_work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*(sde_enc)).esd_trigger_work)) as *mut kthread_work))).func = Some(sde_encoder_esd_trigger_work_handler);
            }
        }
        {
            memset((((((&raw mut (*(sde_enc)).self_refresh_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sde_enc)).self_refresh_work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*(sde_enc)).self_refresh_work)) as *mut kthread_work))).func = Some(sde_encoder_handle_self_refresh);
        }
        {
            memset((((((&raw mut (*(sde_enc)).backlight_cmd_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sde_enc)).backlight_cmd_work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*(sde_enc)).backlight_cmd_work)) as *mut kthread_work))).func = Some(sde_encoder_cmd_backlight_update);
        }
        {
            {
                memset((((((&raw mut (*((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut (*((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(sde_encoder_cmd_backlight_sr_work_handler);
            }
            timer_init_key((((&raw mut (*((((&raw mut (*(sde_enc)).backlight_sr_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
        }
        memcpy((((((&raw mut (*(sde_enc)).disp_info)) as *mut msm_display_info)) as *mut core::ffi::c_void), ((disp_info) as *const core::ffi::c_void), (152u64));
        (*(sde_enc)).cesta_client = cesta_client;
        (*(sde_enc)).cesta_enable_frame = ((1 as i32)) != 0;
        (*(sde_enc)).mode_switch = (0 as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d created\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return drm_enc;
    } // label: fail
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_init_with_ops\0".as_ptr()) as *const u8), (8746 as i32)) };
    if !(drm_enc).is_null() {
        sde_encoder_destroy(drm_enc);
    }
    return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut drm_encoder);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder)
}

// source line 8753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_wait_for_event(mut drm_enc: *mut drm_encoder, mut event: u32) -> i32 {
    let mut fn_wait: Option<unsafe extern "C" fn(*mut sde_encoder_phys) -> i32> = (Option::<unsafe extern "C" fn(*mut sde_encoder_phys) -> i32>::None);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut atrace_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_wait_for_event\0".as_ptr()) as *const u8), (8762 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d \n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            match ((event) as i128) {
                0 => '__kf_sw_2: {
                    fn_wait = ((*(phys)).ops).wait_for_commit_done;
                    break '__kf_sw_2;
                },
                1 => '__kf_sw_2: {
                    fn_wait = ((*(phys)).ops).wait_for_tx_complete;
                    break '__kf_sw_2;
                },
                2 => '__kf_sw_2: {
                    fn_wait = ((*(phys)).ops).wait_for_vblank;
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    fn_wait = ((*(phys)).ops).wait_for_active;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d unknown wait event %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_wait_for_event\0".as_ptr()) as *const u8), (8786 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event) };
                    return ((22 as i32)).wrapping_neg();
                },
            }
            if ((!(phys).is_null()) && ((fn_wait).is_some())) {
                snprintf((((&raw mut (atrace_buf))) as *mut u8), (32u64), ((b"wait_completion_event_%d\0".as_ptr()) as *const u8), event);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
                ret = ((fn_wait).unwrap_unchecked())(phys);
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (atrace_buf))) as *mut u8)) as *const u8), (0 as i32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d intf_type:%d, event:%d i:%d, failed:%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_wait_for_event\0".as_ptr()) as *const u8), (8798 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(sde_enc)).disp_info).intf_type, event, i, ret) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_wait_for_event\0".as_ptr()) as *const u8), (8800 as i32), ((-1i128) as i32), (if !(drm_enc).is_null() { ((*(drm_enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(sde_enc)).disp_info).intf_type, event, i, ret, (60333 as i32), (3235823343 as u32));
                    return ret;
                }
            }
        }
    }
    return ret;
}

// source line 8809
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_helper_get_jitter_bounds_ns(mut frame_rate: u32, mut jitter_num: u32, mut jitter_denom: u32, mut l_bound: *mut i64, mut u_bound: *mut i64) {
    let mut jitter_ns: i64 = 0 as i64;
    let mut frametime_ns: i64 = 0 as i64;
    frametime_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
    jitter_ns = ((((jitter_num) as i64)).wrapping_mul(frametime_ns));
    { let mut __base: u32 = ((jitter_denom).wrapping_mul((((100 as i32)) as u32)));
let mut __rem: u32 = (({ let __a: u64 = ((jitter_ns) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
jitter_ns = (({ let __a: u64 = ((jitter_ns) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i64);
__rem };
    (*(l_bound)) = ((frametime_ns).wrapping_sub(jitter_ns));
    (*(u_bound)) = ((frametime_ns).wrapping_add(jitter_ns));
}

// source line 8823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_fps(mut drm_enc: *mut drm_encoder) -> u32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(drm_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_fps\0".as_ptr()) as *const u8), (8828 as i32)) };
        return (0 as u32);
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return ((*(sde_enc)).mode_info).frame_rate;
}

// source line 8837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_intf_mode(mut encoder: *mut drm_encoder) -> u32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut i: i32 = 0 as i32;
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_intf_mode\0".as_ptr()) as *const u8), (8843 as i32)) };
        return (0 as u32);
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if !((*(sde_enc)).cur_master).is_null() {
        return (*((*(sde_enc)).cur_master)).intf_mode;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if !(phys).is_null() {
                return (*(phys)).intf_mode;
            }
        }
    }
    return (0 as u32);
}

// source line 8861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_frame_count(mut encoder: *mut drm_encoder) -> u32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_frame_count\0".as_ptr()) as *const u8), (8867 as i32)) };
        return (0 as u32);
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    phys = (*(sde_enc)).cur_master;
    if (((*(sde_enc)).disp_info).vrr_caps).vrr_support {
        return (((if !(phys).is_null() { atomic_read((((((&raw mut (*(phys)).empulse_count)) as *mut atomic_t)) as *const atomic_t)) } else { (0 as i32) })) as u32);
    }
    return ((atomic_read((((((&raw mut (*(sde_enc)).vsync_cnt)) as *mut atomic_t)) as *const atomic_t))) as u32);
}

// source line 8879
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_vblank_timestamp(mut encoder: *mut drm_encoder, mut tvblank: *mut i64) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_get_vblank_timestamp\0".as_ptr()) as *const u8), (8886 as i32)) };
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    phys = (*(sde_enc)).cur_master;
    if (!(!(phys).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(tvblank)) = (*(phys)).last_vsync_timestamp;
    return ((if ((*(tvblank))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 8900
unsafe extern "C" fn _sde_encoder_cache_hw_res_cont_splash(mut encoder: *mut drm_encoder, mut sde_kms: *mut sde_kms) {
    let mut i: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut dsc_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut pp_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut ctl_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut intf_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_rm_init_hw_iter((((&raw mut (pp_iter))) as *mut sde_rm_hw_iter), ((*(encoder)).base).id, (((7 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_pingpong);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (pp_iter))) as *mut sde_rm_hw_iter)))) {
                break '__kf_loop_1;
            }
            (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize)) = to_sde_hw_pingpong((pp_iter).hw);
        }
    }
    sde_rm_init_hw_iter((((&raw mut (dsc_iter))) as *mut sde_rm_hw_iter), ((*(encoder)).base).id, (((10 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dsc);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (dsc_iter))) as *mut sde_rm_hw_iter)))) {
                break '__kf_loop_2;
            }
            (*((((&raw mut (*(sde_enc)).hw_dsc)) as *mut *mut sde_hw_dsc)).wrapping_offset((i) as isize)) = to_sde_hw_dsc((dsc_iter).hw);
        }
    }
    {
        idx = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_3; }
            phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((idx) as isize));
            (*(phys_enc)).hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
            sde_rm_init_hw_iter((((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter), ((*(encoder)).base).id, (((5 as i32)) as u32));
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_4; }
                    if sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter)) {
                        (*(phys_enc)).hw_ctl = to_sde_hw_ctl((ctl_iter).hw);
                        (0 as i32);
                    }
                }
            }
        }
    }
    sde_rm_init_hw_iter((((&raw mut (intf_iter))) as *mut sde_rm_hw_iter), ((*(encoder)).base).id, (((8 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_5; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            (*(phys)).hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_intf);
            if (!(sde_rm_get_hw((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), (((&raw mut (intf_iter))) as *mut sde_rm_hw_iter)))) {
                break '__kf_loop_5;
            }
            (*(phys)).hw_intf = to_sde_hw_intf((intf_iter).hw);
        }
    }
}

// source line 8965
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_update_caps_for_cont_splash(mut encoder: *mut drm_encoder, mut splash_display: *mut sde_splash_display, mut enable: bool) -> i32 {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut drm_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut sub_mode: msm_sub_mode = core::mem::zeroed::<msm_sub_mode>();
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm enc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (8981 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    sde_kms = sde_encoder_get_kms((((&raw mut (*(sde_enc)).base)) as *mut drm_encoder));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (8988 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(encoder)).dev)).dev_private) as *mut msm_drm_private);
    if (!(((*(r#priv)).num_connectors) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d No connectors registered\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (8995 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d num of connectors: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(r#priv)).num_connectors);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d enable: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32));
        } else {
            (0 as i32);
        }
    }
    if (!(enable)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
                phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
                if !(phys_enc).is_null() {
                    (*(phys_enc)).cont_splash_enabled = ((0 as i32)) != 0;
                }
            }
        }
        return ret;
    }
    if (!(!(splash_display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d invalid splash data\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9012 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(r#priv)).num_connectors))) { break '__kf_loop_2; }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d connector id: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)))).base).id);
                } else {
                    (0 as i32);
                }
            }
            sde_conn = { {
}
((((((((*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if (!(!((*(sde_conn)).encoder).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d encoder not attached to connector\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_2;
            }
            if ((((*((*(sde_conn)).encoder)).base).id) == (((*(encoder)).base).id)) {
                conn = (*((((&raw mut (*(r#priv)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
                break '__kf_loop_2;
            }
        }
    }
    if (((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d connector not found\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9033 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!((((*(sde_conn)).ops).get_mode_info).is_some())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d conn: get_mode_info ops not found\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9040 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    (sub_mode).dsc_mode = (((if ((((*(splash_display)).dsc_cnt) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
    drm_mode = (((&raw mut (*((*((*(encoder)).crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
    ret = sde_connector_get_mode_info((((&raw mut (*(sde_conn)).base)) as *mut drm_connector), ((drm_mode) as *const drm_display_mode), (((&raw mut (sub_mode))) as *mut msm_sub_mode), (((&raw mut (*(sde_conn_state)).mode_info)) as *mut msm_mode_info));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d conn: ->get_mode_info failed. ret=%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9051 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    if !((*(sde_conn)).encoder).is_null() {
        (*((*(conn)).state)).best_encoder = (*(sde_conn)).encoder;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d configured cstate->best_encoder to ID = %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*((*((*(conn)).state)).best_encoder)).base).id);
            } else {
                (0 as i32);
            }
        }
    } else {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d No encoder mapped to connector=%d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9062 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(conn)).base).id) };
    }
    (*(sde_enc)).crtc = (*(encoder)).crtc;
    ret = sde_rm_reserve((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), encoder, (*((*(encoder)).crtc)).state, (*(conn)).state, ((0 as i32)) != 0);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d failed to reserve hw resources, %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9071 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret) };
        return ret;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d connector topology = %llu\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sde_connector_get_topology_name(conn));
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d hdisplay = %d, vdisplay = %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(drm_mode)).hdisplay) as i32), (((*(drm_mode)).vdisplay) as i32));
        } else {
            (0 as i32);
        }
    }
    drm_set_preferred_mode(conn, (((*(drm_mode)).hdisplay) as i32), (((*(drm_mode)).vdisplay) as i32));
    bridge = drm_bridge_chain_get_first_bridge(encoder);
    if !(bridge).is_null() {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d Bridge mapped to encoder\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        drm_bridge_chain_mode_set(bridge, ((drm_mode) as *const drm_display_mode), ((drm_mode) as *const drm_display_mode));
    } else {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d No bridge attached to encoder\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9094 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
    }
    _sde_encoder_cache_hw_res_cont_splash(encoder, sde_kms);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_3; }
            let mut phys: *mut sde_encoder_phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (!(!(phys).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]enc%d phys encoders not initialized\n\0".as_ptr()) as *const u8), ((b"sde_encoder_update_caps_for_cont_splash\0".as_ptr()) as *const u8), (9104 as i32), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                return ((22 as i32)).wrapping_neg();
            }
            (*(phys)).connector = conn;
            (*(phys)).cont_splash_enabled = ((1 as i32)) != 0;
            (*(phys)).hw_pp = (*((((&raw mut (*(sde_enc)).hw_pp)) as *mut *mut sde_hw_pingpong)).wrapping_offset((i) as isize));
            if (((*(phys)).ops).cont_splash_mode_set).is_some() {
                ((((*(phys)).ops).cont_splash_mode_set).unwrap_unchecked())(phys, drm_mode);
            }
            if (((((*(phys)).ops).is_master).is_some()) && ((((((((*(phys)).ops).is_master).unwrap_unchecked())(phys)) as i32)) != 0)) {
                (*(sde_enc)).cur_master = phys;
            }
        }
    }
    return ret;
}

// source line 9123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_display_failure_notification(mut enc: *mut drm_encoder, mut skip_pre_kickoff: bool) -> i32 {
    let mut event_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (((((!(!(enc).is_null()))) || ((!(!((*(enc)).dev).is_null()))))) || ((!(!((*((*(enc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_encoder_display_failure_notification\0".as_ptr()) as *const u8), (9131 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(enc)).dev)).dev_private) as *mut msm_drm_private);
    sde_enc = { {
}
(((((((enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (((!(!((*(sde_enc)).crtc).is_null()))) || ((((((*((*(sde_enc)).crtc)).index) as u64)) >= ((16 as u64))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"enc%d invalid cached CRTC: %d or crtc index: %d\n\0".as_ptr()) as *const u8), (if !(sde_enc).is_null() { (((*(sde_enc)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((((*(sde_enc)).crtc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc)))) as i32), (if !((*(sde_enc)).crtc).is_null() { (*((*(sde_enc)).crtc)).index } else { ((((22 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_encoder_display_failure_notification\0".as_ptr()) as *const u8), (9146 as i32), (4 as i32), (if !(enc).is_null() { ((*(enc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    event_thread = (((((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((*((*(sde_enc)).crtc)).index) as isize))) as *mut msm_drm_thread);
    if (!(skip_pre_kickoff)) {
        (*(sde_enc)).delay_kickoff = ((1 as i32)) != 0;
        kthread_queue_work((((&raw mut (*(event_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_enc)).esd_trigger_work)) as *mut kthread_work));
        kthread_flush_work((((&raw mut (*(sde_enc)).esd_trigger_work)) as *mut kthread_work));
    }
    sde_encoder_helper_switch_vsync(enc, ((1 as i32)) != 0);
    if (!(skip_pre_kickoff)) {
        sde_encoder_wait_for_event(enc, (((1 as i32)) as u32));
        (*(sde_enc)).delay_kickoff = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 9172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_recovery_events_enabled(mut encoder: *mut drm_encoder) -> bool {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm enc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_recovery_events_enabled\0".as_ptr()) as *const u8), (9177 as i32)) };
        return ((0 as i32)) != 0;
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    return (*(sde_enc)).recovery_events_enabled;
}

// source line 9186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_enable_recovery_event(mut encoder: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(encoder).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid drm enc\n\0".as_ptr()) as *const u8), ((b"sde_encoder_enable_recovery_event\0".as_ptr()) as *const u8), (9191 as i32)) };
        return;
    }
    sde_enc = { {
}
(((((((encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    (*(sde_enc)).recovery_events_enabled = ((1 as i32)) != 0;
}

// source line 9199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_needs_dsc_disable(mut drm_enc: *mut drm_encoder) -> bool {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(drm_enc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sde_kms = sde_encoder_get_kms(drm_enc);
    if (!(!(sde_kms).is_null())) {
        return ((0 as i32)) != 0;
    }
    conn = sde_encoder_get_connector((*(sde_kms)).dev, drm_enc);
    if (((!(!(conn).is_null()))) || ((!(!((*(conn)).state).is_null())))) {
        return ((0 as i32)) != 0;
    }
    conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    return (((((((((((((((*(conn_state)).old_topology_name) == ((((2 as i32)) as u32)))) || ((((*(conn_state)).old_topology_name) == ((((5 as i32)) as u32)))))) || ((((*(conn_state)).old_topology_name) == ((((7 as i32)) as u32)))))) || ((((*(conn_state)).old_topology_name) == ((((9 as i32)) as u32)))))) || ((((*(conn_state)).old_topology_name) == ((((12 as i32)) as u32)))))) || ((((*(conn_state)).old_topology_name) == ((((13 as i32)) as u32)))))) || ((((*(conn_state)).old_topology_name) == ((((14 as i32)) as u32)))));
}

// source line 9220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_get_hw_ctl(mut c_conn: *mut sde_connector) -> *mut sde_hw_ctl {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut cur_master: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    '__lbl_exit: {
        hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        if (((!(!(c_conn).is_null()))) || ((!((*(c_conn)).hwfence_wb_retire_fences_enable)))) {
            break '__lbl_exit;
        }
        drm_enc = (*(c_conn)).encoder;
        if (!(!(drm_enc).is_null())) {
            break '__lbl_exit;
        }
        sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
        cur_master = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset(((0 as i32)) as isize));
        if (((!(!(cur_master).is_null()))) || ((!(!((*(cur_master)).hw_ctl).is_null())))) {
            break '__lbl_exit;
        }
        hw_ctl = (*(cur_master)).hw_ctl;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn hw_ctl idx:%d intf_mode:%d\n\0".as_ptr()) as *const u8), (*(hw_ctl)).idx, (*(cur_master)).intf_mode);
            } else {
                (0 as i32);
            }
        }
    } // label: exit
    return hw_ctl;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl)
}

// source line 9247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_add_data_to_minidump_va(mut drm_enc: *mut drm_encoder) {
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys_enc: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut i: u32 = 0 as u32;
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            phys_enc = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys_enc).is_null()) && ((((*(phys_enc)).ops).add_to_minidump).is_some())) {
                ((((*(phys_enc)).ops).add_to_minidump).unwrap_unchecked())(phys_enc);
            }
            phys_enc = (*((((&raw mut (*(sde_enc)).phys_cmd_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys_enc).is_null()) && ((((*(phys_enc)).ops).add_to_minidump).is_some())) {
                ((((*(phys_enc)).ops).add_to_minidump).unwrap_unchecked())(phys_enc);
            }
            phys_enc = (*((((&raw mut (*(sde_enc)).phys_vid_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if ((!(phys_enc).is_null()) && ((((*(phys_enc)).ops).add_to_minidump).is_some())) {
                ((((*(phys_enc)).ops).add_to_minidump).unwrap_unchecked())(phys_enc);
            }
        }
    }
}

// source line 9270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_encoder_misr_sign_event_notify(mut drm_enc: *mut drm_encoder) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut phys: *mut sde_encoder_phys = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_phys);
    let mut current_misr_value: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut misr_updated: bool = ((0 as i32)) != 0;
    let mut roi_updated: bool = ((0 as i32)) != 0;
    let mut prev_roi: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    let mut c_state_roi: *mut msm_roi_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_list);
    if (!(!(drm_enc).is_null())) {
        return;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!((atomic_read((((((&raw mut (*(sde_enc)).misr_enable)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"MISR is disabled\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!(!((*(sde_enc)).cur_master).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cur_master parameter\n\0".as_ptr()) as *const u8), ((b"sde_encoder_misr_sign_event_notify\0".as_ptr()) as *const u8), (9294 as i32)) };
        return;
    }
    connector = (*((*(sde_enc)).cur_master)).connector;
    if (!(!(connector).is_null())) {
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    atomic64_set((((&raw mut ((*(c_conn)).previous_misr_sign).num_valid_misr)) as *mut atomic64_t), (0 as i64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_1; }
            phys = (*((((&raw mut (*(sde_enc)).phys_encs)) as *mut *mut sde_encoder_phys)).wrapping_offset((i) as isize));
            if (((!(!(phys).is_null()))) || ((!((((*(phys)).ops).collect_misr).is_some())))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid misr ops idx:%d\n\0".as_ptr()) as *const u8), i);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            rc = ((((*(phys)).ops).collect_misr).unwrap_unchecked())(phys, ((1 as i32)) != 0, (((((((&raw mut (current_misr_value))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to collect misr %d\n\0".as_ptr()) as *const u8), ((b"sde_encoder_misr_sign_event_notify\0".as_ptr()) as *const u8), (9316 as i32), rc) };
                return;
            }
            atomic64_inc((((&raw mut ((*(c_conn)).previous_misr_sign).num_valid_misr)) as *mut atomic64_t));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_enc)).num_phys_encs))) { break '__kf_loop_2; }
            if (((((*((((&raw mut (current_misr_value))) as *mut u32)).wrapping_offset((i) as isize))) as u64)) != ((*((((&raw mut ((*(c_conn)).previous_misr_sign).misr_sign_value)) as *mut u64)).wrapping_offset((i) as isize)))) {
                (*((((&raw mut ((*(c_conn)).previous_misr_sign).misr_sign_value)) as *mut u64)).wrapping_offset((i) as isize)) = (((*((((&raw mut (current_misr_value))) as *mut u32)).wrapping_offset((i) as isize))) as u64);
                misr_updated = ((1 as i32)) != 0;
            }
        }
    }
    prev_roi = (((&raw mut ((*(c_conn)).previous_misr_sign).roi_list)) as *mut msm_roi_list);
    c_state_roi = (((&raw mut (*(c_state)).rois)) as *mut msm_roi_list);
    if (((*(prev_roi)).num_rects) != ((*(c_state_roi)).num_rects)) {
        roi_updated = ((1 as i32)) != 0;
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(prev_roi)).num_rects))) { break '__kf_loop_3; }
                if ((((((((((((*((((&raw mut (*(prev_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32)) != (((((*((((&raw mut (*(c_state_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32)))) || (((((((*((((&raw mut (*(prev_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32)) != (((((*((((&raw mut (*(c_state_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32)))))) || (((((((*((((&raw mut (*(prev_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32)) != (((((*((((&raw mut (*(c_state_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32)))))) || (((((((*((((&raw mut (*(prev_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32)) != (((((*((((&raw mut (*(c_state_roi)).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32))))) {
                    roi_updated = ((1 as i32)) != 0;
                }
            }
        }
    }
    if roi_updated {
        memcpy((((((&raw mut ((*(c_conn)).previous_misr_sign).roi_list)) as *mut msm_roi_list)) as *mut core::ffi::c_void), (((((&raw mut (*(c_state)).rois)) as *mut msm_roi_list)) as *const core::ffi::c_void), (72u64));
    }
    if (((((misr_updated) as i32)) != 0) || ((((roi_updated) as i32)) != 0)) {
        (event).r#type = (2147483664 as u32);
        (event).length = (((96u64)) as u32);
        msm_mode_object_event_notify((((&raw mut (*(connector)).base)) as *mut drm_mode_object), (*(connector)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (*(c_conn)).previous_misr_sign)) as *mut sde_misr_sign)) as *mut u8));
    }
}

