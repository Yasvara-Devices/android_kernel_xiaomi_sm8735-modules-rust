// ===========================================================================
// LAYER 1: Module Core Logic — resources
// Source: qcom/opensource/video-driver/driver/vidc/src/resources.c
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
    pub static res_ops: msm_vidc_resources_ops = unsafe { { let mut __init: msm_vidc_resources_ops = core::mem::zeroed();
__init.init = Some(__init_resources);
__init.reset_bridge = Some(__reset_ahb2axi_bridge);
__init.reset_control_acquire = Some(__reset_control_acquire_name);
__init.reset_control_release = Some(__reset_control_release_name);
__init.reset_control_assert = Some(__reset_control_assert_name);
__init.reset_control_deassert = Some(__reset_control_deassert_name);
__init.gdsc_init = Some(__init_power_domains);
__init.gdsc_on = Some(__enable_power_domains);
__init.gdsc_off = Some(__disable_power_domains);
__init.gdsc_hw_ctrl = Some(__hand_off_power_domains);
__init.gdsc_sw_ctrl = Some(__acquire_power_domains);
__init.llcc = Some(llcc_enable);
__init.set_bw = Some(set_bw);
__init.set_clks = Some(__set_clocks);
__init.clk_enable = Some(__prepare_enable_clock);
__init.clk_disable = Some(__disable_unprepare_clock);
__init.clk_print_residency_stats = Some(__print_clock_residency_stats);
__init.clk_reset_residency_stats = Some(__reset_clock_residency_stats);
__init.clk_update_residency_stats = Some(__update_residency_stats);
__init } };
}
use __globals::res_ops;

// source line 42
#[inline(always)]
unsafe extern "C" fn cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    return (((((*(((b) as *mut freq_table))).freq).wrapping_sub((*(((a) as *mut freq_table))).freq))) as i32);
}

// source line 49
unsafe extern "C" fn __fatal_error(mut fatal: bool) {
    { let mut __ret_warn_on: i32 = (((!((!(fatal))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_resources_7();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 54
unsafe extern "C" fn devm_llcc_release(mut res: *mut core::ffi::c_void) {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_llcc_release\0".as_ptr()) as *const u8)) };
        }
    }
    llcc_slice_putd(((res) as *mut llcc_slice_desc));
}

// source line 60
unsafe extern "C" fn devm_llcc_get(mut dev: *mut device, mut id: u32) -> *mut llcc_slice_desc {
    let mut llcc: *mut llcc_slice_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
    let mut rc: i32 = (0 as i32);
    llcc = llcc_slice_getd(id);
    if (!(!(llcc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
    }
    rc = __devm_add_action_or_reset(dev, Some(devm_llcc_release), ((llcc) as *mut core::ffi::c_void), ((b"devm_llcc_release\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
    }
    return llcc;
}

// source line 82
unsafe extern "C" fn devm_mmrm_release(mut res: *mut core::ffi::c_void) {
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_mmrm_release\0".as_ptr()) as *const u8)) };
        }
    }
    mmrm_client_deregister(((res) as *mut mmrm_client));
}

// source line 88
unsafe extern "C" fn devm_mmrm_get(mut dev: *mut device, mut desc: *mut mmrm_client_desc) -> *mut mmrm_client {
    let mut mmrm: *mut mmrm_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    let mut rc: i32 = (0 as i32);
    mmrm = mmrm_client_register(desc);
    if (!(!(mmrm).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    }
    rc = __devm_add_action_or_reset(dev, Some(devm_mmrm_release), ((mmrm) as *mut core::ffi::c_void), ((b"devm_mmrm_release\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut mmrm_client);
    }
    return mmrm;
}

// source line 110
unsafe extern "C" fn devm_pd_release(mut res: *mut core::ffi::c_void) {
    let mut pd: *mut device = ((res) as *mut device);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pd_release\0".as_ptr()) as *const u8), dev_name(((pd) as *const device))) };
        }
    }
    dev_pm_domain_detach(pd, ((1 as i32)) != 0);
}

// source line 118
unsafe extern "C" fn devm_pd_get(mut dev: *mut device, mut name: *const u8) -> *mut device {
    let mut pd: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rc: i32 = (0 as i32);
    pd = dev_pm_domain_attach_by_name(dev, name);
    if (!(!(pd).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pm domain attach failed %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pd_get\0".as_ptr()) as *const u8), name) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    rc = __devm_add_action_or_reset(dev, Some(devm_pd_release), ((pd) as *mut core::ffi::c_void), ((b"devm_pd_release\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: add action or reset failed %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pd_get\0".as_ptr()) as *const u8), name) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    }
    return pd;
}

// source line 138
unsafe extern "C" fn devm_opp_dl_release(mut res: *mut core::ffi::c_void) {
    let mut link: *mut device_link = ((res) as *mut device_link);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_opp_dl_release\0".as_ptr()) as *const u8), dev_name((((((&raw mut (*(link)).link_dev)) as *mut device)) as *const device))) };
        }
    }
    device_link_del(link);
}

// source line 146
unsafe extern "C" fn devm_opp_dl_get(mut dev: *mut device, mut supplier: *mut device) -> i32 {
    let mut flag: u32 = (((13 as u64)) as u32);
    let mut link: *mut device_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_link);
    let mut rc: i32 = (0 as i32);
    link = device_link_add(dev, supplier, flag);
    if (!(!(link).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: device link add failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_opp_dl_get\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rc = __devm_add_action_or_reset(dev, Some(devm_opp_dl_release), ((link) as *mut core::ffi::c_void), ((b"devm_opp_dl_release\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: add action or reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_opp_dl_get\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 167
unsafe extern "C" fn devm_pm_runtime_put_sync(mut res: *mut core::ffi::c_void) {
    let mut dev: *mut device = ((res) as *mut device);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pm_runtime_put_sync\0".as_ptr()) as *const u8), dev_name(((dev) as *const device))) };
        }
    }
    pm_runtime_put_sync(dev);
}

// source line 175
unsafe extern "C" fn devm_pm_runtime_get_sync(mut dev: *mut device) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = pm_runtime_get_sync(dev);
    if ((rc) < ((0 as i32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pm domain get sync failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pm_runtime_get_sync\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    rc = __devm_add_action_or_reset(dev, Some(devm_pm_runtime_put_sync), ((dev) as *mut core::ffi::c_void), ((b"devm_pm_runtime_put_sync\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: add action or reset failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"devm_pm_runtime_get_sync\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 194
unsafe extern "C" fn __opp_set_rate(mut core: *mut msm_vidc_core, mut freq: u64) -> i32 {
    let mut opp_freq: u64 = (0 as u64);
    let mut opp: *mut dev_pm_opp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_opp);
    let mut rc: i32 = (0 as i32);
    opp_freq = freq;
    opp = dev_pm_opp_find_freq_ceil((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((&raw mut (opp_freq))) as *mut u64));
    if __kforge_is_err(((opp) as *const core::ffi::c_void)) {
        opp = dev_pm_opp_find_freq_floor((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((&raw mut (opp_freq))) as *mut u64));
        if __kforge_is_err(((opp) as *const core::ffi::c_void)) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unable to find freq %lld in opp table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__opp_set_rate\0".as_ptr()) as *const u8), freq) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    dev_pm_opp_put(opp);
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set rate %lu (requested %lld)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__opp_set_rate\0".as_ptr()) as *const u8), opp_freq, freq) };
        }
    }
    rc = dev_pm_opp_set_rate((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), opp_freq);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to set rate\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__opp_set_rate\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 227
unsafe extern "C" fn __init_register_base(mut core: *mut msm_vidc_core) -> i32 {
    (*(core)).register_base_addr = ((devm_platform_ioremap_resource((*(core)).pdev, (0 as u32))) as *mut u8);
    if __kforge_is_err((((*(core)).register_base_addr) as *const core::ffi::c_void)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: map reg addr failed %ld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_register_base\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(core)).register_base_addr) as *const core::ffi::c_void))) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reg_base %pK\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_register_base\0".as_ptr()) as *const u8), (*(core)).register_base_addr) };
        }
    }
    return (0 as i32);
}

// source line 240
unsafe extern "C" fn __init_irq(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    (*(core)).irq = ((platform_get_irq((*(core)).pdev, (0 as u32))) as u32);
    if (((*(core)).irq) < ((0 as u32))) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: get irq failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_irq\0".as_ptr()) as *const u8), (*(core)).irq) };
        }
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: irq %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_irq\0".as_ptr()) as *const u8), (*(core)).irq) };
        }
    }
    rc = devm_request_threaded_irq((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(core)).irq, Some(venus_hfi_isr), Some(venus_hfi_isr_handler), (((4 as i32)) as u64), ((b"msm-vidc\0".as_ptr()) as *const u8), ((core) as *mut core::ffi::c_void));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to allocate venus IRQ\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_irq\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    disable_irq_nosync((*(core)).irq);
    return rc;
}

// source line 269
unsafe extern "C" fn __init_bus(mut core: *mut msm_vidc_core) -> i32 {
    let mut bus_tbl: *const bw_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const bw_table);
    let mut binfo: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut bus_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    bus_tbl = ((*((*(core)).platform)).data).bw_tbl;
    bus_count = ((*((*(core)).platform)).data).bw_tbl_size;
    if (((!(!(bus_tbl).is_null()))) || ((!((bus_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid bus tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_bus\0".as_ptr()) as *const u8), bus_tbl, bus_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).bus_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((bus_count) as u64))), (3264 as u32))) as *mut bus_info);
    if (!(!((*(core)).bus_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for bus table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_bus\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).bus_tbl_count = bus_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).bus_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).bus_tbl).wrapping_offset((cnt) as isize))).name = ((*(bus_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).bus_tbl).wrapping_offset((cnt) as isize))).min_kbps = ((*(bus_tbl).wrapping_offset((cnt) as isize))).min_kbps;
            ((*((*(core)).bus_tbl).wrapping_offset((cnt) as isize))).max_kbps = ((*(bus_tbl).wrapping_offset((cnt) as isize))).max_kbps;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).bus_tbl_count))) { break '__kf_loop_2; }
            binfo = (((((*(core)).bus_tbl).wrapping_offset((cnt) as isize))) as *mut bus_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s min_kbps %u max_kbps %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_bus\0".as_ptr()) as *const u8), (*(binfo)).name, (*(binfo)).min_kbps, (*(binfo)).max_kbps) };
                }
            }
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).bus_tbl_count))) { break '__kf_loop_3; }
            binfo = (((((*(core)).bus_tbl).wrapping_offset((cnt) as isize))) as *mut bus_info);
            if (!((strcmp((*(binfo)).name, ((b"venus-llcc\0".as_ptr()) as *const u8))) != 0)) {
                if msm_vidc_syscache_disable {
                    {
                        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: skipping LLC bus init: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_bus\0".as_ptr()) as *const u8), (*(binfo)).name) };
                        }
                    }
                    continue '__kf_loop_3;
                }
            }
            (*(binfo)).icc = devm_of_icc_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(binfo)).name);
            if IS_ERR_OR_NULL((((*(binfo)).icc) as *const core::ffi::c_void)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get bus: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_bus\0".as_ptr()) as *const u8), (*(binfo)).name) };
                    }
                }
                rc = (((if (__kforge_ptr_err((((*(binfo)).icc) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(binfo)).icc) as *const core::ffi::c_void)) } else { ((((521 as i32)).wrapping_neg()) as i64) })) as i32);
                (*(binfo)).icc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
                return rc;
            }
        }
    }
    return rc;
}

// source line 331
unsafe extern "C" fn __init_power_domains(mut core: *mut msm_vidc_core) -> i32 {
    let mut pdinfo: *mut power_domain_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_domain_info);
    let mut pd_tbl: *const pd_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const pd_table);
    let mut opp_vdevs: *mut *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut device);
    let mut opp_tbl: *const *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const *const u8);
    let mut pd_count: u32 = 0 as u32;
    let mut opp_count: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut pd_data: dev_pm_domain_attach_data = core::mem::zeroed::<dev_pm_domain_attach_data>();
    let mut pd_list: *mut dev_pm_domain_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_domain_list);
    '__lbl_enable_runtime_pm: {
        pdinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_domain_info);
        opp_vdevs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut device);
        pd_count = (0 as u32);
        opp_count = (0 as u32);
        cnt = (0 as u32);
        rc = (0 as i32);
        pd_tbl = ((*((*(core)).platform)).data).pd_tbl;
        pd_count = ((*((*(core)).platform)).data).pd_tbl_size;
        if (!((pd_count) != 0)) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power domain entries not available in db\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        }
        if (!(!(pd_tbl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid power domain tbl\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (*(core)).power_domain_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((16u64)).wrapping_mul(((pd_count) as u64))), (3264 as u32))) as *mut power_domain_info);
        if (!(!((*(core)).power_domain_tbl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for pd table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        (*(core)).power_domain_tbl_count = pd_count;
        {
            cnt = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((cnt) < ((*(core)).power_domain_tbl_count))) { break '__kf_loop_1; }
                ((*((*(core)).power_domain_tbl).wrapping_offset((cnt) as isize))).name = ((*(pd_tbl).wrapping_offset((cnt) as isize))).name;
            }
        }
        {
            cnt = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).power_domain_tbl_count))) { break '__kf_loop_2; }
                pdinfo = (((((*(core)).power_domain_tbl).wrapping_offset((cnt) as isize))) as *mut power_domain_info);
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: pd name %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                    }
                }
            }
        }
        {
            cnt = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).power_domain_tbl_count))) { break '__kf_loop_3; }
                pdinfo = (((((*(core)).power_domain_tbl).wrapping_offset((cnt) as isize))) as *mut power_domain_info);
                (*(pdinfo)).genpd_dev = devm_pd_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(pdinfo)).name);
                if IS_ERR_OR_NULL((((*(pdinfo)).genpd_dev) as *const core::ffi::c_void)) {
                    rc = (((if (__kforge_ptr_err((((*(pdinfo)).genpd_dev) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(pdinfo)).genpd_dev) as *const core::ffi::c_void)) } else { ((((521 as i32)).wrapping_neg()) as i64) })) as i32);
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get pd: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                        }
                    }
                    (*(pdinfo)).genpd_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                    return rc;
                }
            }
        }
        opp_tbl = ((*((*(core)).platform)).data).opp_tbl;
        opp_count = ((*((*(core)).platform)).data).opp_tbl_size;
        if ((opp_count) < ((((2 as i32)) as u32))) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: opp entries not available\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_enable_runtime_pm;
        }
        if (!(!(opp_tbl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid opp table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = opp_count; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); opp_count = __nv; __nv };
        {
            cnt = (0 as u32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((cnt) < (opp_count))) { break '__kf_loop_4; }
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: opp name %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8), (*(opp_tbl).wrapping_offset((cnt) as isize))) };
                }
            }
        }
        {
            pd_data = { let mut __init: dev_pm_domain_attach_data = core::mem::zeroed();
__init.pd_names = opp_tbl;
__init.num_pd_names = opp_count;
__init.pd_flags = (((5 as u64)) as u32);
__init };
            pd_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_pm_domain_list);
            rc = devm_pm_domain_attach_list((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((((&raw mut (pd_data))) as *mut dev_pm_domain_attach_data)) as *const dev_pm_domain_attach_data), (((&raw mut (pd_list))) as *mut *mut dev_pm_domain_list));
            if ((rc) < ((0 as i32))) {
                return rc;
            }
            opp_vdevs = (*(pd_list)).pd_devs;
            rc = (0 as i32);
        }
        {
            cnt = (0 as u32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((cnt) < (opp_count))) { break '__kf_loop_5; }
                rc = devm_opp_dl_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(opp_vdevs).wrapping_offset((cnt) as isize)));
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to create dl: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8), dev_name((((*(opp_vdevs).wrapping_offset((cnt) as isize))) as *const device))) };
                        }
                    }
                    return rc;
                }
            }
        }
        rc = devm_pm_opp_of_add_table((((&raw mut (*((*(core)).pdev)).dev)) as *mut device));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to add opp table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    } // label: enable_runtime_pm
    rc = devm_pm_runtime_enable((((&raw mut (*((*(core)).pdev)).dev)) as *mut device));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to enable runtime pm\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    rc = devm_pm_runtime_get_sync((((&raw mut (*((*(core)).pdev)).dev)) as *mut device));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get sync runtime pm\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_power_domains\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    return rc;
    0 as i32
}

// source line 469
unsafe extern "C" fn __init_clocks(mut core: *mut msm_vidc_core) -> i32 {
    let mut residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut clk_tbl: *const clk_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const clk_table);
    let mut freq_tbl: *mut freq_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_table);
    let mut cinfo: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut clk_count: u32 = (0 as u32);
    let mut freq_count: u32 = (0 as u32);
    let mut fcnt: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    clk_tbl = ((*((*(core)).platform)).data).clk_tbl;
    clk_count = ((*((*(core)).platform)).data).clk_tbl_size;
    if (((!(!(clk_tbl).is_null()))) || ((!((clk_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid clock tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8), clk_tbl, clk_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).clock_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((56u64)).wrapping_mul(((clk_count) as u64))), (3264 as u32))) as *mut clock_info);
    if (!(!((*(core)).clock_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for clock table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).clock_tbl_count = clk_count;
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u32)) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).name = ((*(clk_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).clk_id = ((*(clk_tbl).wrapping_offset((cnt) as isize))).clk_id;
            ((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).has_scaling = ((*(clk_tbl).wrapping_offset((cnt) as isize))).scaling;
        }
    }
    freq_tbl = ((*((*(core)).platform)).data).freq_tbl;
    freq_count = ((*((*(core)).platform)).data).freq_tbl_size;
    {
        cnt = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u32)) < ((*(core)).clock_tbl_count))) { break '__kf_loop_2; }
            INIT_LIST_HEAD((((&raw mut ((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).residency_list)) as *mut list_head));
            if (!(((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).has_scaling)) {
                continue '__kf_loop_2;
            }
            {
                fcnt = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = fcnt; let __nv = (__old).wrapping_add(1); fcnt = __nv; __old }; }
                    if !(((((fcnt) as u32)) < (freq_count))) { break '__kf_loop_3; }
                    residency = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (40u64), (3264 as u32))) as *mut clock_residency);
                    if (!(!(residency).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc clk residency stat node\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8)) };
                            }
                        }
                        return ((12 as i32)).wrapping_neg();
                    }
                    if (!(!(freq_tbl).is_null())) {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid freq tbl %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8), freq_tbl) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*(residency)).rate = ((*(freq_tbl).wrapping_offset((fcnt) as isize))).freq;
                    (*(residency)).start_time_us = (0 as u64);
                    (*(residency)).total_time_us = (0 as u64);
                    INIT_LIST_HEAD((((&raw mut (*(residency)).list)) as *mut list_head));
                    list_add_tail((((&raw mut (*(residency)).list)) as *mut list_head), (((&raw mut ((*((*(core)).clock_tbl).wrapping_offset((cnt) as isize))).residency_list)) as *mut list_head));
                }
            }
        }
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((((cnt) as u32)) < ((*(core)).clock_tbl_count))) { break '__kf_loop_4; }
            cinfo = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock name %s clock id %#x scaling %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8), (*(cinfo)).name, (*(cinfo)).clk_id, (((*(cinfo)).has_scaling) as i32)) };
                }
            }
        }
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((((cnt) as u32)) < ((*(core)).clock_tbl_count))) { break '__kf_loop_5; }
            cinfo = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            (*(cinfo)).clk = devm_clk_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(cinfo)).name);
            if IS_ERR_OR_NULL((((*(cinfo)).clk) as *const core::ffi::c_void)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get clock: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_clocks\0".as_ptr()) as *const u8), (*(cinfo)).name) };
                    }
                }
                rc = (((if (__kforge_ptr_err((((*(cinfo)).clk) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(cinfo)).clk) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
                (*(cinfo)).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                return rc;
            }
        }
    }
    return rc;
}

// source line 562
unsafe extern "C" fn __init_reset_clocks(mut core: *mut msm_vidc_core) -> i32 {
    let mut rst_tbl: *const clk_rst_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const clk_rst_table);
    let mut rinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rst_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    rst_tbl = ((*((*(core)).platform)).data).clk_rst_tbl;
    rst_count = ((*((*(core)).platform)).data).clk_rst_tbl_size;
    if (((!(!(rst_tbl).is_null()))) || ((!((rst_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid reset tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_reset_clocks\0".as_ptr()) as *const u8), rst_tbl, rst_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).reset_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((rst_count) as u64))), (3264 as u32))) as *mut reset_info);
    if (!(!((*(core)).reset_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for reset table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_reset_clocks\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).reset_tbl_count = rst_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).reset_tbl).wrapping_offset((cnt) as isize))).name = ((*(rst_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).reset_tbl).wrapping_offset((cnt) as isize))).exclusive_release = ((*(rst_tbl).wrapping_offset((cnt) as isize))).exclusive_release;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_2; }
            rinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset clk %s, exclusive %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_reset_clocks\0".as_ptr()) as *const u8), (*(rinfo)).name, (((*(rinfo)).exclusive_release) as i32)) };
                }
            }
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_3; }
            rinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            if (*(rinfo)).exclusive_release {
                (*(rinfo)).rst = devm_reset_control_get_exclusive_released((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(rinfo)).name);
            } else {
                (*(rinfo)).rst = devm_reset_control_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(rinfo)).name);
            }
            if IS_ERR_OR_NULL((((*(rinfo)).rst) as *const core::ffi::c_void)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get reset clock: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_reset_clocks\0".as_ptr()) as *const u8), (*(rinfo)).name) };
                    }
                }
                rc = (((if (__kforge_ptr_err((((*(rinfo)).rst) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(rinfo)).rst) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
                (*(rinfo)).rst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_control);
                return rc;
            }
        }
    }
    return rc;
}

// source line 620
unsafe extern "C" fn __init_subcaches(mut core: *mut msm_vidc_core) -> i32 {
    let mut llcc_tbl: *const subcache_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const subcache_table);
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut llcc_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(is_sys_cache_present(core))) {
        return (0 as i32);
    }
    llcc_tbl = ((*((*(core)).platform)).data).subcache_tbl;
    llcc_count = ((*((*(core)).platform)).data).subcache_tbl_size;
    if (((!(!(llcc_tbl).is_null()))) || ((!((llcc_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid llcc tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_subcaches\0".as_ptr()) as *const u8), llcc_tbl, llcc_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).subcache_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((24u64)).wrapping_mul(((llcc_count) as u64))), (3264 as u32))) as *mut subcache_info);
    if (!(!((*(core)).subcache_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for subcache table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_subcaches\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).subcache_tbl_count = llcc_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))).name = ((*(llcc_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))).llcc_id = ((*(llcc_tbl).wrapping_offset((cnt) as isize))).llcc_id;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_2; }
            sinfo = (((((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))) as *mut subcache_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s subcache id %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_subcaches\0".as_ptr()) as *const u8), (*(sinfo)).name, (*(sinfo)).llcc_id) };
                }
            }
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_3; }
            sinfo = (((((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))) as *mut subcache_info);
            (*(sinfo)).subcache = devm_llcc_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (*(sinfo)).llcc_id);
            if IS_ERR_OR_NULL((((*(sinfo)).subcache) as *const core::ffi::c_void)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get subcache: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_subcaches\0".as_ptr()) as *const u8), (*(sinfo)).llcc_id) };
                    }
                }
                rc = (((if (__kforge_ptr_err((((*(sinfo)).subcache) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(sinfo)).subcache) as *const core::ffi::c_void)) } else { ((((521 as i32)).wrapping_neg()) as i64) })) as i32);
                (*(sinfo)).subcache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut llcc_slice_desc);
                return rc;
            }
        }
    }
    return rc;
}

// source line 678
unsafe extern "C" fn __init_freq_table(mut core: *mut msm_vidc_core) -> i32 {
    let mut freq_tbl: *mut freq_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut freq_table);
    let mut freq_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    freq_tbl = ((*((*(core)).platform)).data).freq_tbl;
    freq_count = ((*((*(core)).platform)).data).freq_tbl_size;
    if (((!(!(freq_tbl).is_null()))) || ((!((freq_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid freq tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_freq_table\0".as_ptr()) as *const u8), freq_tbl, freq_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).freq_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((8u64)).wrapping_mul(((freq_count) as u64))), (3264 as u32))) as *mut frequency_table);
    if (!(!((*(core)).freq_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for freq table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_freq_table\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).freq_tbl_count = freq_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).freq_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).freq_tbl).wrapping_offset((cnt) as isize))).freq = ((*(freq_tbl).wrapping_offset((cnt) as isize))).freq;
        }
    }
    sort((((*(core)).freq_tbl) as *mut core::ffi::c_void), (((*(core)).freq_tbl_count) as u64), (8u64), Some(cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: updated freq table\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_freq_table\0".as_ptr()) as *const u8)) };
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).freq_tbl_count))) { break '__kf_loop_2; }
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s:\t %lu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_freq_table\0".as_ptr()) as *const u8), ((*((*(core)).freq_tbl).wrapping_offset((cnt) as isize))).freq) };
            }
        }
    }
    return rc;
}

// source line 717
unsafe extern "C" fn __init_context_banks(mut core: *mut msm_vidc_core) -> i32 {
    let mut cb_tbl: *const context_bank_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const context_bank_table);
    let mut cbinfo: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut cb_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    cb_tbl = ((*((*(core)).platform)).data).context_bank_tbl;
    cb_count = ((*((*(core)).platform)).data).context_bank_tbl_size;
    if (((!(!(cb_tbl).is_null()))) || ((!((cb_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid context bank tbl %pK or count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_context_banks\0".as_ptr()) as *const u8), cb_tbl, cb_count) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(core)).context_bank_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((56u64)).wrapping_mul(((cb_count) as u64))), (3264 as u32))) as *mut context_bank_info);
    if (!(!((*(core)).context_bank_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for context_bank table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_context_banks\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).context_bank_tbl_count = cb_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).context_bank_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).name = ((*(cb_tbl).wrapping_offset((cnt) as isize))).name;
            (((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).addr_range).start = ((*(cb_tbl).wrapping_offset((cnt) as isize))).start;
            (((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).addr_range).size = ((*(cb_tbl).wrapping_offset((cnt) as isize))).size;
            ((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).secure = ((*(cb_tbl).wrapping_offset((cnt) as isize))).secure;
            ((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).dma_coherant = ((*(cb_tbl).wrapping_offset((cnt) as isize))).dma_coherant;
            ((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).region = ((*(cb_tbl).wrapping_offset((cnt) as isize))).region;
            ((*((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))).dma_mask = ((*(cb_tbl).wrapping_offset((cnt) as isize))).dma_mask;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).context_bank_tbl_count))) { break '__kf_loop_2; }
            cbinfo = (((((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))) as *mut context_bank_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s addr start %#x size %#x secure %d coherant %d region %d dma_mask %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_context_banks\0".as_ptr()) as *const u8), (*(cbinfo)).name, ((*(cbinfo)).addr_range).start, ((*(cbinfo)).addr_range).size, (((*(cbinfo)).secure) as i32), (((*(cbinfo)).dma_coherant) as i32), (*(cbinfo)).region, (*(cbinfo)).dma_mask) };
                }
            }
        }
    }
    return rc;
}

// source line 770
unsafe extern "C" fn __init_device_region(mut core: *mut msm_vidc_core) -> i32 {
    let mut dev_reg_tbl: *const device_region_table = (core::ptr::null_mut::<core::ffi::c_void>() as *const device_region_table);
    let mut dev_reg_info: *mut device_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_region_info);
    let mut dev_reg_count: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    dev_reg_tbl = ((*((*(core)).platform)).data).dev_reg_tbl;
    dev_reg_count = ((*((*(core)).platform)).data).dev_reg_tbl_size;
    if (((!(!(dev_reg_tbl).is_null()))) || ((!((dev_reg_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: device regions not available\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_device_region\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    (*(core)).device_region_tbl = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((32u64)).wrapping_mul(((dev_reg_count) as u64))), (3264 as u32))) as *mut device_region_info);
    if (!(!((*(core)).device_region_tbl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for device region table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_device_region\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(core)).device_region_tbl_count = dev_reg_count;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((*(core)).device_region_tbl_count))) { break '__kf_loop_1; }
            ((*((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))).name = ((*(dev_reg_tbl).wrapping_offset((cnt) as isize))).name;
            ((*((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))).phy_addr = ((*(dev_reg_tbl).wrapping_offset((cnt) as isize))).phy_addr;
            ((*((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))).size = ((*(dev_reg_tbl).wrapping_offset((cnt) as isize))).size;
            ((*((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))).dev_addr = ((*(dev_reg_tbl).wrapping_offset((cnt) as isize))).dev_addr;
            ((*((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))).region = ((*(dev_reg_tbl).wrapping_offset((cnt) as isize))).region;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).device_region_tbl_count))) { break '__kf_loop_2; }
            dev_reg_info = (((((*(core)).device_region_tbl).wrapping_offset((cnt) as isize))) as *mut device_region_info);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s phy_addr %#llx size %#x dev_addr %#x dev_region %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__init_device_region\0".as_ptr()) as *const u8), (*(dev_reg_info)).name, (*(dev_reg_info)).phy_addr, (*(dev_reg_info)).size, (*(dev_reg_info)).dev_addr, (*(dev_reg_info)).region) };
                }
            }
        }
    }
    return rc;
}

// source line 815
unsafe extern "C" fn __register_mmrm(mut core: *mut msm_vidc_core) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (!(is_mmrm_supported(core))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: MMRM not supported\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__register_mmrm\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            let mut desc: mmrm_client_desc = core::mem::zeroed::<mmrm_client_desc>();
            let mut name: *mut u8 = (((((&raw mut (((desc).client_info).desc).name)) as *const u8)) as *mut u8);
            let mut notifier_data: mmrm_client_notifier_data = { let mut __init: mmrm_client_notifier_data = core::mem::zeroed();
__init.cb_type = (((1 as i32)) as u32);
__init.cb_data.val_chng.old_val = (0 as u64);
__init.cb_data.val_chng.new_val = (0 as u64);
__init.pvt_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
            (desc).notifier_callback_fn = (Option::<unsafe extern "C" fn(*mut mmrm_client_notifier_data) -> i32>::None);
            if (!((*(cl)).has_scaling)) {
                continue '__kf_loop_1;
            }
            if IS_ERR_OR_NULL((((*(cl)).clk) as *const core::ffi::c_void)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid clock: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__register_mmrm\0".as_ptr()) as *const u8), (*(cl)).name) };
                    }
                }
                return (((if (__kforge_ptr_err((((*(cl)).clk) as *const core::ffi::c_void))) != 0 { __kforge_ptr_err((((*(cl)).clk) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
            }
            (desc).client_type = (0 as u32);
            (((desc).client_info).desc).client_domain = (((4 as i32)) as u32);
            (((desc).client_info).desc).client_id = (*(cl)).clk_id;
            sized_strscpy(name, (*(cl)).name, (128 as u64));
            (((desc).client_info).desc).clk = (*(cl)).clk;
            (desc).priority = (((2 as i32)) as u32);
            (desc).pvt_data = (notifier_data).pvt_data;
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: domain(%d) cid(%d) name(%s) clk(%pK)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__register_mmrm\0".as_ptr()) as *const u8), (((desc).client_info).desc).client_domain, (((desc).client_info).desc).client_id, (((&raw mut (((desc).client_info).desc).name)) as *const u8), (((desc).client_info).desc).clk) };
                }
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: type(%d) pri(%d) pvt(%pK) notifier(%pK)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__register_mmrm\0".as_ptr()) as *const u8), (desc).client_type, (desc).priority, (desc).pvt_data, (desc).notifier_callback_fn) };
                }
            }
            (*(cl)).mmrm_client = devm_mmrm_get((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), (((&raw mut (desc))) as *mut mmrm_client_desc));
            if (!(!((*(cl)).mmrm_client).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to register clk(%s): %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__register_mmrm\0".as_ptr()) as *const u8), (*(cl)).name, rc) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return rc;
}

// source line 889
unsafe extern "C" fn __enable_power_domains(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut pdinfo: *mut power_domain_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_domain_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if !(((*((*(core)).platform)).data).opp_tbl).is_null() {
        rc = __opp_set_rate(core, (!((0 as u64))));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: opp setrate failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).power_domain_tbl_count))) { break '__kf_loop_1; }
            pdinfo = (((((*(core)).power_domain_tbl).wrapping_offset((cnt) as isize))) as *mut power_domain_info);
            if (strcmp((*(pdinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            rc = pm_runtime_get_sync((*(pdinfo)).genpd_dev);
            if ((rc) < ((0 as i32))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to get sync: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                    }
                }
                return rc;
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: enabled power domain %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__enable_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                }
            }
        }
    }
    msm_vidc_change_core_sub_state(core, (0 as u32), (((2 as i32)) as u32), ((b"__enable_power_domains\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 924
unsafe extern "C" fn __disable_power_domains(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut pdinfo: *mut power_domain_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut power_domain_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).power_domain_tbl_count))) { break '__kf_loop_1; }
            pdinfo = (((((*(core)).power_domain_tbl).wrapping_offset((cnt) as isize))) as *mut power_domain_info);
            if (strcmp((*(pdinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            rc = pm_runtime_put_sync((*(pdinfo)).genpd_dev);
            if ((rc) < ((0 as i32))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to put sync: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                    }
                }
                return rc;
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: disabled power domain %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_power_domains\0".as_ptr()) as *const u8), (*(pdinfo)).name) };
                }
            }
        }
    }
    if !(((*((*(core)).platform)).data).opp_tbl).is_null() {
        rc = __opp_set_rate(core, (0 as u64));
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: opp setrate failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_power_domains\0".as_ptr()) as *const u8)) };
                }
            }
            return rc;
        }
    }
    msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__disable_power_domains\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 957
unsafe extern "C" fn __hand_off_power_domains(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_core_sub_state(core, (((2 as i32)) as u32)) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power domains are already in HW ctrl mode\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_power_domains\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).switch_gdsc_mode).is_some())) { (((*((*(core)).venus_ops)).switch_gdsc_mode).unwrap_unchecked())(core, ((0 as i32)) != 0) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to switch GDSC into HW control, err: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: moved power doamin into HW control\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__hand_off_power_domains\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_change_core_sub_state(core, (0 as u32), (((2 as i32)) as u32), ((b"__hand_off_power_domains\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 979
unsafe extern "C" fn __acquire_power_domains(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(is_core_sub_state(core, (((2 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: power domains are already in SW ctrl mode\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_power_domains\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).venus_ops).is_null()))) && (((*((*(core)).venus_ops)).switch_gdsc_mode).is_some())) { (((*((*(core)).venus_ops)).switch_gdsc_mode).unwrap_unchecked())(core, ((1 as i32)) != 0) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to switch GDSC into SW control, err: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), rc) };
            }
        }
        return rc;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: moved power doamin into SW control\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__acquire_power_domains\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_change_core_sub_state(core, (((2 as i32)) as u32), (0 as u32), ((b"__acquire_power_domains\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1001
unsafe extern "C" fn __disable_subcaches(mut core: *mut msm_vidc_core) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((((msm_vidc_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(core))))) {
        return (0 as i32);
    }
    {
        cnt = (*(core)).subcache_tbl_count;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_sub(1); cnt = __nv; __nv }; }
            if !(((cnt) > ((0 as u32)))) { break '__kf_loop_1; }
            sinfo = (((((*(core)).subcache_tbl).wrapping_offset((((cnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut subcache_info);
            if (!((*(sinfo)).isactive)) {
                continue '__kf_loop_1;
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: De-activate subcache %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_subcaches\0".as_ptr()) as *const u8), (*(sinfo)).name) };
                }
            }
            rc = llcc_slice_deactivate((*(sinfo)).subcache);
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to de-activate %s: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(sinfo)).name, rc) };
                    }
                }
            }
            (*(sinfo)).isactive = ((0 as i32)) != 0;
        }
    }
    return (0 as i32);
}

// source line 1028
unsafe extern "C" fn __enable_subcaches(mut core: *mut msm_vidc_core) -> i32 {
    let mut sinfo: *mut subcache_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut subcache_info);
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err_activate_fail: {
        cnt = (0 as u32);
        rc = (0 as i32);
        if (((((msm_vidc_syscache_disable) as i32)) != 0) || ((!(is_sys_cache_present(core))))) {
            return (0 as i32);
        }
        {
            cnt = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).subcache_tbl_count))) { break '__kf_loop_1; }
                sinfo = (((((*(core)).subcache_tbl).wrapping_offset((cnt) as isize))) as *mut subcache_info);
                rc = llcc_slice_activate((*(sinfo)).subcache);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to activate %s: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(sinfo)).name, rc) };
                        }
                    }
                    __fatal_error(((1 as i32)) != 0);
                    break '__lbl_err_activate_fail;
                }
                (*(sinfo)).isactive = ((1 as i32)) != 0;
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Activated subcache %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(sinfo)).name) };
                    }
                }
            }
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Activated %d Subcaches to Venus\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), cnt) };
            }
        }
        return (0 as i32);
    } // label: err_activate_fail
    __disable_subcaches(core);
    return rc;
    0 as i32
}

// source line 1059
unsafe extern "C" fn llcc_enable(mut core: *mut msm_vidc_core, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if enable {
        ret = __enable_subcaches(core);
    } else {
        ret = __disable_subcaches(core);
    }
    return ret;
}

// source line 1071
unsafe extern "C" fn __vote_bandwidth(mut bus: *mut bus_info, mut bw_kbps: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(bus)).icc).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid bus\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__vote_bandwidth\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Voting bus %s to ab %lu kBps\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(bus)).name, bw_kbps) };
        }
    }
    rc = icc_set_bw((*(bus)).icc, ((bw_kbps) as u32), (0 as u32));
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed voting bus %s to ab %lu, rc=%d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(bus)).name, bw_kbps, rc) };
        }
    }
    return rc;
}

// source line 1090
unsafe extern "C" fn __unvote_buses(mut core: *mut msm_vidc_core) -> i32 {
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut cnt: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_err_unknown_device: {
        bus = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
        cnt = (0 as u32);
        rc = (0 as i32);
        ((*(core)).power).bw_ddr = (0 as u64);
        ((*(core)).power).bw_llcc = (0 as u64);
        {
            cnt = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((cnt) < ((*(core)).bus_tbl_count))) { break '__kf_loop_1; }
                bus = (((((*(core)).bus_tbl).wrapping_offset((cnt) as isize))) as *mut bus_info);
                rc = __vote_bandwidth(bus, (0 as u64));
                if (rc) != 0 {
                    break '__lbl_err_unknown_device;
                }
            }
        }
    } // label: err_unknown_device
    return rc;
    0 as i32
}

// source line 1110
unsafe extern "C" fn __vote_buses(mut core: *mut msm_vidc_core, mut bw_ddr: u64, mut bw_llcc: u64) -> i32 {
    let mut bw_kbps: u64 = (0 as u64);
    let mut bw_prev: u64 = (0 as u64);
    let mut bus: *mut bus_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bus_info);
    let mut r#type: u32 = 0 as u32;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).bus_tbl_count))) { break '__kf_loop_1; }
            bus = (((((*(core)).bus_tbl).wrapping_offset((cnt) as isize))) as *mut bus_info);
            if ((!(bus).is_null()) && (!((*(bus)).icc).is_null())) {
                r#type = get_type_frm_name((*(bus)).name);
                if ((r#type) == ((((1 as i32)) as u32))) {
                    bw_kbps = bw_ddr;
                    bw_prev = ((*(core)).power).bw_ddr;
                } else {
                    if ((r#type) == ((((2 as i32)) as u32))) {
                        bw_kbps = bw_llcc;
                        bw_prev = ((*(core)).power).bw_llcc;
                    } else {
                        bw_kbps = (((*(bus)).max_kbps) as u64);
                        bw_prev = (if (((*(core)).power).bw_ddr) != 0 { bw_kbps } else { (0 as u64) });
                    }
                }
                bw_kbps = { let mut __UNIQUE_ID_v__691: u64 = bw_kbps;
let mut __UNIQUE_ID_l__692: u64 = (((*(bus)).min_kbps) as u64);
let mut __UNIQUE_ID_h__693: u64 = (((*(bus)).max_kbps) as u64);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__691) >= (__UNIQUE_ID_h__693)) { __UNIQUE_ID_h__693 } else { (if ((__UNIQUE_ID_v__691) <= (__UNIQUE_ID_l__692)) { __UNIQUE_ID_l__692 } else { __UNIQUE_ID_v__691 }) }) };
                if ((((if ((bw_kbps) > (bw_prev)) { ((((((bw_kbps).wrapping_sub(bw_prev))) < ((((50000 as i32)) as u64)))) as i32) } else { ((((((bw_prev).wrapping_sub(bw_kbps))) < ((((50000 as i32)) as u64)))) as i32) })) != 0) && ((bw_prev) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Skip voting bus %s to %lu kBps\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(bus)).name, bw_kbps) };
                        }
                    }
                    continue '__kf_loop_1;
                }
                rc = __vote_bandwidth(bus, bw_kbps);
                if ((r#type) == ((((1 as i32)) as u32))) {
                    ((*(core)).power).bw_ddr = bw_kbps;
                } else {
                    if ((r#type) == ((((2 as i32)) as u32))) {
                        ((*(core)).power).bw_llcc = bw_kbps;
                    }
                }
            } else {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: No BUS to Vote\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                    }
                }
            }
        }
    }
    return rc;
}

// source line 1160
unsafe extern "C" fn set_bw(mut core: *mut msm_vidc_core, mut bw_ddr: u64, mut bw_llcc: u64) -> i32 {
    if (((!((bw_ddr) != 0))) && ((!((bw_llcc) != 0)))) {
        return __unvote_buses(core);
    }
    return __vote_buses(core, bw_ddr, bw_llcc);
}

// source line 1169
unsafe extern "C" fn print_residency_stats(mut core: *mut msm_vidc_core, mut cl: *mut clock_info) -> i32 {
    let mut residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut total_time_us: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    if (!((*(cl)).has_scaling)) {
        return (0 as i32);
    }
    {
        residency = { {
}
((((((((*((((&raw mut (*(cl)).residency_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut clock_residency = { {
}
(((((((((*(residency)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) }; residency = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(residency)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cl)).residency_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = total_time_us; let __nv = __old.wrapping_add((*(residency)).total_time_us); total_time_us = __nv; __nv };
        }
    }
    total_time_us = (if ((total_time_us) > ((0 as u64))) { total_time_us } else { (((1 as i32)) as u64) });
    {
        residency = { {
}
((((((((*((((&raw mut (*(cl)).residency_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut clock_residency = { {
}
(((((((((*(residency)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) }; residency = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(residency)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cl)).residency_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            {
                if (((msm_vidc_debug) & ((((66 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s clock rate [%llu] total %lluus residency %llu%%\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"print_residency_stats\0".as_ptr()) as *const u8), (*(cl)).name, (*(residency)).rate, (*(residency)).total_time_us, { let __a: u64 = (((((*(residency)).total_time_us).wrapping_mul((((100 as i32)) as u64)))).wrapping_add({ let __a: u64 = total_time_us; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); let __b: u64 = total_time_us; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
                }
            }
        }
    }
    return rc;
}

// source line 1196
unsafe extern "C" fn reset_residency_stats(mut core: *mut msm_vidc_core, mut cl: *mut clock_info) -> i32 {
    let mut residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut rc: i32 = (0 as i32);
    if (!((*(cl)).has_scaling)) {
        return (0 as i32);
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset %s residency stats\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"reset_residency_stats\0".as_ptr()) as *const u8), (*(cl)).name) };
        }
    }
    {
        residency = { {
}
((((((((*((((&raw mut (*(cl)).residency_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut clock_residency = { {
}
(((((((((*(residency)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) }; residency = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(residency)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cl)).residency_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(residency)).start_time_us = (0 as u64);
            (*(residency)).total_time_us = (0 as u64);
        }
    }
    residency = get_residency_stats(cl, (*(cl)).prev);
    if !(residency).is_null() {
        (*(residency)).start_time_us = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    return rc;
}

// source line 1223
unsafe extern "C" fn get_residency_stats(mut cl: *mut clock_info, mut rate: u64) -> *mut clock_residency {
    let mut residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(cl).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"get_residency_stats\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    }
    {
        residency = { {
}
((((((((*((((&raw mut (*(cl)).residency_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut clock_residency = { {
}
(((((((((*(residency)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut clock_residency) }; residency = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(residency)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(cl)).residency_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(residency)).rate) == (rate)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return (if (((found) as i32)) != 0 { residency } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency) });
}

// source line 1243
unsafe extern "C" fn __update_residency_stats(mut core: *mut msm_vidc_core, mut cl: *mut clock_info, mut rate: u64) -> i32 {
    let mut cur_residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut prev_residency: *mut clock_residency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_residency);
    let mut cur_time_us: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    if (!((((msm_vidc_debug) & ((((66 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (!((*(cl)).has_scaling)) {
        return (0 as i32);
    }
    if ((rate) == ((*(cl)).prev)) {
        return (0 as i32);
    }
    cur_time_us = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    prev_residency = get_residency_stats(cl, (*(cl)).prev);
    if !(prev_residency).is_null() {
        if ((*(prev_residency)).start_time_us) != 0 {
            { let __lp = ((&raw mut (*(prev_residency)).total_time_us)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((cur_time_us).wrapping_sub((*(prev_residency)).start_time_us))); *__lp = __nv; __nv };
        }
        (*(prev_residency)).start_time_us = (0 as u64);
    }
    if ((rate) == ((0 as u64))) {
        return (0 as i32);
    }
    cur_residency = get_residency_stats(cl, rate);
    if (!(!(cur_residency).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: entry not found. rate %llu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__update_residency_stats\0".as_ptr()) as *const u8), rate) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(cur_residency)).start_time_us = cur_time_us;
    return rc;
}

// source line 1293
unsafe extern "C" fn __set_clk_rate(mut core: *mut msm_vidc_core, mut cl: *mut clock_info, mut rate: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    __update_residency_stats(core, cl, rate);
    if ((rate) == ((*(cl)).prev)) {
        return (0 as i32);
    }
    {
        if (((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Scaling clock %s to %llu, prev %llu\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(cl)).name, rate, (*(cl)).prev) };
        }
    }
    rc = clk_set_rate((*(cl)).clk, rate);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to set clock rate %llu %s: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_clk_rate\0".as_ptr()) as *const u8), rate, (*(cl)).name, rc) };
            }
        }
        return rc;
    }
    (*(cl)).prev = rate;
    return rc;
}

// source line 1320
unsafe extern "C" fn __set_clocks(mut core: *mut msm_vidc_core, mut freq: u64) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    rc = __opp_set_rate(core, freq);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: opp setrate failed %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__set_clocks\0".as_ptr()) as *const u8), freq) };
            }
        }
        return rc;
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (*(cl)).has_scaling {
                rc = __set_clk_rate(core, cl, freq);
                if (rc) != 0 {
                    return rc;
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1345
unsafe extern "C" fn __disable_unprepare_clock(mut core: *mut msm_vidc_core, mut clk_name: *const u8) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut found: bool = false;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    found = ((0 as i32)) != 0;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (!(!((*(cl)).clk).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid clock %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_unprepare_clock\0".as_ptr()) as *const u8), (*(cl)).name) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (strcmp((*(cl)).name, clk_name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            clk_disable_unprepare((*(cl)).clk);
            if (*(cl)).has_scaling {
                __set_clk_rate(core, cl, (0 as u64));
            }
            (*(cl)).prev = (0 as u64);
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock %s disable unprepared\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_unprepare_clock\0".as_ptr()) as *const u8), (*(cl)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock %s not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__disable_unprepare_clock\0".as_ptr()) as *const u8), clk_name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1378
unsafe extern "C" fn __prepare_enable_clock(mut core: *mut msm_vidc_core, mut clk_name: *const u8) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut rate: u64 = (0 as u64);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (!(!((*(cl)).clk).is_null())) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid clock\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_enable_clock\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (strcmp((*(cl)).name, clk_name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            if (*(cl)).has_scaling {
                reset_residency_stats(core, cl);
                rate = ((clk_round_rate((*(cl)).clk, (0 as u64))) as u64);
                rate = { let __a: u64 = rate; let __b: u64 = (((3 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                __set_clk_rate(core, cl, rate);
            }
            rc = clk_prepare_enable((*(cl)).clk);
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to enable clock %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_enable_clock\0".as_ptr()) as *const u8), (*(cl)).name) };
                    }
                }
                return rc;
            }
            if (!(__clk_is_enabled((*(cl)).clk))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock %s not enabled\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_enable_clock\0".as_ptr()) as *const u8), (*(cl)).name) };
                    }
                }
                clk_disable_unprepare((*(cl)).clk);
                if (*(cl)).has_scaling {
                    __set_clk_rate(core, cl, (0 as u64));
                }
                return ((22 as i32)).wrapping_neg();
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock %s prepare enabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_enable_clock\0".as_ptr()) as *const u8), (*(cl)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: clock %s not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__prepare_enable_clock\0".as_ptr()) as *const u8), clk_name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1441
unsafe extern "C" fn __init_resources(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __init_register_base(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_irq(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_bus(core);
    if (rc) != 0 {
        return rc;
    }
    rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).gdsc_init).is_some())) { (((*((*(core)).res_ops)).gdsc_init).unwrap_unchecked())(core) } else { (0 as i32) });
    if (rc) != 0 {
        return rc;
    }
    rc = __init_clocks(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_reset_clocks(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_subcaches(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_freq_table(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_context_banks(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __init_device_region(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __register_mmrm(core);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1492
unsafe extern "C" fn __reset_control_acquire_name(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut found: bool = ((0 as i32)) != 0;
    let mut cnt: u32 = (0 as u32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            if (!((*(rcinfo)).exclusive_release)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unsupported reset control (%s), exclusive %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8), name, (((*(rcinfo)).exclusive_release) as i32)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            found = ((1 as i32)) != 0;
            '__kf_loop_2: loop {
                '__kf_dw_2: {
                    rc = reset_control_acquire((*(rcinfo)).rst);
                    if (!((rc) != 0)) {
                        break '__kf_loop_2;
                    }
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire video_xo_reset control, count %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8), count) };
                        }
                    }
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                    usleep_range((((1000 as i32)) as u64), (((1500 as i32)) as u64));
                }
                if !(((count) < ((1000 as i32)))) { break '__kf_loop_2; }
            }
            if ((count) >= ((1000 as i32))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: timeout acquiring video_xo_reset\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                {
                    {
                        {
                            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: bug on\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                            }
                        }
                        {
                            {
                                __kabi_asm_msm_video_resources_8();
                                {
                                    {
                                    }
                                    core::hint::unreachable_unchecked();
                                }
                            }
                        }
                    }
                }
            }
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to acquire reset control (%s), rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                }
            } else {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: acquire reset control (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset control (%s) not found but returning success\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_acquire_name\0".as_ptr()) as *const u8), name) };
            }
        }
        rc = (0 as i32);
    }
    return rc;
}

// source line 1554
unsafe extern "C" fn __reset_control_release_name(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut found: bool = ((0 as i32)) != 0;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            if (!((*(rcinfo)).exclusive_release)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unsupported reset control (%s), exclusive %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_release_name\0".as_ptr()) as *const u8), name, (((*(rcinfo)).exclusive_release) as i32)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            found = ((1 as i32)) != 0;
            reset_control_release((*(rcinfo)).rst);
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: release reset control (%s) failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_release_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            } else {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: release reset control (%s) done\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_release_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset control (%s) not found but returning success\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_release_name\0".as_ptr()) as *const u8), name) };
            }
        }
        rc = (0 as i32);
    }
    return rc;
}

// source line 1601
unsafe extern "C" fn __reset_control_assert_name(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut found: bool = ((0 as i32)) != 0;
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            rc = reset_control_assert((*(rcinfo)).rst);
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to assert reset control (%s), rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                }
            } else {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert reset control (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert_name\0".as_ptr()) as *const u8), name) };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1632
unsafe extern "C" fn __reset_control_deassert_name(mut core: *mut msm_vidc_core, mut name: *const u8) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut found: bool = ((0 as i32)) != 0;
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            if (strcmp((*(rcinfo)).name, name)) != 0 {
                continue '__kf_loop_1;
            }
            found = ((1 as i32)) != 0;
            rc = reset_control_deassert((*(rcinfo)).rst);
            if (rc) != 0 {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert reset control for (%s) failed, rc %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                }
            } else {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert reset control (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
            break '__kf_loop_1;
        }
    }
    if (!(found)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: reset control (%s) not found\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_deassert_name\0".as_ptr()) as *const u8), name) };
            }
        }
        rc = ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1662
unsafe extern "C" fn __reset_control_deassert(mut core: *mut msm_vidc_core) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
            rc = reset_control_deassert((*(rcinfo)).rst);
            if (rc) != 0 {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert reset control failed. rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_deassert\0".as_ptr()) as *const u8), rc) };
                    }
                }
                continue '__kf_loop_1;
            }
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert reset control %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_deassert\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
        }
    }
    return rc;
}

// source line 1681
unsafe extern "C" fn __reset_control_assert(mut core: *mut msm_vidc_core) -> i32 {
    let mut rcinfo: *mut reset_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
    let mut rc: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut rcnt: i32 = 0 as i32;
    '__lbl_deassert_reset_control: {
        rcinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reset_info);
        rc = (0 as i32);
        cnt = (0 as i32);
        rcnt = (0 as i32);
        {
            cnt = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((((cnt) as u32)) < ((*(core)).reset_tbl_count))) { break '__kf_loop_1; }
                rcinfo = (((((*(core)).reset_tbl).wrapping_offset((cnt) as isize))) as *mut reset_info);
                if (!(!((*(rcinfo)).rst).is_null())) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid reset clock %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = reset_control_assert((*(rcinfo)).rst);
                if (rc) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to assert reset control %s, rc = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert\0".as_ptr()) as *const u8), (*(rcinfo)).name, rc) };
                        }
                    }
                    break '__lbl_deassert_reset_control;
                }
                { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: assert reset control %s, count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert\0".as_ptr()) as *const u8), (*(rcinfo)).name, cnt) };
                    }
                }
                usleep_range((((1000 as i32)) as u64), (((1100 as i32)) as u64));
            }
        }
        return rc;
    } // label: deassert_reset_control
    {
        rcnt = cnt;
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = rcnt; let __nv = (__old).wrapping_sub(1); rcnt = __nv; __nv }; }
            if !(((rcnt) > ((0 as i32)))) { break '__kf_loop_2; }
            rcinfo = (((((*(core)).reset_tbl).wrapping_offset((((rcnt).wrapping_sub((1 as i32)))) as isize))) as *mut reset_info);
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deassert reset control %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"__reset_control_assert\0".as_ptr()) as *const u8), (*(rcinfo)).name) };
                }
            }
            reset_control_deassert((*(rcinfo)).rst);
        }
    }
    return rc;
    0 as i32
}

// source line 1716
unsafe extern "C" fn __reset_ahb2axi_bridge(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __reset_control_assert(core);
    if (rc) != 0 {
        return rc;
    }
    rc = __reset_control_deassert(core);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1731
unsafe extern "C" fn __print_clock_residency_stats(mut core: *mut msm_vidc_core) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (!((*(cl)).has_scaling)) {
                continue '__kf_loop_1;
            }
            __update_residency_stats(core, cl, (0 as u64));
            print_residency_stats(core, cl);
        }
    }
    return rc;
}

// source line 1756
unsafe extern "C" fn __reset_clock_residency_stats(mut core: *mut msm_vidc_core) -> i32 {
    let mut cl: *mut clock_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clock_info);
    let mut cnt: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).clock_tbl_count))) { break '__kf_loop_1; }
            cl = (((((*(core)).clock_tbl).wrapping_offset((cnt) as isize))) as *mut clock_info);
            if (!((*(cl)).has_scaling)) {
                continue '__kf_loop_1;
            }
            reset_residency_stats(core, cl);
        }
    }
    return rc;
}

// source line 1797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_resources_ops() -> *const msm_vidc_resources_ops {
    return (((&raw const (res_ops))) as *const msm_vidc_resources_ops);
}

