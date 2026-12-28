// ===========================================================================
// LAYER 1: Module Core Logic — sde_power_handle
// Source: qcom/opensource/display-drivers/msm/sde_power_handle.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t74_trace_sde_perf_update_bus"]
    fn trace_sde_perf_update_bus(bus_id: u32, ab_quota: u64, ib_quota: u64, paths: u32);
    #[link_name = "__kabi_wrap_msm_drm_c0_t74_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut data_bus_name: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"qcom,sde-data-bus\0".as_ptr()) as *const u8);
__init[1] = ((b"qcom,sde-llcc-bus\0".as_ptr()) as *const u8);
__init[2] = ((b"qcom,sde-ebi-bus\0".as_ptr()) as *const u8);
__init[3] = ((b"qcom,sde-ddr-rt\0".as_ptr()) as *const u8);
__init } };
}
use __globals::data_bus_name;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_handle_get_dbus_name(mut bus_id: u32) -> *const u8 {
    if ((bus_id) < ((((4 as i32)) as u32))) {
        return (*((((&raw mut (data_bus_name))) as *mut *const u8)).wrapping_offset((bus_id) as isize));
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 55
unsafe extern "C" fn sde_power_event_trigger_locked(mut phandle: *mut sde_power_handle, mut event_type: u32) -> i32 {
    let mut event: *mut sde_power_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_event);
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    (*(phandle)).last_event_handled = event_type;
    {
        event = { {
}
((((((((*((((&raw mut (*(phandle)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_power_event) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_power_event = { {
}
(((((((((*(event)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_power_event) }; event = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(event)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(phandle)).event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(event)).event_type) & (event_type))) != 0 {
                (((*(event)).cb_fnc).unwrap_unchecked())(event_type, (*(event)).usr);
                ret = (0 as i32);
            }
        }
    }
    return ret;
}

// source line 72
#[inline(always)]
unsafe extern "C" fn sde_power_rsc_client_init(mut phandle: *mut sde_power_handle, mut dev_idx: i32) {
    if (!((*(phandle)).rsc_client_init)) {
        (*(phandle)).rsc_client = sde_rsc_client_create(((dev_idx) as u32), ((b"sde_power_handle\0".as_ptr()) as *mut u8), (((2 as i32)) as u32), (0 as u32));
        if IS_ERR_OR_NULL((((*(phandle)).rsc_client) as *const core::ffi::c_void)) {
            (0 as i32);
            (*(phandle)).rsc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_client);
        }
        (*(phandle)).rsc_client_init = ((1 as i32)) != 0;
    }
}

// source line 87
unsafe extern "C" fn sde_power_rsc_update(mut phandle: *mut sde_power_handle, mut enable: bool) -> i32 {
    let mut rsc_state: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    rsc_state = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    if !((*(phandle)).rsc_client).is_null() {
        ret = sde_rsc_client_state_update((*(phandle)).rsc_client, rsc_state, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_cmd_config), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
    }
    return ret;
}

// source line 101
unsafe extern "C" fn sde_power_parse_dt_supply(mut pdev: *mut platform_device, mut mp: *mut dss_module_power) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_root_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut supply_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut st: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_error: {
        i = (0 as i32);
        rc = (0 as i32);
        tmp = (0 as u32);
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        supply_root_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        supply_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        if (((!(!(pdev).is_null()))) || ((!(!(mp).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input param pdev:%pK mp:%pK\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (110 as i32), pdev, mp) };
            return ((22 as i32)).wrapping_neg();
        }
        of_node = ((*(pdev)).dev).of_node;
        (*(mp)).num_vreg = (0 as u32);
        supply_root_node = of_get_child_by_name(((of_node) as *const device_node), ((b"qcom,platform-supply-entries\0".as_ptr()) as *const u8));
        if (!(!(supply_root_node).is_null())) {
            (0 as i32);
            return rc;
        }
        {
            supply_node = of_get_next_child(((supply_root_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((supply_root_node) as *const device_node), supply_node); supply_node = __v; __v }; }
                if !(((supply_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (*(mp)).num_vreg)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        if (((*(mp)).num_vreg) == ((0 as u32))) {
            (0 as i32);
            return rc;
        }
        (0 as i32);
        (*(mp)).vreg_config = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((72u64)).wrapping_mul((((*(mp)).num_vreg) as u64))), (3264 as u32))) as *mut dss_vreg);
        if (!(!((*(mp)).vreg_config).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            return rc;
        }
        {
            supply_node = of_get_next_child(((supply_root_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut device_node = of_get_next_child(((supply_root_node) as *const device_node), supply_node); supply_node = __v; __v }; }
                if !(((supply_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_2; }
                st = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                rc = of_property_read_string(((supply_node) as *const device_node), ((b"qcom,supply-name\0".as_ptr()) as *const u8), (((&raw mut (st))) as *mut *const u8));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error reading name. rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (147 as i32), rc) };
                    break '__lbl_error;
                }
                sized_strscpy((((&raw mut ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).vreg_name)) as *mut u8), st, (32 as u64));
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-min-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error reading min volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (157 as i32), rc) };
                    break '__lbl_error;
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).min_voltage = ((tmp) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-max-voltage\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error reading max volt. rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (165 as i32), rc) };
                    break '__lbl_error;
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).max_voltage = ((tmp) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-enable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error reading enable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (173 as i32), rc) };
                    break '__lbl_error;
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).enable_load = ((tmp) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-disable-load\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error reading disable load. rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_supply\0".as_ptr()) as *const u8), (181 as i32), rc) };
                    break '__lbl_error;
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).disable_load = ((tmp) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-pre-on-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    (0 as i32);
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).pre_on_sleep = (((if (!((rc) != 0)) { tmp } else { (0 as u32) })) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-pre-off-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    (0 as i32);
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).pre_off_sleep = (((if (!((rc) != 0)) { tmp } else { (0 as u32) })) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-post-on-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    (0 as i32);
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).post_on_sleep = (((if (!((rc) != 0)) { tmp } else { (0 as u32) })) as i32);
                rc = of_property_read_u32(((supply_node) as *const device_node), ((b"qcom,supply-post-off-sleep\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32));
                if (rc) != 0 {
                    (0 as i32);
                }
                ((*((*(mp)).vreg_config).wrapping_offset((i) as isize))).post_off_sleep = (((if (!((rc) != 0)) { tmp } else { (0 as u32) })) as i32);
                (0 as i32);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
                rc = (0 as i32);
            }
        }
        return rc;
    } // label: error
    if !((*(mp)).vreg_config).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(mp)).vreg_config) as *const core::ffi::c_void));
        (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
        (*(mp)).num_vreg = (0 as u32);
    }
    return rc;
    0 as i32
}

// source line 245
unsafe extern "C" fn sde_power_parse_dt_clock(mut pdev: *mut platform_device, mut mp: *mut dss_module_power) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut rc: u32 = 0 as u32;
    let mut clock_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut clock_rate: u32 = 0 as u32;
    let mut clock_mmrm: u32 = 0 as u32;
    let mut clock_max_rate: u32 = 0 as u32;
    let mut num_clk: i32 = 0 as i32;
    let mut is_mmrm_supported: bool = false;
    '__lbl_clk_err: {
        i = (0 as u32);
        rc = (0 as u32);
        clock_rate = (0 as u32);
        clock_mmrm = (0 as u32);
        clock_max_rate = (0 as u32);
        num_clk = (0 as i32);
        is_mmrm_supported = ((0 as i32)) != 0;
        if (((!(!(pdev).is_null()))) || ((!(!(mp).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input param pdev:%pK mp:%pK\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_clock\0".as_ptr()) as *const u8), (257 as i32), pdev, mp) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(mp)).num_clk = (0 as u32);
        num_clk = of_property_count_strings(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8));
        if ((num_clk) <= ((0 as i32))) {
            (0 as i32);
            break '__lbl_clk_err;
        }
        (*(mp)).num_clk = ((num_clk) as u32);
        (*(mp)).clk_config = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (((120u64)).wrapping_mul(((num_clk) as u64))), (3264 as u32))) as *mut dss_clk);
        if (!(!((*(mp)).clk_config).is_null())) {
            rc = ((((12 as i32)).wrapping_neg()) as u32);
            (*(mp)).num_clk = (0 as u32);
            break '__lbl_clk_err;
        }
        is_mmrm_supported = mmrm_client_check_scaling_supported((0 as u32), (((3 as i32)) as u32));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_clk) as u32)))) { break '__kf_loop_1; }
                of_property_read_string_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-names\0".as_ptr()) as *const u8), ((i) as i32), (((&raw mut (clock_name))) as *mut *const u8));
                sized_strscpy((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8), clock_name, (32 as u64));
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-rate\0".as_ptr()) as *const u8), i, (((&raw mut (clock_rate))) as *mut u32));
                ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).rate = ((clock_rate) as u64);
                if (!((clock_rate) != 0)) {
                    ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).r#type = (0 as u32);
                } else {
                    ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).r#type = (((1 as i32)) as u32);
                }
                clock_mmrm = (0 as u32);
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-mmrm\0".as_ptr()) as *const u8), i, (((&raw mut (clock_mmrm))) as *mut u32));
                if (((clock_mmrm) != 0) && ((((is_mmrm_supported) as i32)) != 0)) {
                    ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).r#type = (((2 as i32)) as u32);
                    (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).mmrm).clk_id = clock_mmrm;
                }
                (0 as i32);
                clock_max_rate = (0 as u32);
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"clock-max-rate\0".as_ptr()) as *const u8), i, (((&raw mut (clock_max_rate))) as *mut u32));
                ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate = ((clock_max_rate) as u64);
            }
        }
    } // label: clk_err
    return ((rc) as i32);
    0 as i32
}

// source line 318
unsafe extern "C" fn _sde_power_data_bus_set_quota(mut pdbus: *mut sde_power_data_bus_handle, mut in_ab_quota: u64, mut in_ib_quota: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut paths: u32 = 0 as u32;
    '__lbl_err: {
        rc = (0 as i32);
        i = (0 as i32);
        paths = (*(pdbus)).data_paths_cnt;
        if (((!((paths) != 0))) || (((paths) > ((((2 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: invalid data bus handle, paths %d\n\0".as_ptr()) as *const u8), ((b"_sde_power_data_bus_set_quota\0".as_ptr()) as *const u8), (326 as i32), paths) };
            return ((22 as i32)).wrapping_neg();
        }
        in_ab_quota = div_u64(in_ab_quota, paths);
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_bus_scale_req\0".as_ptr()) as *const u8), (0 as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (paths))) { break '__kf_loop_1; }
                if !((*((((&raw mut (*(pdbus)).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize))).is_null() {
                    rc = icc_set_bw((*((((&raw mut (*(pdbus)).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize)), (({ let __a: u64 = in_ab_quota; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = in_ib_quota; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
                    if (rc) != 0 {
                        break '__lbl_err;
                    }
                }
            }
        }
        ((*(pdbus)).curr_val).ab = in_ab_quota;
        ((*(pdbus)).curr_val).ib = in_ib_quota;
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_bus_scale_req\0".as_ptr()) as *const u8), (0 as i32));
        return rc;
    } // label: err
    {
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(pdbus)).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize))).is_null() {
                icc_set_bw((*((((&raw mut (*(pdbus)).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize)), (({ let __a: u64 = ((*(pdbus)).curr_val).ab; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = ((*(pdbus)).curr_val).ib; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_bus_scale_req\0".as_ptr()) as *const u8), (0 as i32));
    { {
}
_printk(((b"\x013[drm:%s:%d]: failed to set data bus vote ab=%llu ib=%llu rc=%d\n\0".as_ptr()) as *const u8), ((b"_sde_power_data_bus_set_quota\0".as_ptr()) as *const u8), (358 as i32), in_ab_quota, in_ib_quota, rc) };
    return rc;
    0 as i32
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_data_bus_set_quota(mut phandle: *mut sde_power_handle, mut bus_id: u32, mut ab_quota: u64, mut ib_quota: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut paths: u32 = 0 as u32;
    '__lbl_skip_vote: {
        rc = (0 as i32);
        if (((!(!(phandle).is_null()))) || (((bus_id) >= ((((4 as i32)) as u32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_power_data_bus_set_quota\0".as_ptr()) as *const u8), (370 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        paths = ((*((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((bus_id) as isize))).data_paths_cnt;
        if (!((paths) != 0)) {
            break '__lbl_skip_vote;
        }
        trace_sde_perf_update_bus(bus_id, ab_quota, ib_quota, paths);
        mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
        rc = _sde_power_data_bus_set_quota((((((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((bus_id) as isize))) as *mut sde_power_data_bus_handle), ab_quota, ib_quota);
        mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    } // label: skip_vote
    (0 as i32);
    return rc;
    0 as i32
}

// source line 399
unsafe extern "C" fn sde_power_icc_get(mut pdev: *mut platform_device, mut bus_name: *const u8, mut path: *mut *mut icc_path, mut count: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = of_property_match_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"interconnect-names\0".as_ptr()) as *const u8), bus_name);
        if ((rc) < ((0 as i32))) {
            break '__lbl_end;
        }
        (*(path)) = of_icc_get((((&raw mut (*(pdev)).dev)) as *mut device), bus_name);
        if IS_ERR_OR_NULL((((*(path))) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err((((*(path))) as *const core::ffi::c_void))) as i32);
            { {
}
_printk(((b"\x013[drm:%s:%d]: bus %s parsing failed, rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_power_icc_get\0".as_ptr()) as *const u8), (412 as i32), bus_name, rc) };
            (*(path)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
            return rc;
        }
        if !(count).is_null() {
            { let __lp = (count) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } // label: end
    (0 as i32);
    return (0 as i32);
    0 as i32
}

// source line 427
unsafe extern "C" fn sde_power_reg_bus_parse(mut pdev: *mut platform_device, mut reg_bus: *mut sde_power_reg_bus_handle) -> i32 {
    let mut bus_name: *const u8 = ((b"qcom,sde-reg-bus\0".as_ptr()) as *const u8);
    let mut vec_arr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut rc: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut vec_idx: i32 = (0 as i32);
    let mut paths: u32 = (0 as u32);
    rc = sde_power_icc_get(pdev, bus_name, (((&raw mut (*(reg_bus)).reg_bus_hdl)) as *mut *mut icc_path), (((&raw mut (paths))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    if (!((paths) != 0)) {
        (0 as i32);
        return (0 as i32);
    }
    vec_arr = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-reg-bus,vectors-KBps\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut i32))) as *const u32);
    if (!(!(vec_arr).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: %s scale table property not found\n\0".as_ptr()) as *const u8), ((b"sde_power_reg_bus_parse\0".as_ptr()) as *const u8), (448 as i32), bus_name) };
        return ((22 as i32)).wrapping_neg();
    }
    if (({ let __a: u64 = ((len) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) != ((((8 as i32)) as u64))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: wrong size for %s vector table\n\0".as_ptr()) as *const u8), ((b"sde_power_reg_bus_parse\0".as_ptr()) as *const u8), (453 as i32), bus_name) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(reg_bus)).scale_table)) as *mut sde_power_bus_scaling_data)).wrapping_offset((i) as isize))).ab = ((((__fswab32((*(vec_arr).wrapping_offset(({ let __old = vec_idx; let __nv = (__old).wrapping_add(1); vec_idx = __nv; __old }) as isize)))) as u64)).wrapping_mul((1000 as u64)));
            ((*((((&raw mut (*(reg_bus)).scale_table)) as *mut sde_power_bus_scaling_data)).wrapping_offset((i) as isize))).ib = ((((__fswab32((*(vec_arr).wrapping_offset(({ let __old = vec_idx; let __nv = (__old).wrapping_add(1); vec_idx = __nv; __old }) as isize)))) as u64)).wrapping_mul((1000 as u64)));
        }
    }
    return rc;
}

// source line 467
unsafe extern "C" fn sde_power_mnoc_bus_parse(mut pdev: *mut platform_device, mut pdbus: *mut sde_power_data_bus_handle, mut name: *const u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut bus_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            snprintf((((&raw mut (bus_name))) as *mut u8), (32u64), ((b"%s%d\0".as_ptr()) as *const u8), name, i);
            rc = sde_power_icc_get(pdev, (((((&raw mut (bus_name))) as *mut u8)) as *const u8), (((((((&raw mut (*(pdbus)).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((i) as isize))) as *mut *mut icc_path), (((&raw mut (*(pdbus)).data_paths_cnt)) as *mut u32));
            if (rc) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if (!(((*(pdbus)).data_paths_cnt) != 0)) {
        { {
}
_printk(((b"\x016[drm:%s:%d]: mnoc interconnect path(s) not defined, rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_power_mnoc_bus_parse\0".as_ptr()) as *const u8), (483 as i32), rc) };
    } else {
        if (rc) != 0 {
            { {
}
_printk(((b"\x016[drm:%s:%d]: ignoring error %d for non-primary data path\n\0".as_ptr()) as *const u8), ((b"sde_power_mnoc_bus_parse\0".as_ptr()) as *const u8), (485 as i32), rc) };
            rc = (0 as i32);
        }
    }
    return rc;
}

// source line 492
unsafe extern "C" fn sde_power_bus_parse(mut pdev: *mut platform_device, mut phandle: *mut sde_power_handle) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ib_quota_count: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut active_only: bool = ((0 as i32)) != 0;
    let mut pdbus: *mut sde_power_data_bus_handle = (((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle);
    let mut ib_quota: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    ib_quota_count = of_property_count_u32_elems(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-ib-bw-vote\0".as_ptr()) as *const u8));
    if ((ib_quota_count) > ((0 as i32))) {
        if ((ib_quota_count) != ((4 as i32))) {
            (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (ib_quota_count))) { break '__kf_loop_1; }
                of_property_read_u32_index(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-ib-bw-vote\0".as_ptr()) as *const u8), ((i) as u32), (((((((&raw mut (ib_quota))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
                (*((((&raw mut (*(phandle)).ib_quota)) as *mut u64)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (ib_quota))) as *mut u32)).wrapping_offset((i) as isize))).wrapping_mul((((1000 as i32)) as u32)))) as u64);
            }
        }
    }
    rc = sde_power_reg_bus_parse(pdev, (((&raw mut (*(phandle)).reg_bus_handle)) as *mut sde_power_reg_bus_handle));
    if (rc) != 0 {
        return rc;
    }
    if !(of_find_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,msm-bus,active-only\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))).is_null() {
        active_only = ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_2; }
            if ((i) == ((0 as i32))) {
                rc = sde_power_mnoc_bus_parse(pdev, ((((pdbus).wrapping_offset((i) as isize))) as *mut sde_power_data_bus_handle), (*((((&raw mut (data_bus_name))) as *mut *const u8)).wrapping_offset((i) as isize)));
            } else {
                rc = sde_power_icc_get(pdev, (*((((&raw mut (data_bus_name))) as *mut *const u8)).wrapping_offset((i) as isize)), (((((((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut icc_path), (((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_paths_cnt)) as *mut u32));
            }
            if (rc) != 0 {
                break '__kf_loop_2;
            }
            if active_only {
                ((*(pdbus).wrapping_offset((i) as isize))).bus_active_only = ((1 as i32)) != 0;
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
                        if !(((((j) as u32)) < (((*(pdbus).wrapping_offset((i) as isize))).data_paths_cnt))) { break '__kf_loop_3; }
                        icc_set_tag((*((((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((j) as isize)), (((3 as i32)) as u32));
                    }
                }
            }
            (0 as i32);
        }
    }
    return rc;
}

// source line 549
unsafe extern "C" fn sde_power_bus_unregister(mut phandle: *mut sde_power_handle) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut reg_bus: *mut sde_power_reg_bus_handle = (((&raw mut (*(phandle)).reg_bus_handle)) as *mut sde_power_reg_bus_handle);
    let mut pdbus: *mut sde_power_data_bus_handle = (((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle);
    icc_put((*(reg_bus)).reg_bus_hdl);
    (*(reg_bus)).reg_bus_hdl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    {
        i = (3 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*(pdbus).wrapping_offset((i) as isize))).data_paths_cnt))) { break '__kf_loop_2; }
                    if !((*((((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((j) as isize))).is_null() {
                        icc_put((*((((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((j) as isize)));
                        (*((((&raw mut ((*(pdbus).wrapping_offset((i) as isize))).data_bus_hdl)) as *mut *mut icc_path)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
                    }
                }
            }
        }
    }
}

// source line 569
unsafe extern "C" fn sde_power_reg_bus_update(mut reg_bus: *mut sde_power_reg_bus_handle, mut usecase_ndx: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ab_quota: u64 = 0 as u64;
    let mut ib_quota: u64 = 0 as u64;
    ab_quota = ((*((((&raw mut (*(reg_bus)).scale_table)) as *mut sde_power_bus_scaling_data)).wrapping_offset((usecase_ndx) as isize))).ab;
    ib_quota = ((*((((&raw mut (*(reg_bus)).scale_table)) as *mut sde_power_bus_scaling_data)).wrapping_offset((usecase_ndx) as isize))).ib;
    if !((*(reg_bus)).reg_bus_hdl).is_null() {
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_bus_scale_req\0".as_ptr()) as *const u8), (0 as i32));
        rc = icc_set_bw((*(reg_bus)).reg_bus_hdl, (({ let __a: u64 = ab_quota; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32), (({ let __a: u64 = ib_quota; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"msm_bus_scale_req\0".as_ptr()) as *const u8), (0 as i32));
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d]: failed to set reg bus vote to index %d, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_reg_bus_update\0".as_ptr()) as *const u8), (587 as i32), usecase_ndx, rc) };
    } else {
        (*(reg_bus)).curr_idx = usecase_ndx;
        (0 as i32);
    }
    return rc;
}

// source line 597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_mmrm_set_clk_limit(mut clk: *mut dss_clk, mut phandle: *mut sde_power_handle, mut requested_clk: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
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
                ((*(clk)).mmrm).mmrm_requested_clk = requested_clk;
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_mmrm_set_clk_limit\0".as_ptr()) as *const u8), (605 as i32), (4 as i32), (4369 as i32), ((*(clk)).mmrm).mmrm_requested_clk, (3235823343 as u32));
                ret = sde_power_event_trigger_locked(phandle, (((16 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error cannot process mmrm cb\n\0".as_ptr()) as *const u8), ((b"sde_power_mmrm_set_clk_limit\0".as_ptr()) as *const u8), (610 as i32)) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_mmrm_set_clk_limit\0".as_ptr()) as *const u8), (615 as i32), (4 as i32), (13107 as i32), ((*(clk)).mmrm).mmrm_requested_clk, (3235823343 as u32));
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((2000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = ((((*(clk)).mmrm).mmrm_requested_clk) == ((0 as u64)));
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
__ret__1 = ((msecs_to_jiffies((((2000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut ((*(clk)).mmrm).mmrm_cb_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = ((((*(clk)).mmrm).mmrm_requested_clk) == ((0 as u64)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = ((((*(clk)).mmrm).mmrm_requested_clk) == ((0 as u64)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut ((*(clk)).mmrm).mmrm_cb_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                if (!((ret) != 0)) {
                    ret = ((1 as i32)).wrapping_neg();
                    ((*(clk)).mmrm).mmrm_requested_clk = (0 as u64);
                    { {
}
_printk(((b"\x013[drm:%s:%d]: error cannot process mmrm cb clk request\n\0".as_ptr()) as *const u8), ((b"sde_power_mmrm_set_clk_limit\0".as_ptr()) as *const u8), (625 as i32)) };
                } else {
                    ret = (0 as i32);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_mmrm_set_clk_limit\0".as_ptr()) as *const u8), (631 as i32), ((-1i128) as i32), (8738 as i32), ret, (3235823343 as u32));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 635
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_mmrm_callback(mut notifier_data: *mut mmrm_client_notifier_data) -> i32 {
    let mut mmrm_cb_data: *mut dss_clk_mmrm_cb = (((*(notifier_data)).pvt_data) as *mut dss_clk_mmrm_cb);
    let mut phandle: *mut sde_power_handle = (((*(mmrm_cb_data)).phandle) as *mut sde_power_handle);
    let mut clk: *mut dss_clk = (*(mmrm_cb_data)).clk;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if (((*(notifier_data)).cb_type) == ((((1 as i32)) as u32))) {
        let mut requested_clk: u64 = (((*(notifier_data)).cb_data).val_chng).new_val;
        ret = sde_power_mmrm_set_clk_limit(clk, phandle, requested_clk);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d]: mmrm callback error reducing clk:%lu ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_power_mmrm_callback\0".as_ptr()) as *const u8), (652 as i32), requested_clk, ret) };
        }
    }
    return ret;
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_mmrm_get_requested_clk(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8) -> u64 {
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut rate: u64 = ((((22 as i32)).wrapping_neg()) as u64);
    let mut i: i32 = 0 as i32;
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_mmrm_get_requested_clk\0".as_ptr()) as *const u8), (666 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clock_name) as *const u8))) != 0)) {
                rate = (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).mmrm).mmrm_requested_clk;
                break '__kf_loop_1;
            }
        }
    }
    return rate;
}

// source line 681
unsafe extern "C" fn _set_power_vote(mut state: bool) -> i32 {
    return synx_enable_resources((((1216 as i32)) as u32), (((1 as i32)) as u32), state);
}

// source line 691
unsafe extern "C" fn sde_power_parse_dt_hwfence_soccp(mut pdev: *mut platform_device, mut phandle: *mut sde_power_handle) -> i32 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: u32 = 0 as u32;
    let mut hw_fence_rev: u32 = 0 as u32;
    let mut soccp_ph: u32 = 0 as u32;
    if (((!(!(pdev).is_null()))) || ((!(!(phandle).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input param pdev:%pK phandle:%pK\n\0".as_ptr()) as *const u8), ((b"sde_power_parse_dt_hwfence_soccp\0".as_ptr()) as *const u8), (698 as i32), pdev, phandle) };
        return ((22 as i32)).wrapping_neg();
    }
    of_node = ((*(pdev)).dev).of_node;
    rc = ((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,hw-fence-sw-version\0".as_ptr()) as *const u8), (((&raw mut (hw_fence_rev))) as *mut u32))) as u32);
    if (((rc) != 0) || ((!((hw_fence_rev) != 0)))) {
        return (0 as i32);
    }
    rc = ((of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,sde-soccp-controller\0".as_ptr()) as *const u8), (((&raw mut (soccp_ph))) as *mut u32))) as u32);
    if (((rc) != 0) || ((!((soccp_ph) != 0)))) {
        return (0 as i32);
    }
    (*(phandle)).hw_fence_enable = ((1 as i32)) != 0;
    return ((rc) as i32);
}

// source line 716
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_resource_init(mut pdev: *mut platform_device, mut phandle: *mut sde_power_handle) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        '__lbl_parse_vreg_err: {
            '__lbl_vreg_err: {
                '__lbl_clkget_err: {
                    '__lbl_clkmmrm_err: {
                        '__lbl_clkset_err: {
                            '__lbl_bus_err: {
                                rc = (0 as i32);
                                if (((!(!(phandle).is_null()))) || ((!(!(pdev).is_null())))) {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input param\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (723 as i32)) };
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_end;
                                }
                                mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
                                (*(phandle)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                                INIT_LIST_HEAD((((&raw mut (*(phandle)).event_list)) as *mut list_head));
                                {
                                    __mutex_init((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex), ((b"&phandle->phandle_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                }
                                rc = sde_power_parse_dt_clock(pdev, mp);
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: device clock parsing failed\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (737 as i32)) };
                                    break '__lbl_end;
                                }
                                rc = sde_power_parse_dt_supply(pdev, mp);
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: device vreg supply parsing failed\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (743 as i32)) };
                                    break '__lbl_parse_vreg_err;
                                }
                                rc = msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), (*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), (1 as i32));
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: get config failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (750 as i32), rc) };
                                    break '__lbl_vreg_err;
                                }
                                rc = msm_dss_get_clk((((&raw mut (*(pdev)).dev)) as *mut device), (*(mp)).clk_config, (((*(mp)).num_clk) as i32));
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: clock get failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (756 as i32), rc) };
                                    break '__lbl_clkget_err;
                                }
                                rc = msm_dss_mmrm_register((((&raw mut (*(pdev)).dev)) as *mut device), mp, Some(sde_power_mmrm_callback), ((phandle) as *mut core::ffi::c_void), (((&raw mut (*(phandle)).mmrm_enable)) as *mut bool));
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: mmrm register failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (764 as i32), rc) };
                                    break '__lbl_clkmmrm_err;
                                }
                                rc = msm_dss_clk_set_rate((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: clock set rate failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (770 as i32), rc) };
                                    break '__lbl_clkset_err;
                                }
                                rc = sde_power_bus_parse(pdev, phandle);
                                if (rc) != 0 {
                                    { {
}
_printk(((b"\x013[drm:%s:%d]: bus parse failed rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_init\0".as_ptr()) as *const u8), (776 as i32), rc) };
                                    break '__lbl_bus_err;
                                }
                                rc = sde_power_parse_dt_hwfence_soccp(pdev, phandle);
                                if (rc) != 0 {
                                    (0 as i32);
                                    rc = (0 as i32);
                                }
                                (*(phandle)).rsc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_client);
                                (*(phandle)).rsc_client_init = ((0 as i32)) != 0;
                                return rc;
                            } // label: bus_err
                            sde_power_bus_unregister(phandle);
                        } // label: clkset_err
                        msm_dss_mmrm_deregister((((&raw mut (*(pdev)).dev)) as *mut device), mp);
                    } // label: clkmmrm_err
                    msm_dss_put_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
                } // label: clkget_err
                msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), (*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), (0 as i32));
            } // label: vreg_err
            if !((*(mp)).vreg_config).is_null() {
                devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(mp)).vreg_config) as *const core::ffi::c_void));
                (*(mp)).vreg_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_vreg);
            }
            (*(mp)).num_vreg = (0 as u32);
        } // label: parse_vreg_err
        if !((*(mp)).clk_config).is_null() {
            devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(mp)).clk_config) as *const core::ffi::c_void));
            (*(mp)).clk_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_clk);
        }
        (*(mp)).num_clk = (0 as u32);
    } // label: end
    return rc;
    0 as i32
}

// source line 815
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_resource_deinit(mut pdev: *mut platform_device, mut phandle: *mut sde_power_handle) {
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut curr_event: *mut sde_power_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_event);
    let mut next_event: *mut sde_power_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_event);
    if (((!(!(phandle).is_null()))) || ((!(!(pdev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input param\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_deinit\0".as_ptr()) as *const u8), (822 as i32)) };
        return;
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    {
        { { let __v: *mut sde_power_event = { {
}
((((((((*((((&raw mut (*(phandle)).event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_power_event) }; curr_event = __v; __v }; { let __v: *mut sde_power_event = { {
}
(((((((((*(curr_event)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_power_event) }; next_event = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_power_event = next_event; curr_event = __v; __v }; { let __v: *mut sde_power_event = { {
}
(((((((((*(next_event)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((152 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_power_event) }; next_event = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr_event)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(phandle)).event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x013[drm:%s:%d]: event:%d, client:%s still registered\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_deinit\0".as_ptr()) as *const u8), (832 as i32), (*(curr_event)).event_type, (((&raw mut (*(curr_event)).client_name)) as *mut u8)) };
            (*(curr_event)).active = ((0 as i32)) != 0;
            list_del((((&raw mut (*(curr_event)).list)) as *mut list_head));
        }
    }
    mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    sde_power_bus_unregister(phandle);
    msm_dss_mmrm_deregister((((&raw mut (*(pdev)).dev)) as *mut device), mp);
    msm_dss_put_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32));
    msm_dss_get_vreg((((&raw mut (*(pdev)).dev)) as *mut device), (*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), (0 as i32));
    if !((*(mp)).clk_config).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(mp)).clk_config) as *const core::ffi::c_void));
    }
    if !((*(mp)).vreg_config).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), (((*(mp)).vreg_config) as *const core::ffi::c_void));
    }
    (*(mp)).num_vreg = (0 as u32);
    (*(mp)).num_clk = (0 as u32);
    if !((*(phandle)).rsc_client).is_null() {
        sde_rsc_client_destroy((*(phandle)).rsc_client);
    }
}

// source line 859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_mmrm_reserve(mut phandle: *mut sde_power_handle) {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    let mut rate: u64 = ((*(phandle)).mmrm_reserve).clk_rate;
    if (!((*(phandle)).mmrm_enable)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), (((((&raw mut ((*(phandle)).mmrm_reserve).clk_name)) as *mut u8)) as *const u8))) != 0)) {
                if (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate) != 0 {
                    rate = { let mut __UNIQUE_ID_x__698: u64 = rate;
let mut __UNIQUE_ID_y__699: u64 = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__698) < (__UNIQUE_ID_y__699)) { __UNIQUE_ID_x__698 } else { __UNIQUE_ID_y__699 }) };
                }
                ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).rate = rate;
                (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).mmrm).flags = (((1 as i32)) as u32);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_clk_set_rate\0".as_ptr()) as *const u8), (0 as i32));
                msm_dss_single_clk_set_rate((((((*(mp)).clk_config).wrapping_offset((i) as isize))) as *mut dss_clk));
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_clk_set_rate\0".as_ptr()) as *const u8), (0 as i32));
                break '__kf_loop_1;
            }
        }
    }
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_scale_reg_bus(mut phandle: *mut sde_power_handle, mut usecase_ndx: u32, mut skip_lock: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(((*(phandle)).reg_bus_handle).reg_bus_hdl).is_null())) {
        return (0 as i32);
    }
    if (!(skip_lock)) {
        mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    }
    (0 as i32);
    rc = sde_power_reg_bus_update((((&raw mut (*(phandle)).reg_bus_handle)) as *mut sde_power_reg_bus_handle), usecase_ndx);
    if (!(skip_lock)) {
        mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    }
    return rc;
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_resource_enable(mut phandle: *mut sde_power_handle, mut enable: bool, mut dev_idx: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    '__lbl_bus_err: {
        '__lbl_cesta_err: {
            '__lbl_reg_bus_hdl_err: {
                '__lbl_rsc_err: {
                    '__lbl_clk_err: {
                        rc = (0 as i32);
                        i = (0 as i32);
                        if (!(!(phandle).is_null())) {
                            { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input argument\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (914 as i32)) };
                            return ((22 as i32)).wrapping_neg();
                        }
                        mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
                        mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
                        (0 as i32);
                        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (0 as i32));
                        sde_power_rsc_client_init(phandle, dev_idx);
                        if enable {
                            sde_power_event_trigger_locked(phandle, (((4 as i32)) as u32));
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                                    if ((((*((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))).data_paths_cnt) > ((0 as u32))) {
                                        rc = _sde_power_data_bus_set_quota((((((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))) as *mut sde_power_data_bus_handle), (0 as u64), (*((((&raw mut (*(phandle)).ib_quota)) as *mut u64)).wrapping_offset((i) as isize)));
                                        if (rc) != 0 {
                                            { {
}
_printk(((b"\x013[drm:%s:%d]: failed to set data bus vote id=%d rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (941 as i32), i, rc) };
                                            break '__lbl_bus_err;
                                        }
                                    }
                                }
                            }
                            rc = msm_dss_enable_vreg((*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), ((enable) as i32));
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013[drm:%s:%d]: failed to enable vregs rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (950 as i32), rc) };
                                break '__lbl_bus_err;
                            }
                            rc = sde_cesta_resource_enable((0 as u32));
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013[drm:%s:%d]: failed to enable sde cesta\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (956 as i32)) };
                                break '__lbl_cesta_err;
                            }
                            rc = sde_power_scale_reg_bus(phandle, (((1 as i32)) as u32), ((1 as i32)) != 0);
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013[drm:%s:%d]: failed to set reg bus vote rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (962 as i32), rc) };
                                break '__lbl_reg_bus_hdl_err;
                            }
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (966 as i32), (4 as i32), ((enable) as i32), (13107 as i32), (3235823343 as u32));
                            rc = sde_power_rsc_update(phandle, ((1 as i32)) != 0);
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013[drm:%s:%d]: failed to update rsc\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (969 as i32)) };
                                break '__lbl_rsc_err;
                            }
                            rc = msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), ((enable) as i32));
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013[drm:%s:%d]: clock enable failed rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (975 as i32), rc) };
                                break '__lbl_clk_err;
                            }
                            if (*(phandle)).hw_fence_enable {
                                rc = _set_power_vote(enable);
                                if (rc) != 0 {
                                    (0 as i32);
                                    (*(phandle)).hw_fence_enable = ((0 as i32)) != 0;
                                    rc = (0 as i32);
                                }
                            }
                            sde_power_event_trigger_locked(phandle, (((8 as i32)) as u32));
                        } else {
                            sde_power_event_trigger_locked(phandle, (((1 as i32)) as u32));
                            if (*(phandle)).hw_fence_enable {
                                rc = _set_power_vote(enable);
                                if (rc) != 0 {
                                    (0 as i32);
                                    rc = (0 as i32);
                                }
                            }
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (1005 as i32), (4 as i32), ((enable) as i32), (17476 as i32), (3235823343 as u32));
                            sde_power_rsc_update(phandle, ((0 as i32)) != 0);
                            sde_power_mmrm_reserve(phandle);
                            msm_dss_enable_clk((*(mp)).clk_config, (((*(mp)).num_clk) as i32), ((enable) as i32));
                            sde_power_scale_reg_bus(phandle, (0 as u32), ((1 as i32)) != 0);
                            sde_cesta_resource_disable((0 as u32));
                            msm_dss_enable_vreg((*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), ((enable) as i32));
                            {
                                i = (3 as i32);
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                                    if ((((*((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))).data_paths_cnt) > ((0 as u32))) {
                                        _sde_power_data_bus_set_quota((((((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))) as *mut sde_power_data_bus_handle), (0 as u64), (0 as u64));
                                    }
                                }
                            }
                            sde_power_event_trigger_locked(phandle, (((2 as i32)) as u32));
                        }
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (1029 as i32), (4 as i32), ((enable) as i32), (8738 as i32), (3235823343 as u32));
                        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (0 as i32));
                        mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
                        return rc;
                    } // label: clk_err
                    sde_power_rsc_update(phandle, ((0 as i32)) != 0);
                } // label: rsc_err
                sde_power_scale_reg_bus(phandle, (0 as u32), ((1 as i32)) != 0);
            } // label: reg_bus_hdl_err
            sde_cesta_resource_disable((0 as u32));
        } // label: cesta_err
        msm_dss_enable_vreg((*(mp)).vreg_config, (((*(mp)).num_vreg) as i32), (0 as i32));
    } // label: bus_err
    {
        { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((((i) >= ((0 as i32)))) && (((((*((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))).data_paths_cnt) > ((0 as u32)))))) { break '__kf_loop_3; }
            _sde_power_data_bus_set_quota((((((((&raw mut (*(phandle)).data_bus_handle)) as *mut sde_power_data_bus_handle)).wrapping_offset((i) as isize))) as *mut sde_power_data_bus_handle), (0 as u64), (0 as u64));
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_power_resource_enable\0".as_ptr()) as *const u8), (0 as i32));
    mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1054
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_clk_reserve_rate(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8, mut rate: u64) -> i32 {
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_clk_reserve_rate\0".as_ptr()) as *const u8), (1057 as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!((*(phandle)).mmrm_enable)) {
            (0 as i32);
            return (0 as i32);
        }
    }
    mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    ((*(phandle)).mmrm_reserve).clk_rate = rate;
    sized_strscpy((((&raw mut ((*(phandle)).mmrm_reserve).clk_name)) as *mut u8), ((clock_name) as *const u8), (32 as u64));
    mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_clk_set_rate(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8, mut rate: u64, mut flags: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_clk_set_rate\0".as_ptr()) as *const u8), (1080 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((flags) != 0) && ((!((*(phandle)).mmrm_enable)))) {
        (0 as i32);
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    if ((((((*(phandle)).last_event_handled) & ((((2 as i32)) as u32)))) != 0) && ((!((flags) != 0)))) {
        (0 as i32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_clk_set_rate\0".as_ptr()) as *const u8), (1098 as i32), ((-1i128) as i32), (*(phandle)).last_event_handled, (60333 as i32), (3235823343 as u32));
        mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clock_name) as *const u8))) != 0)) {
                if (((((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate) != 0) && (((rate) > (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate)))) {
                    rate = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate;
                }
                ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).rate = rate;
                (((*((*(mp)).clk_config).wrapping_offset((i) as isize))).mmrm).flags = flags;
                (0 as i32);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_clk_set_rate\0".as_ptr()) as *const u8), (0 as i32));
                rc = msm_dss_single_clk_set_rate((((((*(mp)).clk_config).wrapping_offset((i) as isize))) as *mut dss_clk));
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_clk_set_rate\0".as_ptr()) as *const u8), (0 as i32));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    return rc;
}

// source line 1127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_clk_get_rate(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8) -> u64 {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut rate: u64 = ((((22 as i32)).wrapping_neg()) as u64);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_clk_get_rate\0".as_ptr()) as *const u8), (1134 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clock_name) as *const u8))) != 0)) {
                rate = clk_get_rate(((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk);
                break '__kf_loop_1;
            }
        }
    }
    return rate;
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_clk_get_max_rate(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8) -> u64 {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut rate: u64 = (0 as u64);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_clk_get_max_rate\0".as_ptr()) as *const u8), (1157 as i32)) };
        return (0 as u64);
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clock_name) as *const u8))) != 0)) {
                rate = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).max_rate;
                break '__kf_loop_1;
            }
        }
    }
    return rate;
}

// source line 1172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_clk_get_clk(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8) -> *mut clk {
    let mut i: i32 = 0 as i32;
    let mut mp: *mut dss_module_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_module_power);
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_clk_get_clk\0".as_ptr()) as *const u8), (1180 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    }
    mp = (((&raw mut (*(phandle)).mp)) as *mut dss_module_power);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(mp)).num_clk))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk_name)) as *mut u8)) as *const u8), ((clock_name) as *const u8))) != 0)) {
                clk = ((*((*(mp)).clk_config).wrapping_offset((i) as isize))).clk;
                break '__kf_loop_1;
            }
        }
    }
    return clk;
}

// source line 1195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_set_clk_retention(mut phandle: *mut sde_power_handle, mut clock_name: *mut u8, mut enable: bool) {
    let mut clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid input power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_set_clk_retention\0".as_ptr()) as *const u8), (1201 as i32)) };
        return;
    }
    if (!(!(clock_name).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid clock\n\0".as_ptr()) as *const u8), ((b"sde_power_set_clk_retention\0".as_ptr()) as *const u8), (1206 as i32)) };
        return;
    }
    clk = sde_power_clk_get_clk(phandle, clock_name);
    if (!(!(clk).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid clock handle\n\0".as_ptr()) as *const u8), ((b"sde_power_set_clk_retention\0".as_ptr()) as *const u8), (1212 as i32)) };
        return;
    }
    qcom_clk_set_flags(clk, (((if (((enable) as i32)) != 0 { (2 as i32) } else { (3 as i32) })) as u64));
}

// source line 1219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_handle_register_event(mut phandle: *mut sde_power_handle, mut event_type: u32, mut cb_fnc: Option<unsafe extern "C" fn(u32, *mut core::ffi::c_void)>, mut usr: *mut core::ffi::c_void, mut client_name: *mut u8) -> *mut sde_power_event {
    let mut event: *mut sde_power_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_event);
    if (!(!(phandle).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid power handle\n\0".as_ptr()) as *const u8), ((b"sde_power_handle_register_event\0".as_ptr()) as *const u8), (1227 as i32)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_power_event);
    } else {
        if (((!((cb_fnc).is_some()))) || ((!((event_type) != 0)))) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: no callback fnc or event type\n\0".as_ptr()) as *const u8), ((b"sde_power_handle_register_event\0".as_ptr()) as *const u8), (1230 as i32)) };
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_power_event);
        }
    }
    event = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((176u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_power_event);
    if (!(!(event).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_power_event);
    }
    (*(event)).event_type = event_type;
    (*(event)).cb_fnc = cb_fnc;
    (*(event)).usr = usr;
    sized_strscpy((((&raw mut (*(event)).client_name)) as *mut u8), ((client_name) as *const u8), (((128 as i32)) as u64));
    (*(event)).active = ((1 as i32)) != 0;
    mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    list_add((((&raw mut (*(event)).list)) as *mut list_head), (((&raw mut (*(phandle)).event_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
    return event;
}

// source line 1251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_handle_unregister_event(mut phandle: *mut sde_power_handle, mut event: *mut sde_power_event) {
    if (((!(!(phandle).is_null()))) || ((!(!(event).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid phandle or event\n\0".as_ptr()) as *const u8), ((b"sde_power_handle_unregister_event\0".as_ptr()) as *const u8), (1256 as i32)) };
    } else {
        if (!((*(event)).active)) {
            { {
}
_printk(((b"\x013[drm:%s:%d]: power handle deinit already done\n\0".as_ptr()) as *const u8), ((b"sde_power_handle_unregister_event\0".as_ptr()) as *const u8), (1258 as i32)) };
            kfree(((event) as *const core::ffi::c_void));
        } else {
            mutex_lock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
            list_del_init((((&raw mut (*(event)).list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(phandle)).phandle_lock)) as *mut mutex));
            kfree(((event) as *const core::ffi::c_void));
        }
    }
}

// source line 1268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_power_wakelock_ctrl(mut phandle: *mut sde_power_handle, mut enable: bool) -> i32 {
    if (((!(!(phandle).is_null()))) || ((!(!((*(phandle)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: invalid phandle or device\0".as_ptr()) as *const u8), ((b"sde_power_wakelock_ctrl\0".as_ptr()) as *const u8), (1271 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(dev_pm_info::__bf_get_can_wakeup((((&raw mut (*((*(phandle)).dev)).power)) as *const dev_pm_info))))) || ((!(!(((*((*(phandle)).dev)).power).wakeup).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d]: device cannot wakeup\0".as_ptr()) as *const u8), ((b"sde_power_wakelock_ctrl\0".as_ptr()) as *const u8), (1276 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((enable) as i32)) != 0) && (((atomic_inc_return((((&raw mut (*(phandle)).wakelock_count)) as *mut atomic_t))) == ((1 as i32))))) {
        pm_stay_awake((*(phandle)).dev);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_wakelock_ctrl\0".as_ptr()) as *const u8), (1282 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
    } else {
        if (((!(enable))) && (((atomic_dec_return((((&raw mut (*(phandle)).wakelock_count)) as *mut atomic_t))) == ((0 as i32))))) {
            pm_relax((*(phandle)).dev);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_power_wakelock_ctrl\0".as_ptr()) as *const u8), (1286 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
        }
    }
    return (0 as i32);
}

