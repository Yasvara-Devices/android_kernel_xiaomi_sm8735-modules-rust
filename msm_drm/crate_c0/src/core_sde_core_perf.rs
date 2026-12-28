// ===========================================================================
// LAYER 1: Module Core Logic — sde_core_perf
// Source: qcom/opensource/display-drivers/msm/sde/sde_core_perf.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t43_trace_sde_cmd_release_bw"]
    fn trace_sde_cmd_release_bw(crtc_id: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t43_trace_sde_perf_calc_crtc"]
    fn trace_sde_perf_calc_crtc(crtc: u32, bw_ctl_mnoc: u64, bw_ctl_llcc: u64, bw_ctl_ebi: u64, ib_mnoc: u64, ib_llcc: u64, ib_ebi: u64, core_clk_rate: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t43_trace_sde_perf_crtc_update"]
    fn trace_sde_perf_crtc_update(crtc: u32, bw_ctl_mnoc: u64, per_pipe_ib_mnoc: u64, bw_ctl_llcc: u64, per_pipe_ib_llcc: u64, bw_ctl_ebi: u64, per_pipe_ib_ebi: u64, core_clk_rate: u32, stop_req: bool, update_bus: u32, update_clk: u32, params: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut sde_core_perf_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static sde_core_perf_threshold_high_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_core_perf_threshold_high_read);
__init.write = Some(_sde_core_perf_threshold_high_write);
__init } };
    pub static sde_core_perf_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_core_perf_mode_read);
__init.write = Some(_sde_core_perf_mode_write);
__init } };
    pub static sde_core_perf_mmrm_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_core_perf_mmrm_read);
__init.write = Some(_sde_core_perf_mmrm_write);
__init } };
}
use __globals::sde_core_perf_lock;
use __globals::sde_core_perf_threshold_high_fops;
use __globals::sde_core_perf_mode_fops;
use __globals::sde_core_perf_mmrm_fops;

// source line 65
unsafe extern "C" fn _sde_crtc_get_kms(mut crtc: *mut drm_crtc) -> *mut sde_kms {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((!(!((*(crtc)).dev).is_null()))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid device\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_kms\0".as_ptr()) as *const u8), (70 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_kms\0".as_ptr()) as *const u8), (76 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    return { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
}

// source line 83
unsafe extern "C" fn _sde_core_perf_crtc_is_power_on(mut crtc: *mut drm_crtc) -> bool {
    return sde_crtc_is_enabled(crtc);
}

// source line 88
unsafe extern "C" fn _sde_core_perf_crtc_cesta_update(mut sde_kms: *mut sde_kms, mut sde_crtc: *mut sde_crtc, mut sde_cstate: *mut sde_crtc_state, mut perf: *mut sde_core_perf_params, mut commit_state: u32, mut check: bool) -> i32 {
    let mut params: sde_cesta_params = { let mut __init: sde_cesta_params = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
    if (((!(!(sde_crtc).is_null()))) || ((!(!((*(sde_crtc)).cesta_client).is_null())))) {
        return (0 as i32);
    }
    if (((!((*(sde_cstate)).bw_control))) || ((((((*(sde_kms)).perf).perf_tune).mode) != ((0 as u32))))) {
        (params).max_vote = ((1 as i32)) != 0;
    }
    (*(perf)).ubwc_clk_rate = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((28 as i32)) as isize))).value } else { (0 as u64) });
    if ((commit_state) != ((((4 as i32)) as u32))) {
        if (params).max_vote {
            ((params).data).core_clk_rate_ab = (0 as u64);
            ((params).data).core_clk_rate_ib = ((*(sde_kms)).perf).max_core_clk_rate;
            ((params).data).bw_ab = (0 as u64);
            ((params).data).bw_ib = ((((((*((*(sde_kms)).catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64)));
        } else {
            ((params).data).core_clk_rate_ab = (*(perf)).ubwc_clk_rate;
            ((params).data).core_clk_rate_ib = (*(perf)).core_clk_rate;
            ((params).data).bw_ab = (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
            ((params).data).bw_ib = (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
        }
    }
    (params).enable = ((if ((commit_state) == ((((4 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) != 0;
    (params).post_commit = ((if ((commit_state) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    (params).pwr_st_override = ((if ((((((commit_state) == ((((3 as i32)) as u32)))) || (((commit_state) == ((((4 as i32)) as u32)))))) || ((((((*((*(sde_crtc)).cesta_client)).enabled) as i32)) != ((((params).enable) as i32))))) { (1 as i32) } else { (0 as i32) })) != 0;
    if check {
        return sde_cesta_clk_bw_check((*(sde_crtc)).cesta_client, (((&raw mut (params))) as *mut sde_cesta_params));
    }
    sde_cesta_clk_bw_update((*(sde_crtc)).cesta_client, (((&raw mut (params))) as *mut sde_cesta_params));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_crtc_cesta_update\0".as_ptr()) as *const u8), (134 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((params).enable) as i32), (((params).post_commit) as i32), (((params).pwr_st_override) as i32), commit_state, (((params).max_vote) as i32), ((params).data).core_clk_rate_ab, ((params).data).core_clk_rate_ib, ((params).data).bw_ab, ((params).data).bw_ib, (3235823343 as u32));
    return (0 as i32);
}

// source line 140
unsafe extern "C" fn mi_sde_core_perf_crtc_cesta_update(mut sde_kms: *mut sde_kms, mut sde_crtc: *mut sde_crtc, mut sde_cstate: *mut sde_crtc_state, mut perf: *mut sde_core_perf_params, mut commit_state: u32, mut check: bool) -> i32 {
    let mut params: sde_cesta_params = { let mut __init: sde_cesta_params = core::mem::zeroed();
__init.enable = ((0 as i32)) != 0;
__init };
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
    if (((!(!(sde_crtc).is_null()))) || ((!(!((*(sde_crtc)).cesta_client).is_null())))) {
        mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
        return (0 as i32);
    }
    if (((!((*(sde_cstate)).bw_control))) || ((((((*(sde_kms)).perf).perf_tune).mode) != ((0 as u32))))) {
        (params).max_vote = ((1 as i32)) != 0;
    }
    (*(perf)).ubwc_clk_rate = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((28 as i32)) as isize))).value } else { (0 as u64) });
    if ((commit_state) != ((((4 as i32)) as u32))) {
        if (params).max_vote {
            ((params).data).core_clk_rate_ab = (0 as u64);
            ((params).data).core_clk_rate_ib = ((*(sde_kms)).perf).max_core_clk_rate;
            ((params).data).bw_ab = (0 as u64);
            ((params).data).bw_ib = ((((((*((*(sde_kms)).catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64)));
        } else {
            ((params).data).core_clk_rate_ab = (*(perf)).ubwc_clk_rate;
            ((params).data).core_clk_rate_ib = (*(perf)).core_clk_rate;
            ((params).data).bw_ab = (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
            ((params).data).bw_ib = (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize));
        }
    }
    (params).enable = ((if ((commit_state) == ((((4 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) != 0;
    (params).post_commit = ((if ((commit_state) == ((((2 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
    (params).pwr_st_override = ((if ((((((commit_state) == ((((3 as i32)) as u32)))) || (((commit_state) == ((((4 as i32)) as u32)))))) || ((((((*((*(sde_crtc)).cesta_client)).enabled) as i32)) != ((((params).enable) as i32))))) { (1 as i32) } else { (0 as i32) })) != 0;
    if check {
        let mut ret: i32 = sde_cesta_clk_bw_check((*(sde_crtc)).cesta_client, (((&raw mut (params))) as *mut sde_cesta_params));
        mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
        return ret;
    }
    sde_cesta_clk_bw_update((*(sde_crtc)).cesta_client, (((&raw mut (params))) as *mut sde_cesta_params));
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"mi_sde_core_perf_crtc_cesta_update\0".as_ptr()) as *const u8), (195 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((params).enable) as i32), (((params).post_commit) as i32), (((params).pwr_st_override) as i32), commit_state, (((params).max_vote) as i32), ((params).data).core_clk_rate_ab, ((params).data).core_clk_rate_ib, ((params).data).bw_ab, ((params).data).bw_ib, (3235823343 as u32));
    return (0 as i32);
}

// source line 201
unsafe extern "C" fn _sde_core_perf_calc_crtc(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut perf: *mut sde_core_perf_params) {
    let mut sde_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = 0 as i32;
    if (((((((((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null()))))) || ((!(!(crtc).is_null()))))) || ((!(!(state).is_null()))))) || ((!(!(perf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_calc_crtc\0".as_ptr()) as *const u8), (210 as i32)) };
        return;
    }
    sde_cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    memset(((perf) as *mut core::ffi::c_void), (0 as i32), (88u64));
    (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((10 as i32)) as isize))).value } else { (0 as u64) });
    (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((11 as i32)) as isize))).value } else { (0 as u64) });
    if (*(sde_cstate)).bw_split_vote {
        (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((12 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((13 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((14 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((15 as i32)) as isize))).value } else { (0 as u64) });
    } else {
        (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((10 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((11 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((10 as i32)) as isize))).value } else { (0 as u64) });
        (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)) = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((11 as i32)) as isize))).value } else { (0 as u64) });
    }
    (*(perf)).core_clk_rate = (if ((!(sde_cstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((9 as i32)) as isize))).value } else { (0 as u64) });
    if (!((*(sde_cstate)).bw_control)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)) = ((((((*((*(kms)).catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64)));
                (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
        (*(perf)).core_clk_rate = ((*(kms)).perf).max_core_clk_rate;
    } else {
        if (((((*(kms)).perf).perf_tune).mode) == ((((1 as i32)) as u32))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                    (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                }
            }
            (*(perf)).core_clk_rate = (0 as u64);
        } else {
            if (((((*(kms)).perf).perf_tune).mode) == ((((2 as i32)) as u32))) {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((4 as i32)))) { break '__kf_loop_3; }
                        (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)) = { let mut __UNIQUE_ID_x__751: u64 = ((*(kms)).perf).fix_core_ab_vote;
let mut __UNIQUE_ID_y__752: u64 = (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize));
{
    {
    }
}
(if ((__UNIQUE_ID_x__751) > (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
                        (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)) = { let mut __UNIQUE_ID_x__754: u64 = ((*(kms)).perf).fix_core_ib_vote;
let mut __UNIQUE_ID_y__755: u64 = (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize));
{
    {
    }
}
(if ((__UNIQUE_ID_x__754) > (__UNIQUE_ID_y__755)) { __UNIQUE_ID_x__754 } else { __UNIQUE_ID_y__755 }) };
                    }
                }
                (*(perf)).core_clk_rate = { let mut __UNIQUE_ID_x__757: u64 = ((*(kms)).perf).fix_core_clk_rate;
let mut __UNIQUE_ID_y__758: u64 = (*(perf)).core_clk_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__757) > (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
            }
        }
    }
    (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = { let mut x_: u64 = (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize));
let mut n_: i32 = (126 as i32);
let mut d_: i32 = (100 as i32);
let mut q: u64 = { let __a: u64 = x_; let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u64 = { let __a: u64 = x_; let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u64)))).wrapping_add({ let __a: u64 = ((r).wrapping_mul(((n_) as u64))); let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((3 as i32)) as isize)) = (0 as u64);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_calc_crtc\0".as_ptr()) as *const u8), (282 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(perf)).core_clk_rate, (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_calc_crtc\0".as_ptr()) as *const u8), (289 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) >> (((32 as i32)) as u32)), (((*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize))) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
    trace_sde_perf_calc_crtc(((*(crtc)).base).id, (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)), (((*(perf)).core_clk_rate) as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d clk_rate=%llu core_ib=%llu core_ab=%llu llcc_ib=%llu llcc_ab=%llu mem_ib=%llu mem_ab=%llu\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (*(perf)).core_clk_rate, (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(perf)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(perf)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)));
        } else {
            (0 as i32);
        }
    }
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_check(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut bw: u32 = 0 as u32;
    let mut threshold: u32 = 0 as u32;
    let mut bw_sum_of_intfs: u64 = (0 as u64);
    let mut curr_client_type: u32 = 0 as u32;
    let mut sde_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut current_clk_rate: u64 = 0 as u64;
    let mut new_clk_rate: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_check\0".as_ptr()) as *const u8), (325 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_check\0".as_ptr()) as *const u8), (331 as i32)) };
        return (0 as i32);
    }
    sde_cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
    _sde_core_perf_calc_crtc(kms, crtc, state, (((&raw mut (*(sde_cstate)).new_perf)) as *mut sde_core_perf_params));
    if sde_cesta_is_enabled((((*((*((*(kms)).dev)).primary)).index) as u32)) {
        return mi_sde_core_perf_crtc_cesta_update(kms, sde_crtc, sde_cstate, (((&raw mut (*(sde_cstate)).new_perf)) as *mut sde_core_perf_params), (0 as u32), ((1 as i32)) != 0);
    }
    current_clk_rate = ((*(kms)).perf).core_clk_rate;
    new_clk_rate = ((*(sde_cstate)).new_perf).core_clk_rate;
    if ((new_clk_rate) > (current_clk_rate)) {
        new_clk_rate = ((clk_round_rate(((*(kms)).perf).core_clk, new_clk_rate)) as u64);
        ret = sde_power_clk_set_rate((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((*(kms)).perf).clk_name, new_clk_rate, (((1 as i32)) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]cannot reserve core clk rate:%llu\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_check\0".as_ptr()) as *const u8), (362 as i32), new_clk_rate) };
            return ((7 as i32)).wrapping_neg();
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            bw_sum_of_intfs = (*((((&raw mut ((*(sde_cstate)).new_perf).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize));
            curr_client_type = sde_crtc_get_client_type(crtc);
            {
                tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((((((_sde_core_perf_crtc_is_power_on(tmp_crtc)) as i32)) != 0) && (((sde_crtc_get_client_type(tmp_crtc)) == (curr_client_type))))) && (((tmp_crtc) != (crtc)))) {
                        let mut tmp_cstate: *mut sde_crtc_state = { {
}
((((((((*(tmp_crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d bw:%llu ctrl:%d\n\0".as_ptr()) as *const u8), ((*(tmp_crtc)).base).id, (*((((&raw mut ((*(tmp_cstate)).new_perf).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)), (((*(tmp_cstate)).bw_control) as i32));
                            } else {
                                (0 as i32);
                            }
                        }
                        if (*(tmp_cstate)).bw_control {
                            { let __old = bw_sum_of_intfs; let __nv = __old.wrapping_add((*((((&raw mut ((*(tmp_cstate)).new_perf).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))); bw_sum_of_intfs = __nv; __nv };
                        }
                    }
                }
            }
            bw = (({ let mut _tmp: u64 = ((((bw_sum_of_intfs).wrapping_add((((1000 as i32)) as u64)))).wrapping_sub((((1 as i32)) as u64)));
{ let mut __base: u32 = (((1000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
_tmp = { let __a: u64 = _tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
_tmp }) as u32);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"calculated bandwidth=%uk\n\0".as_ptr()) as *const u8), bw);
                } else {
                    (0 as i32);
                }
            }
            threshold = ((*((*(kms)).catalog)).perf).max_bw_high;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"final threshold bw limit = %d\n\0".as_ptr()) as *const u8), threshold);
                } else {
                    (0 as i32);
                }
            }
            if (!((*(sde_cstate)).bw_control)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"bypass bandwidth check\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
            } else {
                if (!((threshold) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no bandwidth limits specified\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_check\0".as_ptr()) as *const u8), (406 as i32)) };
                    return ((7 as i32)).wrapping_neg();
                } else {
                    if ((bw) > (threshold)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]exceeds bandwidth: %ukb > %ukb\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_check\0".as_ptr()) as *const u8), (410 as i32), bw, threshold) };
                        return ((7 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 418
#[inline(always)]
unsafe extern "C" fn _is_crtc_client_type_matches(mut tmp_crtc: *mut drm_crtc, mut curr_client_type: u32, mut perf: *mut sde_core_perf) -> bool {
    if (!(!(tmp_crtc).is_null())) {
        return ((0 as i32)) != 0;
    } else {
        if (((((*(perf)).bw_vote_mode) == ((((2 as i32)) as u32)))) && (((((*(perf)).sde_rsc_available) as i32)) != 0)) {
            return ((curr_client_type) == (sde_crtc_get_client_type(tmp_crtc)));
        } else {
            return ((1 as i32)) != 0;
        }
    }
    false
}

// source line 431
#[inline(always)]
unsafe extern "C" fn _get_sde_client_type(mut curr_client_type: u32, mut perf: *mut sde_core_perf) -> u32 {
    if (((((*(perf)).bw_vote_mode) == ((((2 as i32)) as u32)))) && (((((*(perf)).sde_rsc_available) as i32)) != 0)) {
        return curr_client_type;
    } else {
        if (((((*(perf)).bw_vote_mode) != ((0 as u32)))) && (((((*(perf)).sde_rsc_available) as i32)) != 0)) {
            return (((2 as i32)) as u32);
        } else {
            return (0 as u32);
        }
    }
    0 as u32
}

// source line 445
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_llcc_stale_configure(mut sde_cfg: *mut sde_mdss_cfg, mut slice: *mut llcc_slice_desc) {
    let mut params: llcc_staling_mode_params = { let mut __init: llcc_staling_mode_params = core::mem::zeroed();
__init.staling_mode = (0 as u32);
__init };
    if (((((!(!(sde_cfg).is_null()))) || ((!(!(slice).is_null()))))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (*(sde_cfg)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    llcc_configure_staling_mode(slice, (((&raw mut (params))) as *mut llcc_staling_mode_params));
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_llcc_stale_frame(mut crtc: *mut drm_crtc, mut r#type: u32) {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_llcc_stale_frame\0".as_ptr()) as *const u8), (460 as i32)) };
        return;
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_llcc_stale_frame\0".as_ptr()) as *const u8), (466 as i32)) };
        return;
    }
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize)))))) {
        return;
    }
    llcc_notif_staling_inc_counter(((*((((&raw mut (*((*(kms)).catalog)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((r#type) as isize))).slice);
}

// source line 494
unsafe extern "C" fn _sde_core_perf_activate_llcc(mut kms: *mut sde_kms, mut r#type: u32, mut activate: bool) -> i32 {
    let mut slice: *mut llcc_slice_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
    let mut drm_dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut scid: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if (((((!(!(kms).is_null()))) || ((!(!((*(kms)).dev).is_null()))))) || ((!(!((*((*(kms)).dev)).dev).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wrong params won't activate llcc\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_activate_llcc\0".as_ptr()) as *const u8), (505 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        drm_dev = (*(kms)).dev;
        dev = (*(drm_dev)).dev;
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        if (((((((activate) as i32)) != 0) && (((((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as i32)) != 0))) || ((((!(activate))) && ((!((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize)))))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skip llcc type:%d request:%d state:%d\n\0".as_ptr()) as *const u8), r#type, ((activate) as i32), (((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_exit;
        }
        slice = llcc_slice_getd(((((*((((&raw mut (*((*(kms)).catalog)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((r#type) as isize))).llcc_uid) as u32));
        if IS_ERR_OR_NULL(((slice) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get llcc slice for uid:%d\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_activate_llcc\0".as_ptr()) as *const u8), (525 as i32), ((*((((&raw mut (*((*(kms)).catalog)).sc_cfg)) as *mut sde_sc_cfg)).wrapping_offset((r#type) as isize))).llcc_uid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        scid = ((llcc_get_slice_id(slice)) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_activate_llcc\0".as_ptr()) as *const u8), (531 as i32), ((-1i128) as i32), ((activate) as i32), r#type, (((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as i32), scid, (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%sactivate the llcc type:%d state:%d scid:%d\n\0".as_ptr()) as *const u8), (if (((activate) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"de\0".as_ptr()) as *mut u8) }), r#type, (((*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as i32), scid);
            } else {
                (0 as i32);
            }
        }
        if activate {
            llcc_slice_activate(slice);
            (*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize)) = ((1 as i32)) != 0;
        } else {
            llcc_slice_deactivate(slice);
            (*((((&raw mut ((*(kms)).perf).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize)) = ((0 as i32)) != 0;
        }
    } // label: exit
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]error %sactivating llcc type:%d rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_activate_llcc\0".as_ptr()) as *const u8), (546 as i32), (if (((activate) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b"de\0".as_ptr()) as *mut u8) }), r#type, rc) };
    }
    return rc;
    0 as i32
}

// source line 551
unsafe extern "C" fn _sde_core_perf_crtc_set_llcc_cache_type(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut r#type: u32) {
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cur_perf: *mut sde_core_perf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf_params);
    let mut curr_client_type: u32 = sde_crtc_get_client_type(crtc);
    let mut llcc_active: u32 = (0 as u32);
    if (!((((generic_test_bit(((r#type) as u64), (((((&raw mut (*(((*(kms)).perf).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32)) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"system cache %d is not enabled!. Won't use\n\0".as_ptr()) as *const u8), r#type);
            } else {
                (0 as i32);
            }
        }
        return;
    }
    {
        tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((_sde_core_perf_crtc_is_power_on(tmp_crtc)) as i32)) != 0) && ((((_is_crtc_client_type_matches(tmp_crtc, curr_client_type, (((&raw mut (*(kms)).perf)) as *mut sde_core_perf))) as i32)) != 0)) {
                sde_crtc = { {
}
(((((((tmp_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
                cur_perf = (((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params);
                { let __old = llcc_active; let __nv = (__old | ((((*((((&raw mut (*(cur_perf)).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as u32))); llcc_active = __nv; __nv };
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d type:%d llcc:%u active:0x%x\n\0".as_ptr()) as *const u8), ((*(tmp_crtc)).base).id, r#type, (((*((((&raw mut (*(cur_perf)).llcc_active)) as *mut bool)).wrapping_offset((r#type) as isize))) as i32), llcc_active);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    _sde_core_perf_activate_llcc(kms, r#type, ((if (llcc_active) != 0 { (1 as i32) } else { (0 as i32) })) != 0);
}

// source line 588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_update_llcc(mut crtc: *mut drm_crtc) {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut old: *mut sde_core_perf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf_params);
    let mut new: *mut sde_core_perf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf_params);
    let mut update_llcc: [i32; 3] = { let mut __init: [i32; 3] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update_llcc\0".as_ptr()) as *const u8), (597 as i32)) };
        return;
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update_llcc\0".as_ptr()) as *const u8), (603 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    old = (((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params);
    new = (((&raw mut (*(sde_crtc)).new_perf)) as *mut sde_core_perf_params);
    mutex_lock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            if (!((((((((*(kms)).perf).sys_cache_enabled) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"system cache[%d] is disabled from debugfs\n\0".as_ptr()) as *const u8), i);
                    } else {
                        (0 as i32);
                    }
                }
                (*((((&raw mut (*(new)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
            }
        }
    }
    if _sde_core_perf_crtc_is_power_on(crtc) {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
                if (((((*((((&raw mut (*(new)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize))) as i32)) != ((((*((((&raw mut (*(old)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize))) as i32))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d llcc=%d new=%d old=%d\0".as_ptr()) as *const u8), ((*(crtc)).base).id, i, (((*((((&raw mut (*(new)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize))) as i32), (((*((((&raw mut (*(old)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize))) as i32));
                        } else {
                            (0 as i32);
                        }
                    }
                    (*((((&raw mut (*(old)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(new)).llcc_active)) as *mut bool)).wrapping_offset((i) as isize));
                    (*((((&raw mut (update_llcc))) as *mut i32)).wrapping_offset((i) as isize)) = (1 as i32);
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
                (*((((&raw mut (update_llcc))) as *mut i32)).wrapping_offset((i) as isize)) = (1 as i32);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_4; }
            if ((*((((&raw mut (update_llcc))) as *mut i32)).wrapping_offset((i) as isize))) != 0 {
                _sde_core_perf_crtc_set_llcc_cache_type(kms, crtc, ((i) as u32));
            }
        }
    }
    mutex_unlock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
}

// source line 648
unsafe extern "C" fn _sde_core_uidle_setup_wd(mut kms: *mut sde_kms, mut enable: bool) {
    let mut wd: sde_uidle_wd_cfg = core::mem::zeroed::<sde_uidle_wd_cfg>();
    let mut uidle: *mut sde_hw_uidle = (*(kms)).hw_uidle;
    (wd).enable = enable;
    (wd).clear = ((0 as i32)) != 0;
    (wd).granularity = (((1 as i32)) as u32);
    (wd).heart_beat = (0 as u32);
    (wd).load_value = (((18 as i32)) as u32);
    if (((*(uidle)).ops).setup_wd_timer).is_some() {
        ((((*(uidle)).ops).setup_wd_timer).unwrap_unchecked())(uidle, (((&raw mut (wd))) as *mut sde_uidle_wd_cfg));
    }
}

// source line 665
unsafe extern "C" fn _sde_core_uidle_fal10_override(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc) -> bool {
    let mut fal10_override: bool = false;
    let mut is_vid_mode: bool = ((0 as i32)) != 0;
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    fal10_override = ((*((*(kms)).catalog)).uidle_cfg).fal10_override;
    if (!(fal10_override)) {
        return ((0 as i32)) != 0;
    }
    {
        drm_enc = { {
}
((((((((*((((&raw mut ((*((*(kms)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(kms)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(drm_enc)).crtc) != (crtc)) {
                continue '__kf_loop_1;
            }
            if sde_encoder_check_curr_mode(drm_enc, (((1 as i32)) as u32)) {
                is_vid_mode = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_uidle_fal10_override\0".as_ptr()) as *const u8), (685 as i32), ((-1i128) as i32), ((fal10_override) as i32), ((is_vid_mode) as i32), (3235823343 as u32));
    return (((((fal10_override) as i32)) != 0) && ((((is_vid_mode) as i32)) != 0));
}

// source line 690
unsafe extern "C" fn _sde_core_uidle_setup_cfg(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut state: u32) {
    let mut cfg: sde_uidle_ctl_cfg = core::mem::zeroed::<sde_uidle_ctl_cfg>();
    let mut uidle: *mut sde_hw_uidle = (*(kms)).hw_uidle;
    (cfg).uidle_state = state;
    (cfg).fal10_danger = ((*((*(kms)).catalog)).uidle_cfg).fal10_danger;
    (cfg).fal10_exit_cnt = ((*((*(kms)).catalog)).uidle_cfg).fal10_exit_cnt;
    (cfg).fal10_exit_danger = ((*((*(kms)).catalog)).uidle_cfg).fal10_exit_danger;
    (cfg).fal10_override = _sde_core_uidle_fal10_override(kms, crtc);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fal10_danger:%d fal10_exit_cnt:%d fal10_exit_danger:%d\n\0".as_ptr()) as *const u8), (cfg).fal10_danger, (cfg).fal10_exit_cnt, (cfg).fal10_exit_danger);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_uidle_setup_cfg\0".as_ptr()) as *const u8), (709 as i32), ((-1i128) as i32), state, (cfg).fal10_danger, (cfg).fal10_exit_cnt, (cfg).fal10_exit_danger, (3235823343 as u32));
    if (((*(uidle)).ops).set_uidle_ctl).is_some() {
        ((((*(uidle)).ops).set_uidle_ctl).unwrap_unchecked())(uidle, (((&raw mut (cfg))) as *mut sde_uidle_ctl_cfg));
    }
}

// source line 715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_uidle_setup_ctl(mut crtc: *mut drm_crtc, mut enable: bool) {
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    {
        drm_enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(drm_enc)).crtc) != (crtc)) {
                continue '__kf_loop_1;
            }
            sde_encoder_uidle_enable(drm_enc, enable);
        }
    }
}

// source line 729
unsafe extern "C" fn _sde_core_perf_enable_uidle(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut uidle_state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut enable: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        enable = ((uidle_state) > ((0 as u32)));
        if (((((((!(!((*(kms)).dev).is_null()))) || ((!(!((*((*(kms)).dev)).dev).is_null()))))) || ((!(!((*(kms)).hw_uidle).is_null()))))) || (((uidle_state) >= ((((3 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wrong params won't enable uidle_state %d\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_enable_uidle\0".as_ptr()) as *const u8), (737 as i32), uidle_state) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_enable_uidle\0".as_ptr()) as *const u8), (742 as i32), ((-1i128) as i32), uidle_state, (3235823343 as u32));
        _sde_core_uidle_setup_wd(kms, enable);
        _sde_core_uidle_setup_cfg(kms, crtc, uidle_state);
        sde_core_perf_uidle_setup_ctl(crtc, ((1 as i32)) != 0);
        ((*(kms)).perf).uidle_enabled = enable;
    } // label: exit
    return rc;
    0 as i32
}

// source line 753
#[inline(always)]
unsafe extern "C" fn _sde_core_perf_is_wb(mut crtc: *mut drm_crtc) -> bool {
    let mut if_mode: u32 = (0 as u32);
    if_mode = sde_crtc_get_intf_mode(crtc, (*(crtc)).state);
    if ((((if_mode) == ((((3 as i32)) as u32)))) || (((if_mode) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 765
unsafe extern "C" fn _sde_core_perf_is_cwb(mut crtc: *mut drm_crtc) -> bool {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(encoder)).crtc) == (crtc))) && ((((sde_encoder_in_clone_mode(encoder)) as i32)) != 0)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 780
unsafe extern "C" fn _sde_core_perf_uidle_setup_cntr(mut sde_kms: *mut sde_kms, mut enable: bool) {
    let mut uidle: *mut sde_hw_uidle = (*(sde_kms)).hw_uidle;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_uidle_setup_cntr\0".as_ptr()) as *const u8), (787 as i32), ((-1i128) as i32), ((enable) as i32), (3235823343 as u32));
    if (((*(uidle)).ops).uidle_setup_cntr).is_some() {
        ((((*(uidle)).ops).uidle_setup_cntr).unwrap_unchecked())(uidle, enable);
        ((*((*(sde_kms)).catalog)).uidle_cfg).perf_cntr_en = enable;
    }
}

// source line 794
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_update_uidle(mut crtc: *mut drm_crtc, mut enable: bool) {
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut uidle_status: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut num_crtc: u32 = 0 as u32;
    let mut uidle_crtc_status: u32 = 0 as u32;
    '__lbl_exit: {
        uidle_status = (((2 as i32)) as u32);
        num_crtc = (0 as u32);
        if (!(!(crtc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update_uidle\0".as_ptr()) as *const u8), (803 as i32)) };
            return;
        }
        kms = _sde_crtc_get_kms(crtc);
        if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update_uidle\0".as_ptr()) as *const u8), (809 as i32)) };
            return;
        }
        mutex_lock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
        if (((!((((*(((*(kms)).perf).catalog)).uidle_cfg).uidle_rev) != 0))) || ((((((enable) as i32)) != 0) && ((!(((*(((*(kms)).perf).catalog)).uidle_cfg).debugfs_ctrl)))))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"uidle is not enabled %d %d\n\0".as_ptr()) as *const u8), ((*(((*(kms)).perf).catalog)).uidle_cfg).uidle_rev, ((((*(((*(kms)).perf).catalog)).uidle_cfg).debugfs_ctrl) as i32));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_exit;
        }
        {
            tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                uidle_crtc_status = (((2 as i32)) as u32);
                if _sde_core_perf_crtc_is_power_on(tmp_crtc) {
                    { let __old = num_crtc; let __nv = (__old).wrapping_add(1); num_crtc = __nv; __old };
                    fps = sde_crtc_get_dfps_maxfps(tmp_crtc);
                    if (!((fps) != 0)) {
                        fps = sde_crtc_get_fps_mode(tmp_crtc);
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d fps:%d wb:%d cwb:%d uidle:%d uidle_crtc:%d en:%d\n\0".as_ptr()) as *const u8), ((*(tmp_crtc)).base).id, fps, ((_sde_core_perf_is_wb(tmp_crtc)) as i32), ((_sde_core_perf_is_cwb(tmp_crtc)) as i32), uidle_status, uidle_crtc_status, ((enable) as i32));
                        } else {
                            (0 as i32);
                        }
                    }
                    if ((((((((num_crtc) > ((((1 as i32)) as u32)))) || ((((_sde_core_perf_is_wb(tmp_crtc)) as i32)) != 0))) || ((((_sde_core_perf_is_cwb(tmp_crtc)) as i32)) != 0))) || ((!((fps) != 0)))) {
                        uidle_status = (0 as u32);
                        break '__kf_loop_1;
                    }
                    if ((fps) <= (((*(((*(kms)).perf).catalog)).uidle_cfg).max_fps)) {
                        uidle_crtc_status = (((1 as i32)) as u32);
                    } else {
                        if ((fps) <= (((*(((*(kms)).perf).catalog)).uidle_cfg).max_fal1_fps)) {
                            uidle_crtc_status = (((1 as i32)) as u32);
                        } else {
                            uidle_crtc_status = (0 as u32);
                        }
                    }
                    if ((uidle_crtc_status) < (uidle_status)) {
                        uidle_status = uidle_crtc_status;
                    }
                    if ((uidle_status) == ((0 as u32))) {
                        break '__kf_loop_1;
                    }
                }
            }
        }
        _sde_core_perf_enable_uidle(kms, crtc, (if (((enable) as i32)) != 0 { uidle_status } else { (0 as u32) }));
        ((*(((*(kms)).perf).catalog)).uidle_cfg).dirty = (!(enable));
        if (((*((*(kms)).catalog)).uidle_cfg).debugfs_perf) != 0 {
            _sde_core_perf_uidle_setup_cntr(kms, enable);
        }
    } // label: exit
    mutex_unlock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
}

// source line 881
unsafe extern "C" fn _sde_core_perf_crtc_update_bus(mut kms: *mut sde_kms, mut crtc: *mut drm_crtc, mut bus_id: u32) {
    let mut bw_sum_of_intfs: u64 = (0 as u64);
    let mut bus_ib_quota: u64 = (0 as u64);
    let mut bus_ab_quota: u64 = 0 as u64;
    let mut client_vote: u32 = 0 as u32;
    let mut curr_client_type: u32 = sde_crtc_get_client_type(crtc);
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut r#priv: *mut msm_drm_private = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut tmp_bw_ctl: u64 = 0 as u64;
    {
        tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((_sde_core_perf_crtc_is_power_on(tmp_crtc)) as i32)) != 0) && ((((_is_crtc_client_type_matches(tmp_crtc, curr_client_type, (((&raw mut (*(kms)).perf)) as *mut sde_core_perf))) as i32)) != 0)) {
                sde_crtc = { {
}
(((((((tmp_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
                tmp_bw_ctl = (*((((&raw mut ((*(sde_crtc)).cur_perf).bw_ctl)) as *mut u64)).wrapping_offset((bus_id) as isize));
                { let __old = bw_sum_of_intfs; let __nv = __old.wrapping_add(tmp_bw_ctl); bw_sum_of_intfs = __nv; __nv };
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d bus_id=%d bw=%llu\n\0".as_ptr()) as *const u8), ((*(tmp_crtc)).base).id, bus_id, tmp_bw_ctl);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    }
    bus_ab_quota = { let mut __UNIQUE_ID_x__760: u64 = bw_sum_of_intfs;
let mut __UNIQUE_ID_y__761: u64 = (((*(kms)).perf).perf_tune).min_bus_vote;
{
    {
    }
}
(if ((__UNIQUE_ID_x__760) > (__UNIQUE_ID_y__761)) { __UNIQUE_ID_x__760 } else { __UNIQUE_ID_y__761 }) };
    bus_ab_quota = { let mut __UNIQUE_ID_x__763: u64 = bus_ab_quota;
let mut __UNIQUE_ID_y__764: u64 = ((((((*((*(kms)).catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__763) < (__UNIQUE_ID_y__764)) { __UNIQUE_ID_x__763 } else { __UNIQUE_ID_y__764 }) };
    if (((((((*((*(kms)).catalog)).perf).num_ddr_channels) != 0) && ((((*((*(kms)).catalog)).perf).dram_efficiency) != 0))) && (((bus_id) != ((((3 as i32)) as u32))))) {
        bus_ib_quota = div_u64(((div_u64(bus_ab_quota, ((*((*(kms)).catalog)).perf).num_ddr_channels)).wrapping_mul((((100 as i32)) as u64))), ((*((*(kms)).catalog)).perf).dram_efficiency);
    }
    if (((((*(kms)).perf).perf_tune).mode) == ((((2 as i32)) as u32))) {
        bus_ab_quota = { let mut __UNIQUE_ID_x__766: u64 = ((*(kms)).perf).fix_core_ab_vote;
let mut __UNIQUE_ID_y__767: u64 = bus_ab_quota;
{
    {
    }
}
(if ((__UNIQUE_ID_x__766) > (__UNIQUE_ID_y__767)) { __UNIQUE_ID_x__766 } else { __UNIQUE_ID_y__767 }) };
        bus_ib_quota = { let mut __UNIQUE_ID_x__769: u64 = ((*(kms)).perf).fix_core_ib_vote;
let mut __UNIQUE_ID_y__770: u64 = bus_ib_quota;
{
    {
    }
}
(if ((__UNIQUE_ID_x__769) > (__UNIQUE_ID_y__770)) { __UNIQUE_ID_x__769 } else { __UNIQUE_ID_y__770 }) };
    }
    client_vote = _get_sde_client_type(curr_client_type, (((&raw mut (*(kms)).perf)) as *mut sde_core_perf));
    match ((client_vote) as i128) {
        0 => '__kf_sw_2: {
            sde_power_data_bus_set_quota((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), bus_id, bus_ab_quota, bus_ib_quota);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"client:%s bus_id=%d ab=%llu ib=%llu\n\0".as_ptr()) as *const u8), ((b"rt\0".as_ptr()) as *mut u8), bus_id, bus_ab_quota, bus_ib_quota);
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_2;
        },
        2 => '__kf_sw_2: {
            sde_cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
            sde_rsc_client_vote((*(sde_cstate)).rsc_client, bus_id, bus_ab_quota, bus_ib_quota);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"client:%s bus_id=%d ab=%llu ib=%llu\n\0".as_ptr()) as *const u8), ((b"rt_rsc\0".as_ptr()) as *mut u8), bus_id, bus_ab_quota, bus_ib_quota);
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid client type:%d\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_crtc_update_bus\0".as_ptr()) as *const u8), (949 as i32), curr_client_type) };
            break '__kf_sw_2;
        },
    }
    if ((*(kms)).perf).bw_vote_mode_updated {
        match ((((*(kms)).perf).bw_vote_mode) as i128) {
            1 => '__kf_sw_3: {
                sde_power_data_bus_set_quota((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), bus_id, (0 as u64), (0 as u64));
                ((*(kms)).perf).bw_vote_mode_updated = ((0 as i32)) != 0;
                break '__kf_sw_3;
            },
            0 => '__kf_sw_3: {
                sde_cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                if !((*(sde_cstate)).rsc_client).is_null() {
                    sde_rsc_client_vote((*(sde_cstate)).rsc_client, bus_id, (0 as u64), (0 as u64));
                    ((*(kms)).perf).bw_vote_mode_updated = ((0 as i32)) != 0;
                }
                break '__kf_sw_3;
            },
            _ => '__kf_sw_3: {
                break '__kf_sw_3;
            },
        }
    }
}

// source line 984
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_release_bw(mut crtc: *mut drm_crtc) {
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_release_bw\0".as_ptr()) as *const u8), (993 as i32)) };
        return;
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_release_bw\0".as_ptr()) as *const u8), (999 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if sde_cesta_is_enabled((((*((*((*(kms)).dev)).primary)).index) as u32)) {
        return;
    }
    if ((((sde_crtc_get_intf_mode(crtc, (*(crtc)).state)) != ((((1 as i32)) as u32)))) && (((sde_crtc_get_client_type(crtc)) != ((((2 as i32)) as u32))))) {
        return;
    }
    if ((sde_crtc_get_intf_mode(crtc, (*(crtc)).state)) == ((((1 as i32)) as u32))) {
        {
            tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((((_sde_core_perf_crtc_is_power_on(tmp_crtc)) as i32)) != 0) && (((sde_crtc_get_intf_mode(tmp_crtc, (*(tmp_crtc)).state)) == ((((2 as i32)) as u32))))) {
                    return;
                }
            }
        }
    }
    if (((*(kms)).perf).enable_bw_release) != 0 {
        trace_sde_cmd_release_bw(((*(crtc)).base).id);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Release BW crtc=%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut ((*(sde_crtc)).cur_perf).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)) = (0 as u64);
                _sde_core_perf_crtc_update_bus(kms, crtc, ((i) as u32));
            }
        }
    }
}

// source line 1038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_reserve_res(mut crtc: *mut drm_crtc, mut reserve_rate: u64) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut phandle: *mut sde_power_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_reserve_res\0".as_ptr()) as *const u8), (1046 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_reserve_res\0".as_ptr()) as *const u8), (1054 as i32)) };
        return;
    }
    r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
    ((*(kms)).perf).core_clk_reserve_rate = { let mut __UNIQUE_ID_x__772: u64 = ((*(kms)).perf).core_clk_reserve_rate;
let mut __UNIQUE_ID_y__773: u64 = reserve_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__772) > (__UNIQUE_ID_y__773)) { __UNIQUE_ID_x__772 } else { __UNIQUE_ID_y__773 }) };
    ((*(kms)).perf).core_clk_reserve_rate = { let mut __UNIQUE_ID_x__775: u64 = ((*(kms)).perf).core_clk_reserve_rate;
let mut __UNIQUE_ID_y__776: u64 = ((*(kms)).perf).max_core_clk_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__775) < (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) };
    phandle = (if !(((*(kms)).perf).cesta_phandle).is_null() { ((*(kms)).perf).cesta_phandle } else { (((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle) });
    sde_power_clk_reserve_rate(phandle, ((*(kms)).perf).clk_name, ((*(kms)).perf).core_clk_reserve_rate);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"reserve clk:%llu\n\0".as_ptr()) as *const u8), ((*(kms)).perf).core_clk_reserve_rate);
        } else {
            (0 as i32);
        }
    }
}

// source line 1072
unsafe extern "C" fn _sde_core_perf_get_core_clk_rate(mut kms: *mut sde_kms) -> u64 {
    let mut clk_rate: u64 = (((*(kms)).perf).perf_tune).min_core_clk;
    let mut tmp_crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut tmp_rate: u64 = 0 as u64;
    {
        tmp_crtc = { {
}
((((((((*((((&raw mut ((*((*(kms)).dev)).mode_config).crtc_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_crtc = { {
}
(((((((((*(tmp_crtc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc) }; tmp_crtc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tmp_crtc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(kms)).dev)).mode_config).crtc_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if _sde_core_perf_crtc_is_power_on(tmp_crtc) {
                sde_crtc = { {
}
(((((((tmp_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
                tmp_rate = ((*(sde_crtc)).cur_perf).core_clk_rate;
                clk_rate = { let mut __UNIQUE_ID_x__778: u64 = tmp_rate;
let mut __UNIQUE_ID_y__779: u64 = clk_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__778) > (__UNIQUE_ID_y__779)) { __UNIQUE_ID_x__778 } else { __UNIQUE_ID_y__779 }) };
                clk_rate = ((clk_round_rate(((*(kms)).perf).core_clk, clk_rate)) as u64);
            }
        }
    }
    if (((((*(kms)).perf).perf_tune).mode) == ((((2 as i32)) as u32))) {
        clk_rate = { let mut __UNIQUE_ID_x__781: u64 = ((*(kms)).perf).fix_core_clk_rate;
let mut __UNIQUE_ID_y__782: u64 = clk_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__781) > (__UNIQUE_ID_y__782)) { __UNIQUE_ID_x__781 } else { __UNIQUE_ID_y__782 }) };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"clk:%llu\n\0".as_ptr()) as *const u8), clk_rate);
        } else {
            (0 as i32);
        }
    }
    return clk_rate;
}

// source line 1100
unsafe extern "C" fn _sde_core_perf_crtc_update_check(mut crtc: *mut drm_crtc, mut params_changed: i32, mut update_bus: *mut i32, mut update_clk: *mut i32) {
    let mut kms: *mut sde_kms = _sde_crtc_get_kms(crtc);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut old: *mut sde_core_perf_params = (((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params);
    let mut new: *mut sde_core_perf_params = (((&raw mut (*(sde_crtc)).new_perf)) as *mut sde_core_perf_params);
    let mut i: i32 = 0 as i32;
    if (!(!(kms).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (((((params_changed) != 0) && ((((*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))) > ((*((((&raw mut (*(old)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))))))) || ((((!((params_changed) != 0))) && ((((*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))) < ((*((((&raw mut (*(old)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)))))))) {
                { let __lp = (update_bus) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as i32))); *__lp = __nv; __nv };
            }
            if (((((params_changed) != 0) && ((((*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize))) > ((*((((&raw mut (*(old)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize))))))) || ((((!((params_changed) != 0))) && ((((*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize))) < ((*((((&raw mut (*(old)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)))))))) {
                { let __lp = (update_bus) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as i32))); *__lp = __nv; __nv };
            }
            if ((((((*(kms)).perf).bw_vote_mode) == ((((1 as i32)) as u32)))) && (((get_sde_rsc_current_state((*((*((*(kms)).dev)).primary)).index)) != ((((1 as i32)) as u32))))) {
                if (((params_changed) != 0) && ((((((*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))) != ((*((((&raw mut (*(old)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize))))) || ((((*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize))) != ((*((((&raw mut (*(old)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)))))))) {
                    { let __lp = (update_bus) as *mut i32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as i32))); *__lp = __nv; __nv };
                } else {
                    if (!((params_changed) != 0)) {
                        { let __lp = (update_bus) as *mut i32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((i) as u32))))) as i32))); *__lp = __nv; __nv };
                    }
                }
            }
            if ((((((*(update_bus))) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d p=%d new_bw=%llu,old_bw=%llu new_ib=%llu old_ib=%llu\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, params_changed, (*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)), (*((((&raw mut (*(old)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)), (*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)), (*((((&raw mut (*(old)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
                (*((((&raw mut (*(old)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize));
                (*((((&raw mut (*(old)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize));
            }
        }
    }
    if ((((((((*(kms)).perf).perf_tune).mode_changed) as i32)) != 0) && (((((*(kms)).perf).perf_tune).min_core_clk) != 0)) {
        (*(new)).core_clk_rate = (((*(kms)).perf).perf_tune).min_core_clk;
    }
    if (((((((params_changed) != 0) && ((((*(new)).core_clk_rate) > ((*(old)).core_clk_rate))))) || ((((((!((params_changed) != 0))) && (((*(new)).core_clk_rate) != 0))) && ((((*(new)).core_clk_rate) < ((*(old)).core_clk_rate))))))) || (((((((*(kms)).perf).perf_tune).mode_changed) as i32)) != 0)) {
        (*(old)).core_clk_rate = (*(new)).core_clk_rate;
        (*(update_clk)) = (1 as i32);
        (((*(kms)).perf).perf_tune).mode_changed = ((0 as i32)) != 0;
    }
}

// source line 1180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_crtc_update(mut crtc: *mut drm_crtc, mut commit_state: u32) {
    let mut new: *mut sde_core_perf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf_params);
    let mut old: *mut sde_core_perf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf_params);
    let mut update_bus: i32 = 0 as i32;
    let mut update_clk: i32 = 0 as i32;
    let mut clk_rate: u64 = 0 as u64;
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut params_changed: bool = false;
    '__lbl_end: {
        update_bus = (0 as i32);
        update_clk = (0 as i32);
        clk_rate = (0 as u64);
        params_changed = ((0 as i32)) != 0;
        if (!(!(crtc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update\0".as_ptr()) as *const u8), (1193 as i32)) };
            return;
        }
        kms = _sde_crtc_get_kms(crtc);
        if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update\0".as_ptr()) as *const u8), (1199 as i32)) };
            return;
        }
        r#priv = (((*((*(kms)).dev)).dev_private) as *mut msm_drm_private);
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        sde_cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        params_changed = ((if ((((commit_state) == ((((1 as i32)) as u32)))) || (((commit_state) == ((((3 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d commit_state:%d core_clk:%llu\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), commit_state, ((*(kms)).perf).core_clk_rate);
            } else {
                (0 as i32);
            }
        }
        mutex_lock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
        if params_changed {
            memcpy((((((&raw mut (*(sde_crtc)).new_perf)) as *mut sde_core_perf_params)) as *mut core::ffi::c_void), (((((&raw mut (*(sde_cstate)).new_perf)) as *mut sde_core_perf_params)) as *const core::ffi::c_void), (88u64));
        }
        old = (((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params);
        new = (((&raw mut (*(sde_crtc)).new_perf)) as *mut sde_core_perf_params);
        if ((((commit_state) == ((((2 as i32)) as u32)))) && (((((*(sde_crtc)).handle_fence_error_bw_update) as i32)) != 0)) {
            new = (((&raw mut (*(sde_crtc)).cur_perf)) as *mut sde_core_perf_params);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_perf_crtc_update\0".as_ptr()) as *const u8), (1228 as i32), ((-1i128) as i32), (*(kms)).dev, commit_state, (((*(sde_crtc)).handle_fence_error_bw_update) as i32), (3235823343 as u32));
            (*(sde_crtc)).handle_fence_error_bw_update = ((0 as i32)) != 0;
        }
        if sde_cesta_is_enabled((((*((*((*(kms)).dev)).primary)).index) as u32)) {
            _sde_core_perf_crtc_cesta_update(kms, sde_crtc, sde_cstate, (((&raw mut (*(sde_crtc)).new_perf)) as *mut sde_core_perf_params), commit_state, ((0 as i32)) != 0);
            break '__lbl_end;
        }
        if (((((_sde_core_perf_crtc_is_power_on(crtc)) as i32)) != 0) && (((commit_state) != ((((4 as i32)) as u32))))) {
            _sde_core_perf_crtc_update_check(crtc, ((params_changed) as i32), (((&raw mut (update_bus))) as *mut i32), (((&raw mut (update_clk))) as *mut i32));
        } else {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc=%d disable\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
                } else {
                    (0 as i32);
                }
            }
            memset(((old) as *mut core::ffi::c_void), (0 as i32), (88u64));
            memset(((new) as *mut core::ffi::c_void), (0 as i32), (88u64));
            update_bus = (!((0 as i32)));
            update_clk = (1 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                if (((((update_bus) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                    _sde_core_perf_crtc_update_bus(kms, crtc, ((i) as u32));
                }
            }
        }
        if ((((((*(kms)).perf).bw_vote_mode) == ((((1 as i32)) as u32)))) && (((((((get_sde_rsc_current_state((*((*((*(kms)).dev)).primary)).index)) != ((((1 as i32)) as u32)))) && ((((params_changed) as i32)) != 0))) || (((get_sde_rsc_current_state((*((*((*(kms)).dev)).primary)).index)) == ((((1 as i32)) as u32))))))) {
            sde_rsc_client_trigger_vote((*(sde_cstate)).rsc_client, ((if (update_bus) != 0 { (1 as i32) } else { (0 as i32) })) != 0);
        }
        if (update_clk) != 0 {
            clk_rate = _sde_core_perf_get_core_clk_rate(kms);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_core_perf_crtc_update\0".as_ptr()) as *const u8), (1269 as i32), ((-1i128) as i32), (*(kms)).dev, commit_state, clk_rate, (*(old)).core_clk_rate, (*(new)).core_clk_rate, (3235823343 as u32));
            ret = sde_power_clk_set_rate((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((*(kms)).perf).clk_name, clk_rate, (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to set %s clock rate %llu\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_crtc_update\0".as_ptr()) as *const u8), (1274 as i32), ((*(kms)).perf).clk_name, clk_rate) };
                mutex_unlock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
                return;
            }
            ((*(kms)).perf).core_clk_rate = clk_rate;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"update clk rate = %lld HZ\n\0".as_ptr()) as *const u8), clk_rate);
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    trace_sde_perf_crtc_update(((*(crtc)).base).id, (*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(new)).bw_ctl)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(new)).max_per_pipe_ib)) as *mut u64)).wrapping_offset(((2 as i32)) as isize)), (((*(new)).core_clk_rate) as u32), (commit_state) != 0, ((update_bus) as u32), ((update_clk) as u32), ((params_changed) as i32));
    mutex_unlock((((&raw mut (sde_core_perf_lock))) as *mut mutex));
}

// source line 1300
unsafe extern "C" fn _sde_core_perf_threshold_high_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (((*(file)).private_data) as *mut sde_core_perf);
    let mut threshold_high: u32 = (0 as u32);
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    if (!(!(perf).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((10u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (threshold_high))) as *mut u32))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((threshold_high) < ((((12800000 as i32)) as u32))) {
        threshold_high = (((12800000 as i32)) as u32);
    }
    ((*((*(perf)).catalog)).perf).max_bw_high = threshold_high;
    return ((count) as i64);
}

// source line 1329
unsafe extern "C" fn _sde_core_perf_threshold_high_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (((*(file)).private_data) as *mut sde_core_perf);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 20] = { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(perf).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = snprintf((((&raw mut (buf))) as *mut u8), (20u64), ((b"%d\n\0".as_ptr()) as *const u8), ((*((*(perf)).catalog)).perf).max_bw_high);
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((20u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((20u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1356
unsafe extern "C" fn _sde_core_perf_mode_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (((*(file)).private_data) as *mut sde_core_perf);
    let mut cfg: *mut sde_perf_cfg = (((&raw mut (*((*(perf)).catalog)).perf)) as *mut sde_perf_cfg);
    let mut perf_mode: u32 = (0 as u32);
    let mut buf: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut ret: i32 = (0 as i32);
    if (!(!(perf).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((10u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    if (kstrtouint((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (perf_mode))) as *mut u32))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((perf_mode) >= ((((3 as i32)) as u32))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if ((perf_mode) == ((((2 as i32)) as u32))) {
        { {
}
_printk(((b"\x016[drm] fix performance mode\n\0".as_ptr()) as *const u8)) };
    } else {
        if ((perf_mode) == ((((1 as i32)) as u32))) {
            ((*(perf)).perf_tune).min_core_clk = (*(perf)).max_core_clk_rate;
            ((*(perf)).perf_tune).min_bus_vote = (((((*(cfg)).max_bw_high) as u64)).wrapping_mul((((1000 as i32)) as u64)));
            ret = sde_power_clk_set_rate((*(perf)).phandle, (*(perf)).clk_name, (*(perf)).max_core_clk_rate, (0 as u32));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to set %s clock rate %llu\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_mode_write\0".as_ptr()) as *const u8), (1395 as i32), (*(perf)).clk_name, (*(perf)).max_core_clk_rate) };
                ((*(perf)).perf_tune).min_core_clk = (0 as u64);
                ((*(perf)).perf_tune).min_bus_vote = (0 as u64);
                perf_mode = (0 as u32);
            } else {
                { {
}
_printk(((b"\x016[drm] minimum performance mode\n\0".as_ptr()) as *const u8)) };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_core_perf_mode_write\0".as_ptr()) as *const u8), (1403 as i32), ((-1i128) as i32), (*(perf)).max_core_clk_rate, ret, (3235823343 as u32));
        } else {
            if ((perf_mode) == ((0 as u32))) {
                ((*(perf)).perf_tune).min_core_clk = (0 as u64);
                ((*(perf)).perf_tune).min_bus_vote = (0 as u64);
                { {
}
_printk(((b"\x016[drm] normal performance mode\n\0".as_ptr()) as *const u8)) };
            }
        }
    }
    ((*(perf)).perf_tune).mode = perf_mode;
    ((*(perf)).perf_tune).mode_changed = ((1 as i32)) != 0;
    return ((count) as i64);
}

// source line 1416
unsafe extern "C" fn _sde_core_perf_mode_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (((*(file)).private_data) as *mut sde_core_perf);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(perf).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = snprintf((((&raw mut (buf))) as *mut u8), (128u64), ((b"mode %d min_mdp_clk %llu min_bus_vote %llu\n\0".as_ptr()) as *const u8), ((*(perf)).perf_tune).mode, ((*(perf)).perf_tune).min_core_clk, ((*(perf)).perf_tune).min_bus_vote);
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((128u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((128u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1445
unsafe extern "C" fn _sde_core_perf_mmrm_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_core_perf);
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut requested_clk: u64 = 0 as u64;
    let mut clk: *mut dss_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
    '__lbl_exit: {
        perf = (((*(file)).private_data) as *mut sde_core_perf);
        mp = (((&raw mut (*((*(perf)).phandle)).mp)) as *mut dss_module_power);
        ret = (0 as i32);
        clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
        if (((!(!(perf).is_null()))) || ((!(!(mp).is_null())))) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((count) >= ((20u64))) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
        if (kstrtoul((((((&raw mut (buf))) as *mut u8)) as *const u8), (0 as u32), (((&raw mut (requested_clk))) as *mut u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
                if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), (((*(perf)).clk_name) as *const u8))) != 0)) {
                    clk = (((((*(mp)).clk_config).wrapping_offset((i) as isize))) as *mut dss_clk);
                    break '__kf_loop_1;
                }
            }
        }
        if (!(!(clk).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Cannot find the clk %s\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_mmrm_write\0".as_ptr()) as *const u8), (1476 as i32), (*(perf)).clk_name) };
            break '__lbl_exit;
        }
        requested_clk = ((clk_round_rate((*(clk)).clk, requested_clk)) as u64);
        { {
}
_printk(((b"\x016[drm] requesting limit rate:%lu for clk:%s\n\0".as_ptr()) as *const u8), requested_clk, (((&raw mut (*(clk)).clk_name)) as *mut u8)) };
        ret = sde_power_mmrm_set_clk_limit(clk, (*(perf)).phandle, requested_clk);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed to set %s clock rate %lu\n\0".as_ptr()) as *const u8), ((b"_sde_core_perf_mmrm_write\0".as_ptr()) as *const u8), (1488 as i32), (((&raw mut (*(clk)).clk_name)) as *mut u8), requested_clk) };
        }
    } // label: exit
    return ((count) as i64);
    0 as i64
}

// source line 1494
unsafe extern "C" fn _sde_core_perf_mmrm_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut perf: *mut sde_core_perf = (((*(file)).private_data) as *mut sde_core_perf);
    let mut len: i32 = (0 as i32);
    let mut buf: [u8; 128] = { let mut __init: [u8; 128] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (!(!(perf).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = snprintf((((&raw mut (buf))) as *mut u8), (128u64), ((b"mmrm clk_limit:%llu clk:%s\n\0".as_ptr()) as *const u8), sde_power_mmrm_get_requested_clk((*(perf)).phandle, (*(perf)).clk_name), (*(perf)).clk_name);
    if ((((len) < ((0 as i32)))) || (((((len) as u64)) >= ((128u64))))) {
        return (0 as i64);
    }
    if ((((count) < ((128u64)))) || ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0)) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 1540
unsafe extern "C" fn sde_core_perf_debugfs_destroy(mut perf: *mut sde_core_perf) {
    debugfs_remove((*(perf)).debugfs_root);
    (*(perf)).debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 1546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_debugfs_init(mut perf: *mut sde_core_perf, mut parent: *mut dentry) -> i32 {
    let mut catalog: *mut sde_mdss_cfg = (*(perf)).catalog;
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    r#priv = (((*((*(perf)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid KMS reference\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_debugfs_init\0".as_ptr()) as *const u8), (1555 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    (*(perf)).debugfs_root = debugfs_create_dir(((b"core_perf\0".as_ptr()) as *const u8), parent);
    if (!(!((*(perf)).debugfs_root).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create core perf debugfs\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_debugfs_init\0".as_ptr()) as *const u8), (1563 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    debugfs_create_u64(((b"max_core_clk_rate\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).max_core_clk_rate)) as *mut u64));
    debugfs_create_u64(((b"core_clk_rate\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).core_clk_rate)) as *mut u64));
    debugfs_create_u32(((b"threshold_low\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*(catalog)).perf).max_bw_low)) as *mut u32));
    debugfs_create_file_full(((b"threshold_high\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, ((((perf) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_core_perf_threshold_high_fops))) as *const file_operations));
    debugfs_create_u32(((b"min_core_ib\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*(catalog)).perf).min_core_ib)) as *mut u32));
    debugfs_create_u32(((b"min_llcc_ib\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*(catalog)).perf).min_llcc_ib)) as *mut u32));
    debugfs_create_u32(((b"min_dram_ib\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*(catalog)).perf).min_dram_ib)) as *mut u32));
    debugfs_create_file_full(((b"perf_mode\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, ((((perf) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_core_perf_mode_fops))) as *const file_operations));
    debugfs_create_file_full(((b"mmrm_clk_cb\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, ((((perf) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_core_perf_mmrm_fops))) as *const file_operations));
    debugfs_create_u32(((b"bw_vote_mode\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).bw_vote_mode)) as *mut u32));
    debugfs_create_bool(((b"bw_vote_mode_updated\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).bw_vote_mode_updated)) as *mut bool));
    debugfs_create_u64(((b"fix_core_clk_rate\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).fix_core_clk_rate)) as *mut u64));
    debugfs_create_u64(((b"fix_core_ib_vote\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).fix_core_ib_vote)) as *mut u64));
    debugfs_create_u64(((b"fix_core_ab_vote\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).fix_core_ab_vote)) as *mut u64));
    debugfs_create_u32(((b"sys_cache_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut (*(perf)).sys_cache_enabled)) as *mut u32));
    debugfs_create_u32(((b"uidle_perf_cnt\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).debugfs_perf)) as *mut u32));
    debugfs_create_u32(((b"uidle_fal10_target_idle_time_us\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).fal10_target_idle_time)) as *mut u32));
    debugfs_create_u32(((b"uidle_fal1_target_idle_time_us\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).fal1_target_idle_time)) as *mut u32));
    debugfs_create_u32(((b"uidle_fal10_threshold_us\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).fal10_threshold)) as *mut u32));
    debugfs_create_u32(((b"uidle_fal1_max_threshold\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).fal1_max_threshold)) as *mut u32));
    debugfs_create_bool(((b"uidle_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*((*(sde_kms)).catalog)).uidle_cfg).debugfs_ctrl)) as *mut bool));
    debugfs_create_bool(((b"uidle_status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(perf)).debugfs_root, (((&raw mut ((*(sde_kms)).perf).uidle_enabled)) as *mut bool));
    return (0 as i32);
}

// source line 1627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_destroy(mut perf: *mut sde_core_perf) {
    if (!(!(perf).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_destroy\0".as_ptr()) as *const u8), (1630 as i32)) };
        return;
    }
    sde_core_perf_debugfs_destroy(perf);
    (*(perf)).max_core_clk_rate = (0 as u64);
    (*(perf)).core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    (*(perf)).clk_name = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(perf)).phandle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_handle);
    (*(perf)).catalog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    (*(perf)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
}

// source line 1643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_core_perf_init(mut perf: *mut sde_core_perf, mut dev: *mut drm_device, mut catalog: *mut sde_mdss_cfg, mut phandle: *mut sde_power_handle, mut clk_name: *mut u8) -> i32 {
    '__lbl_err: {
        if (((((((((!(!(perf).is_null()))) || ((!(!(dev).is_null()))))) || ((!(!(catalog).is_null()))))) || ((!(!(phandle).is_null()))))) || ((!(!(clk_name).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_init\0".as_ptr()) as *const u8), (1650 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(perf)).dev = dev;
        (*(perf)).catalog = catalog;
        (*(perf)).phandle = phandle;
        (*(perf)).clk_name = clk_name;
        (*(perf)).sde_rsc_available = is_sde_rsc_available((*((*(dev)).primary)).index);
        if (*(perf)).sde_rsc_available {
            (*(perf)).bw_vote_mode = (((1 as i32)) as u32);
        } else {
            (*(perf)).bw_vote_mode = (0 as u32);
        }
        (*(perf)).cesta_phandle = sde_cesta_get_phandle((((*((*(dev)).primary)).index) as u32));
        phandle = (if !((*(perf)).cesta_phandle).is_null() { (*(perf)).cesta_phandle } else { phandle });
        (*(perf)).core_clk = sde_power_clk_get_clk(phandle, clk_name);
        if (!(!((*(perf)).core_clk).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid core clk\n\0".as_ptr()) as *const u8), ((b"sde_core_perf_init\0".as_ptr()) as *const u8), (1671 as i32)) };
            break '__lbl_err;
        }
        (*(perf)).max_core_clk_rate = sde_power_clk_get_max_rate(phandle, clk_name);
        if (!(((*(perf)).max_core_clk_rate) != 0)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"optional max core clk rate, use default\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            (*(perf)).max_core_clk_rate = (((320000000 as i32)) as u64);
        }
        (*(perf)).sys_cache_enabled = (4294967295 as u32);
        return (0 as i32);
    } // label: err
    sde_core_perf_destroy(perf);
    return ((19 as i32)).wrapping_neg();
    0 as i32
}

