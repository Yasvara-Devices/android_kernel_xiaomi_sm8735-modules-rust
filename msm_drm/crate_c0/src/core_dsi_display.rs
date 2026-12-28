// ===========================================================================
// LAYER 1: Module Core Logic — dsi_display
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_display.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t115_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_msm_drm_c0_t115_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut dbgfs_tx_cmd_buf: [u8; 4096] = [0 as u8; 4096];
    pub static mut dsi_display_primary: [u8; 512] = [0 as u8; 512];
    pub static mut dsi_display_secondary: [u8; 512] = [0 as u8; 512];
    pub static mut boot_displays: [dsi_display_boot_param; 2] = unsafe { { let mut __init: [dsi_display_boot_param; 2] = core::mem::zeroed();
__init[0].boot_param = (((&raw mut (dsi_display_primary))) as *mut u8);
__init[1].boot_param = (((&raw mut (dsi_display_secondary))) as *mut u8);
__init } };
    pub static dsi_display_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 100u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 105u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 100u8;
__init[0].compatible[10] = 105u8;
__init[0].compatible[11] = 115u8;
__init[0].compatible[12] = 112u8;
__init[0].compatible[13] = 108u8;
__init[0].compatible[14] = 97u8;
__init[0].compatible[15] = 121u8;
__init } };
    pub static dump_info_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(debugfs_dump_info_read);
__init } };
    pub static misr_data_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(debugfs_misr_read);
__init.write = Some(debugfs_misr_setup);
__init } };
    pub static esd_trigger_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(debugfs_esd_trigger_check);
__init } };
    pub static esd_check_mode_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(debugfs_alter_esd_check_mode);
__init.read = Some(debugfs_read_esd_check_mode);
__init } };
    pub static dsi_command_scheduling_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(debugfs_update_cmd_scheduling_params);
__init.read = Some(debugfs_read_cmd_scheduling_params);
__init } };
    pub static mut dsi_host_ops: mipi_dsi_host_ops = unsafe { { let mut __init: mipi_dsi_host_ops = core::mem::zeroed();
__init.attach = Some(dsi_host_attach);
__init.detach = Some(dsi_host_detach);
__init.transfer = Some(dsi_host_transfer);
__init } };
    pub static dsi_display_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(dsi_display_bind);
__init.unbind = Some(dsi_display_unbind);
__init } };
    pub static mut dsi_display_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(dsi_display_dev_probe);
__init.remove = Some(dsi_display_dev_remove);
__init.driver.name = ((b"msm-dsi-display\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (dsi_display_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
    pub static mut dsi_host_ext_ops: mipi_dsi_host_ops = unsafe { { let mut __init: mipi_dsi_host_ops = core::mem::zeroed();
__init.attach = Some(dsi_host_ext_attach);
__init.detach = Some(dsi_host_detach);
__init.transfer = Some(dsi_host_transfer);
__init } };
    pub static __param_string_dsi_display0: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (dsi_display_primary))) as *mut u8);
__init } };
    pub static __param_str_dsi_display0: [u8; 13] = [100u8, 115u8, 105u8, 95u8, 100u8, 105u8, 115u8, 112u8, 108u8, 97u8, 121u8, 48u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_dsi_display0: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_dsi_display0))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_dsi_display0))) as *const kparam_string));
__init } };
    pub static __param_string_dsi_display1: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (dsi_display_secondary))) as *mut u8);
__init } };
    pub static __param_str_dsi_display1: [u8; 13] = [100u8, 115u8, 105u8, 95u8, 100u8, 105u8, 115u8, 112u8, 108u8, 97u8, 121u8, 49u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_dsi_display1: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_dsi_display1))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_dsi_display1))) as *const kparam_string));
__init } };
}
pub use __globals::dbgfs_tx_cmd_buf;
use __globals::dsi_display_primary;
use __globals::dsi_display_secondary;
use __globals::boot_displays;
use __globals::dsi_display_dt_match;
use __globals::dump_info_fops;
use __globals::misr_data_fops;
use __globals::esd_trigger_fops;
use __globals::esd_check_mode_fops;
use __globals::dsi_command_scheduling_fops;
use __globals::dsi_host_ops;
use __globals::dsi_display_comp_ops;
use __globals::dsi_display_driver;
use __globals::dsi_host_ext_ops;
use __globals::__param_string_dsi_display0;
use __globals::__param_str_dsi_display0;
use __globals::__param_dsi_display0;
use __globals::__param_string_dsi_display1;
use __globals::__param_str_dsi_display1;
use __globals::__param_dsi_display1;

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_cmdline_panel_info(mut display: *mut dsi_display) -> *mut u8 {
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buffer_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pname: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut panel_info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut index: i32 = 0 as i32;
    '__lbl_exit: {
        buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buffer_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        pname = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        index = (0 as i32);
        if (!(!(display).is_null())) {
            { {
}
_printk(((b"\x013Invalid params\n\0".as_ptr()) as *const u8)) };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            index = (0 as i32);
        } else {
            if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                index = (1 as i32);
            } else {
                { {
}
_printk(((b"\x013Invalid display_type params\n\0".as_ptr()) as *const u8)) };
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        }
        buffer = kstrdup(((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((index) as isize))).boot_param) as *const u8), (3264 as u32));
        if (!(!(buffer).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        buffer_dup = buffer;
        buffer = strrchr(((buffer) as *const u8), (44 as i32));
        if ((!(buffer).is_null()) && (((((*(buffer))) as i32)) != 0)) {
            pname = { let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __nv };
        } else {
            break '__lbl_exit;
        }
        buffer = strrchr(((pname) as *const u8), (58 as i32));
        if !(buffer).is_null() {
            (*(buffer)) = (0 as u8);
        }
        panel_info = kstrdup(((pname) as *const u8), (3264 as u32));
    } // label: exit
    kfree(((buffer_dup) as *const core::ffi::c_void));
    return panel_info;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_skip_op_required(mut display: *mut dsi_display) -> bool {
    if (!(!(display).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((((((*(display)).is_cont_splash_enabled) as i32)) != 0) || (((((*(display)).trusted_vm_env) as i32)) != 0));
}

// source line 136
unsafe extern "C" fn is_sim_panel(mut display: *mut dsi_display) -> bool {
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        return ((0 as i32)) != 0;
    }
    return ((((((*((*(display)).panel)).te_using_watchdog_timer) as i32)) != 0) || (((((*((*(display)).panel)).panel_ack_disabled) as i32)) != 0));
}

// source line 145
unsafe extern "C" fn phy_pll_bypass(mut display: *mut dsi_display) -> bool {
    return ((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))).phy)).hw).phy_pll_bypass;
}

// source line 150
unsafe extern "C" fn dsi_display_mask_ctrl_error_interrupts(mut display: *mut dsi_display, mut mask: u32, mut enable: bool) {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!(ctrl).is_null()))) || ((!(!((*(ctrl)).ctrl).is_null())))) {
                continue '__kf_loop_1;
            }
            mutex_lock((((&raw mut (*((*(ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
            dsi_ctrl_mask_error_status_interrupts((*(ctrl)).ctrl, mask, enable);
            mutex_unlock((((&raw mut (*((*(ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
        }
    }
}

// source line 172
unsafe extern "C" fn dsi_display_config_clk_gating(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut mctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut clk_selection: u32 = 0 as u32;
    let mut default_clk_select: u32 = (((5 as i32)) as u32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((*((*(display)).panel)).host_config).force_hs_clk_lane {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: no dsi clock gating for continuous clock mode\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    mctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    if (!(!(mctrl).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid controller\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    clk_selection = (*(display)).clk_gating_config;
    if (!(enable)) {
        clk_selection = (((7 as i32)) as u32);
    } else {
        if (((!((clk_selection) != 0))) || (((clk_selection) > ((((8 as i32)) as u32))))) {
            clk_selection = default_clk_select;
        } else {
            if ((clk_selection) == ((((8 as i32)) as u32))) {
                clk_selection = (0 as u32);
            }
        }
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s clock gating Byte:%s Pixel:%s PHY:%s\n\0".as_ptr()) as *const u8), (if (((enable) as i32)) != 0 { ((b"Enabling\0".as_ptr()) as *mut u8) } else { ((b"Disabling\0".as_ptr()) as *mut u8) }), (if (((clk_selection) & ((((2 as i32)) as u32)))) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) }), (if (((clk_selection) & ((((1 as i32)) as u32)))) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) }), (if (((clk_selection) & ((((4 as i32)) as u32)))) != 0 { ((b"yes\0".as_ptr()) as *mut u8) } else { ((b"no\0".as_ptr()) as *mut u8) }));
    rc = dsi_ctrl_config_clk_gating((*(mctrl)).ctrl, enable, clk_selection);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to %s clk gating for clocks %d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), clk_selection, rc);
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (mctrl)))) {
                continue '__kf_loop_1;
            }
            { let __old = clk_selection; let __nv = (__old & ((((!((4 as i32)))) as u32))); clk_selection = __nv; __nv };
            rc = dsi_ctrl_config_clk_gating((*(ctrl)).ctrl, enable, clk_selection);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to %s clk gating for clocks %d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, (if (((enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }), clk_selection, rc);
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 243
unsafe extern "C" fn dsi_display_set_ctrl_esd_check_flag(mut display: *mut dsi_display, mut enable: bool) {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!(ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            (*((*(ctrl)).ctrl)).esd_check_underway = enable;
        }
    }
}

// source line 260
unsafe extern "C" fn dsi_display_ctrl_irq_update(mut display: *mut dsi_display, mut en: bool) {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!(ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_ctrl_irq_update((*(ctrl)).ctrl, en);
        }
    }
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_rect_intersect(mut r1: *const dsi_rect, mut r2: *const dsi_rect, mut result: *mut dsi_rect) {
    let mut l: i32 = 0 as i32;
    let mut t: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    let mut b: i32 = 0 as i32;
    if (((((!(!(r1).is_null()))) || ((!(!(r2).is_null()))))) || ((!(!(result).is_null())))) {
        return;
    }
    l = { let mut __UNIQUE_ID_x__751: u16 = (*(r1)).x;
let mut __UNIQUE_ID_y__752: u16 = (*(r2)).x;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__751) as i32)) > (((__UNIQUE_ID_y__752) as i32))) { ((__UNIQUE_ID_x__751) as i32) } else { ((__UNIQUE_ID_y__752) as i32) }) };
    t = { let mut __UNIQUE_ID_x__754: u16 = (*(r1)).y;
let mut __UNIQUE_ID_y__755: u16 = (*(r2)).y;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__754) as i32)) > (((__UNIQUE_ID_y__755) as i32))) { ((__UNIQUE_ID_x__754) as i32) } else { ((__UNIQUE_ID_y__755) as i32) }) };
    r = { let mut __UNIQUE_ID_x__757: i32 = (((((*(r1)).x) as i32)).wrapping_add((((*(r1)).w) as i32)));
let mut __UNIQUE_ID_y__758: i32 = (((((*(r2)).x) as i32)).wrapping_add((((*(r2)).w) as i32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__757) < (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
    b = { let mut __UNIQUE_ID_x__760: i32 = (((((*(r1)).y) as i32)).wrapping_add((((*(r1)).h) as i32)));
let mut __UNIQUE_ID_y__761: i32 = (((((*(r2)).y) as i32)).wrapping_add((((*(r2)).h) as i32)));
{
    {
    }
}
(if ((__UNIQUE_ID_x__760) < (__UNIQUE_ID_y__761)) { __UNIQUE_ID_x__760 } else { __UNIQUE_ID_y__761 }) };
    if ((((r) <= (l))) || (((b) <= (t)))) {
        memset(((result) as *mut core::ffi::c_void), (0 as i32), (8u64));
    } else {
        (*(result)).x = ((l) as u16);
        (*(result)).y = ((t) as u16);
        (*(result)).w = ((((r).wrapping_sub(l))) as u16);
        (*(result)).h = ((((b).wrapping_sub(t))) as u16);
    }
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_backlight(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut bl_lvl: u32) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut bl_scale: u32 = 0 as u32;
    let mut bl_scale_sv: u32 = 0 as u32;
    let mut bl_temp: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        dsi_display = ((display) as *mut dsi_display);
        rc = (0 as i32);
        if ((((dsi_display) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display)))) || ((((*(dsi_display)).panel) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel))))) {
            return ((22 as i32)).wrapping_neg();
        }
        panel = (*(dsi_display)).panel;
        mutex_lock((((&raw mut ((*(panel)).mi_cfg).doze_lock)) as *mut mutex));
        if (((((((((*(panel)).mi_cfg).sf_set_doze_brightness) as i32)) != 0) && ((!((((*(panel)).mi_cfg).fullscreen_aod_status) != 0))))) && ((((((*((*(dsi_display)).panel)).power_mode) == ((1 as i32)))) || ((((*((*(dsi_display)).panel)).power_mode) == ((2 as i32))))))) {
            if ((((((((*(panel)).mi_cfg).fp_unlock_success) as i32)) == ((1 as i32)))) || (((bl_lvl) == ((0 as u32))))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: fp_unlock_success or set bl 0 in doze,skip set backlight\0".as_ptr()) as *const u8));
                mutex_unlock((((&raw mut ((*(panel)).mi_cfg).doze_lock)) as *mut mutex));
                return (0 as i32);
            }
            ((*(panel)).mi_cfg).last_bl_level = bl_lvl;
            rc = mi_dsi_panel_set_doze_brightness(panel, (((if ((bl_lvl) > ((((150 as i32)) as u32))) { (1 as i32) } else { (2 as i32) })) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set doze brightness\n\0".as_ptr()) as *const u8));
            }
            mutex_unlock((((&raw mut ((*(panel)).mi_cfg).doze_lock)) as *mut mutex));
            return rc;
        }
        mutex_unlock((((&raw mut ((*(panel)).mi_cfg).doze_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!(dsi_panel_initialized(panel))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ((*(panel)).bl_config).bl_level = bl_lvl;
        bl_scale = ((*(panel)).bl_config).bl_scale;
        bl_temp = (({ let __a: u32 = ((bl_lvl).wrapping_mul(bl_scale)); let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        bl_scale_sv = ((*(panel)).bl_config).bl_scale_sv;
        bl_temp = (({ let __a: u32 = ((((bl_temp) as u32)).wrapping_mul(bl_scale_sv)); let __b: u32 = (((65535 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        if ((((((bl_temp) != ((0 as u64)))) && (!(((*(panel)).bl_config).dimming_bl_lut).is_null()))) && (((bl_temp) < ((((*(((*(panel)).bl_config).dimming_bl_lut)).length) as u64))))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: before dimming bl_temp = %llu, after dimming bl_temp = %u\n\0".as_ptr()) as *const u8), bl_temp, (*((((&raw mut (*(((*(panel)).bl_config).dimming_bl_lut)).mapped_bl)) as *mut u32)).wrapping_offset((bl_temp) as isize)));
            bl_temp = (((*((((&raw mut (*(((*(panel)).bl_config).dimming_bl_lut)).mapped_bl)) as *mut u32)).wrapping_offset((bl_temp) as isize))) as u64);
        }
        if ((bl_temp) > (((((*(panel)).bl_config).bl_max_level) as u64))) {
            bl_temp = ((((*(panel)).bl_config).bl_max_level) as u64);
        }
        if (((bl_temp) != 0) && (((bl_temp) < (((((*(panel)).bl_config).bl_min_level) as u64))))) {
            bl_temp = ((((*(panel)).bl_config).bl_min_level) as u64);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: bl_scale = %u, bl_scale_sv = %u, bl_lvl = %u\n\0".as_ptr()) as *const u8), bl_scale, bl_scale_sv, ((bl_temp) as u32));
        rc = dsi_panel_set_backlight(panel, ((bl_temp) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to set backlight\n\0".as_ptr()) as *const u8));
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 386
unsafe extern "C" fn dsi_display_cmd_engine_enable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    '__lbl_done: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            skip_op = (*(display)).trusted_vm_env;
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
            mutex_lock((((&raw mut (*((*(m_ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
            rc = dsi_ctrl_set_cmd_engine_state((*(m_ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] enable mcmd engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                break '__lbl_done;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_ctrl_set_cmd_engine_state((*(ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] enable cmd engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                        break '__lbl_error_disable_master;
                    }
                }
            }
            break '__lbl_done;
        } // label: error_disable_master
        dsi_ctrl_set_cmd_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
    } // label: done
    mutex_unlock((((&raw mut (*((*(m_ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 428
unsafe extern "C" fn dsi_display_cmd_engine_disable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = (*(display)).trusted_vm_env;
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    mutex_lock((((&raw mut (*((*(m_ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_ctrl_set_cmd_engine_state((*(ctrl)).ctrl, (0 as u32), skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable cmd engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
            }
        }
    }
    rc = dsi_ctrl_set_cmd_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable mcmd engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
    }
    mutex_unlock((((&raw mut (*((*(m_ctrl)).ctrl)).ctrl_lock)) as *mut mutex));
    return rc;
}

// source line 461
unsafe extern "C" fn dsi_display_aspace_cb_locked(mut cb_data: *mut core::ffi::c_void, mut is_detach: bool) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut rc: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    '__lbl_end: {
        if (!(!(cb_data).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: aspace cb called with invalid cb_data\n\0".as_ptr()) as *const u8));
            return;
        }
        display = ((cb_data) as *mut dsi_display);
        dsi_panel_acquire_panel_lock((*(display)).panel);
        if is_detach {
            (*(display)).cmd_buffer_iova = (0 as u64);
            msm_gem_put_vaddr((*(display)).tx_cmd_buf);
            msm_gem_vunmap((*(display)).tx_cmd_buf, (0 as u32));
        } else {
            rc = msm_gem_get_iova((*(display)).tx_cmd_buf, (*(display)).aspace, (((&raw mut (*(display)).cmd_buffer_iova)) as *mut u64));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get the iova rc %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_end;
            }
            (*(display)).vaddr = msm_gem_get_vaddr((*(display)).tx_cmd_buf);
            if IS_ERR_OR_NULL((((*(display)).vaddr) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get va rc %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_end;
            }
        }
        {
            cnt = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((((((cnt) as u32)) < ((*(display)).ctrl_count))) && (((cnt) < ((2 as i32)))))) { break '__kf_loop_1; }
                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((cnt) as isize))) as *mut dsi_display_ctrl);
                (*((*(display_ctrl)).ctrl)).cmd_buffer_size = (*(display)).cmd_buffer_size;
                (*((*(display_ctrl)).ctrl)).cmd_buffer_iova = (((*(display)).cmd_buffer_iova) as u32);
                (*((*(display_ctrl)).ctrl)).vaddr = (*(display)).vaddr;
                (*((*(display_ctrl)).ctrl)).secure_mode = is_detach;
            }
        }
    } // label: end
    dsi_panel_release_panel_lock((*(display)).panel);
}

// source line 517
unsafe extern "C" fn dsi_display_panel_te_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut display: *mut dsi_display = ((data) as *mut dsi_display);
    if (!(!(display).is_null())) {
        return (((1 as i32)) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_panel_te_irq_handler\0".as_ptr()) as *const u8), (529 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
    complete_all((((&raw mut (*(display)).esd_te_gate)) as *mut completion));
    return (((1 as i32)) as u32);
}

// source line 534
unsafe extern "C" fn dsi_display_change_te_irq_status(mut display: *mut dsi_display, mut enable: bool) {
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return;
    }
    if (((((enable) as i32)) != 0) && ((!((*(display)).is_te_irq_enabled)))) {
        enable_irq(((gpio_to_irq((((*(display)).disp_te_gpio) as u32))) as u32));
        (*(display)).is_te_irq_enabled = ((1 as i32)) != 0;
    } else {
        if (((!(enable))) && (((((*(display)).is_te_irq_enabled) as i32)) != 0)) {
            disable_irq(((gpio_to_irq((((*(display)).disp_te_gpio) as u32))) as u32));
            (*(display)).is_te_irq_enabled = ((0 as i32)) != 0;
        }
    }
}

// source line 552
unsafe extern "C" fn dsi_display_register_te_irq(mut display: *mut dsi_display) {
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut te_irq: u32 = 0 as u32;
    let mut tlmm_gpio_cfg: u32 = 0 as u32;
    let mut te_res: resource = core::mem::zeroed::<resource>();
    '__lbl_error: {
        rc = (0 as i32);
        pdev = (*(display)).pdev;
        if (!(!(pdev).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid platform device\n\0".as_ptr()) as *const u8));
            return;
        }
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        if (!(!(dev).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid device\n\0".as_ptr()) as *const u8));
            return;
        }
        if (*(display)).trusted_vm_env {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: GPIO's are not enabled in trusted VM\n\0".as_ptr()) as *const u8));
            return;
        }
        if (!(gpio_is_valid((*(display)).disp_te_gpio))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        init_completion((((&raw mut (*(display)).esd_te_gate)) as *mut completion));
        te_irq = ((gpio_to_irq((((*(display)).disp_te_gpio) as u32))) as u32);
        irq_set_status_flags(te_irq, (((524288 as i32)) as u64));
        rc = ((msm_gpio_get_pin_address((((*(display)).disp_te_gpio) as u32), (((&raw mut (te_res))) as *mut resource))) as i32);
        if (!((rc) != 0)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to get GPIO pin address\n\0".as_ptr()) as *const u8));
        }
        tlmm_gpio_cfg = readl_relaxed((((((devm_ioremap((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), (te_res).start, (((4 as i32)) as u64))) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        rc = devm_request_irq(dev, te_irq, Some(dsi_display_panel_te_irq_handler), (((2 as i32)) as u64), ((b"TE_GPIO\0".as_ptr()) as *const u8), ((display) as *mut core::ffi::c_void));
        writel_relaxed(tlmm_gpio_cfg, (((((devm_ioremap((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), (te_res).start, (((4 as i32)) as u64))) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: TE request_irq failed for ESD rc:%d\n\0".as_ptr()) as *const u8), rc);
            irq_clear_status_flags(te_irq, (((524288 as i32)) as u64));
            break '__lbl_error;
        }
        disable_irq(te_irq);
        (*(display)).is_te_irq_enabled = ((0 as i32)) != 0;
        return;
    } // label: error
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Unable to register for TE IRQ\n\0".as_ptr()) as *const u8));
    if ((((*((*(display)).panel)).esd_config).status_mode) == ((((2 as i32)) as u32))) {
        ((*((*(display)).panel)).esd_config).esd_enabled = ((0 as i32)) != 0;
    }
}

// source line 629
unsafe extern "C" fn dsi_host_alloc_cmd_tx_buffer(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        '__lbl_free_gem: {
            '__lbl_free_aspace_cb: {
                '__lbl_put_iova: {
                    rc = (0 as i32);
                    cnt = (0 as i32);
                    (*(display)).tx_cmd_buf = msm_gem_new((*(display)).drm_dev, (((4096 as i32)) as u32), (((262144 as i32)) as u32));
                    if (((*(display)).tx_cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to allocate cmd tx buf memory\n\0".as_ptr()) as *const u8));
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_error;
                    }
                    (*(display)).cmd_buffer_size = (((4096 as i32)) as u32);
                    (*(display)).aspace = msm_gem_smmu_address_space_get((*(display)).drm_dev, (0 as u32));
                    if ((__kforge_ptr_err((((*(display)).aspace) as *const core::ffi::c_void))) == (((((19 as i32)).wrapping_neg()) as i64))) {
                        (*(display)).aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: IOMMU not present, relying on VRAM\n\0".as_ptr()) as *const u8));
                    } else {
                        if IS_ERR_OR_NULL((((*(display)).aspace) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(display)).aspace) as *const core::ffi::c_void))) as i32);
                            (*(display)).aspace = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_address_space);
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get aspace %d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_free_gem;
                        } else {
                            if !((*(display)).aspace).is_null() {
                                rc = msm_gem_address_space_register_cb((*(display)).aspace, Some(dsi_display_aspace_cb_locked), ((display) as *mut core::ffi::c_void));
                                if (rc) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to register callback %d\n\0".as_ptr()) as *const u8), rc);
                                    break '__lbl_free_gem;
                                }
                            }
                        }
                    }
                    rc = msm_gem_get_iova((*(display)).tx_cmd_buf, (*(display)).aspace, (((&raw mut (*(display)).cmd_buffer_iova)) as *mut u64));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get the iova rc %d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_free_aspace_cb;
                    }
                    (*(display)).vaddr = msm_gem_get_vaddr((*(display)).tx_cmd_buf);
                    if IS_ERR_OR_NULL((((*(display)).vaddr) as *const core::ffi::c_void)) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get va rc %d\n\0".as_ptr()) as *const u8), rc);
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_put_iova;
                    }
                    {
                        cnt = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                            if !(((((((cnt) as u32)) < ((*(display)).ctrl_count))) && (((cnt) < ((2 as i32)))))) { break '__kf_loop_1; }
                            display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((cnt) as isize))) as *mut dsi_display_ctrl);
                            (*((*(display_ctrl)).ctrl)).cmd_buffer_size = (((4096 as i32)) as u32);
                            (*((*(display_ctrl)).ctrl)).cmd_buffer_iova = (((*(display)).cmd_buffer_iova) as u32);
                            (*((*(display_ctrl)).ctrl)).vaddr = (*(display)).vaddr;
                            (*((*(display_ctrl)).ctrl)).tx_cmd_buf = (*(display)).tx_cmd_buf;
                        }
                    }
                    return rc;
                } // label: put_iova
                msm_gem_put_iova((*(display)).tx_cmd_buf, (*(display)).aspace);
            } // label: free_aspace_cb
            msm_gem_address_space_unregister_cb((*(display)).aspace, Some(dsi_display_aspace_cb_locked), ((display) as *mut core::ffi::c_void));
        } // label: free_gem
        mutex_lock((((&raw mut (*((((*((*(display)).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
        msm_gem_free_object((*(display)).tx_cmd_buf);
        mutex_unlock((((&raw mut (*((((*((*(display)).drm_dev)).dev_private) as *mut msm_drm_private))).struct_mutex)) as *mut mutex));
    } // label: error
    return rc;
    0 as i32
}

// source line 706
unsafe extern "C" fn dsi_display_validate_reg_read(mut panel: *mut dsi_panel) -> bool {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut lenp: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut group: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    if (!(!(panel).is_null())) {
        return ((0 as i32)) != 0;
    }
    config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
    lenp = (({ let __kf_elvis = (*(config)).status_valid_params; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(config)).status_cmds_rlen } }) as *mut i32);
    count = ((((*(config)).status_cmd).count) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); len = __nv; __nv };
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
            if !(((((j) as u32)) < ((*(config)).groups))) { break '__kf_loop_2; }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((i) < (len))) { break '__kf_loop_3; }
                    if ((((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32)))) && ((((((*((*(config)).return_buf).wrapping_offset((i) as isize))) as u32)) >= ((*((*(config)).status_value).wrapping_offset((((group).wrapping_add(i))) as isize))))))) || (((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) != ((((4 as i32)) as u32)))) && ((((((*((*(config)).return_buf).wrapping_offset((i) as isize))) as u32)) != ((*((*(config)).status_value).wrapping_offset((((group).wrapping_add(i))) as isize)))))))) {
                        (0 as i32);
                        break '__kf_loop_3;
                    }
                }
            }
            if ((i) == (len)) {
                return ((1 as i32)) != 0;
            }
            { let __old = group; let __nv = __old.wrapping_add(len); group = __nv; __nv };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 754
unsafe extern "C" fn dsi_display_validate_reg_read_O3(mut panel: *mut dsi_panel) -> bool {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut lenp: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut group: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    if (!(!(panel).is_null())) {
        return ((0 as i32)) != 0;
    }
    config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
    lenp = (({ let __kf_elvis = (*(config)).status_valid_params; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(config)).status_cmds_rlen } }) as *mut i32);
    count = ((((*(config)).status_cmd).count) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); len = __nv; __nv };
        }
    }
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __nv }; }
            if !(((((j) as u32)) < ((*(config)).groups))) { break '__kf_loop_2; }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((i) < (len))) { break '__kf_loop_3; }
                    if ((((i) == ((0 as i32)))) && ((((((*((*(config)).return_buf).wrapping_offset((i) as isize))) as u32)) >= ((*((*(config)).status_value).wrapping_offset((((group).wrapping_add(i))) as isize)))))) {
                        (0 as i32);
                        break '__kf_loop_3;
                    } else {
                        if ((((i) >= ((1 as i32)))) && ((((((*((*(config)).return_buf).wrapping_offset((i) as isize))) as u32)) != ((*((*(config)).status_value).wrapping_offset((((group).wrapping_add(i))) as isize)))))) {
                            (0 as i32);
                            break '__kf_loop_3;
                        }
                    }
                }
            }
            if ((i) == (len)) {
                return ((1 as i32)) != 0;
            }
            { let __old = group; let __nv = __old.wrapping_add(len); group = __nv; __nv };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 794
unsafe extern "C" fn dsi_display_parse_demura_data(mut display: *mut dsi_display) {
    let mut rc: i32 = (0 as i32);
    (*(display)).panel_id = (((!((0 as i32)))) as u64);
    if !((*(display)).fw).is_null() {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: FW definition unsupported for Demura panel data\n\0".as_ptr()) as *const u8));
        return;
    }
    rc = of_property_read_u64(((((*((*(display)).pdev)).dev).of_node) as *const device_node), ((b"qcom,demura-panel-id\0".as_ptr()) as *const u8), (((&raw mut (*(display)).panel_id)) as *mut u64));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: No panel ID is present for this display\n\0".as_ptr()) as *const u8));
    } else {
        if (!(((*(display)).panel_id) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Dummy panel ID node present for this display\n\0".as_ptr()) as *const u8));
            (*(display)).panel_id = (((!((0 as i32)))) as u64);
        } else {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel id found: %llx\n\0".as_ptr()) as *const u8), (*(display)).panel_id);
        }
    }
}

// source line 816
unsafe extern "C" fn dsi_display_parse_te_data(mut display: *mut dsi_display) {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    pdev = (*(display)).pdev;
    if (!(!(pdev).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid platform device\n\0".as_ptr()) as *const u8));
        return;
    }
    dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    if (!(!(dev).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid platform device\n\0".as_ptr()) as *const u8));
        return;
    }
    (*(display)).disp_te_gpio = of_get_named_gpio((((*(dev)).of_node) as *const device_node), ((b"qcom,platform-te-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if !((*(display)).fw).is_null() {
        rc = dsi_parser_read_u32((((*(display)).parser_node) as *const device_node), ((b"qcom,panel-te-source\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    } else {
        rc = of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,panel-te-source\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    }
    if (((rc) != 0) || (((val) > ((((2 as i32)) as u32))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid vsync source selection\n\0".as_ptr()) as *const u8));
        val = (0 as u32);
    }
    (*(display)).te_source = val;
}

// source line 853
unsafe extern "C" fn dsi_display_set_cmd_tx_ctrl_flags(mut display: *mut dsi_display, mut cmd: *mut dsi_cmd_desc) {
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut mode_info: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut msg: *mut mipi_dsi_msg = (((&raw mut (*(cmd)).msg)) as *mut mipi_dsi_msg);
    let mut cmd_dma_fifo_size: u32 = 0 as u32;
    let mut flags: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    mode_info = (((&raw mut ((*(display)).config).video_timing)) as *mut dsi_mode_info);
    if (!(!((*(m_ctrl)).ctrl).is_null())) {
        return;
    }
    if (((*((*(m_ctrl)).ctrl)).version) >= ((((8 as i32)) as u32))) {
        cmd_dma_fifo_size = (((1024 as i32)) as u32);
    } else {
        cmd_dma_fifo_size = (((256 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            flags = (((32 as u64)) as u32);
            if (*((*(ctrl)).ctrl)).secure_mode {
                { let __old = flags; let __nv = (__old & ((((!((32 as u64)))) as u32))); flags = __nv; __nv };
                { let __old = flags; let __nv = (__old | ((((16 as u64)) as u32))); flags = __nv; __nv };
            } else {
                if (((((*(msg)).tx_len).wrapping_add((((4 as i32)) as u64)))) > (((cmd_dma_fifo_size) as u64))) {
                    { let __old = flags; let __nv = (__old | ((((128 as u64)) as u32))); flags = __nv; __nv };
                }
            }
            if (((((((*(display)).config).esync_enabled) as i32)) != 0) && ((!((((((flags) as u64)) & ((128 as u64)))) != 0)))) {
                { let __old = flags; let __nv = (__old | ((((4096 as u64)) as u32))); flags = __nv; __nv };
            } else {
                { let __old = flags; let __nv = (__old & ((((!((4096 as u64)))) as u32))); flags = __nv; __nv };
            }
            if (((!(((((((*(msg)).flags) as u64)) & ((128 as u64)))) != 0))) && ((((*(display)).ctrl_count) > ((((1 as i32)) as u32))))) {
                { let __old = flags; let __nv = (__old | ((((10 as u64)) as u32))); flags = __nv; __nv };
            }
            if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
                { let __old = flags; let __nv = (__old | ((((256 as u64)) as u32))); flags = __nv; __nv };
            } else {
                if ((((((*(msg)).flags) as u64)) & ((32 as u64)))) != 0 {
                    { let __old = flags; let __nv = (__old | ((((256 as u64)) as u32))); flags = __nv; __nv };
                }
                if (((((flags) as u64)) & ((2 as u64)))) != 0 {
                    { let __old = flags; let __nv = (__old | ((((256 as u64)) as u32))); flags = __nv; __nv };
                }
                if (!((*(display)).enabled)) {
                    { let __old = flags; let __nv = (__old & ((((!((256 as u64)))) as u32))); flags = __nv; __nv };
                }
            }
            if (((((!(((((((*(msg)).flags) as u64)) & ((64 as u64)))) != 0))) || ((((((flags) as u64)) & ((16 as u64)))) != 0))) || ((((((flags) as u64)) & ((128 as u64)))) != 0)) {
                { let __old = flags; let __nv = (__old | ((((64 as u64)) as u32))); flags = __nv; __nv };
            }
            if (*(display)).queue_cmd_waits {
                if (((((((!((((((flags) as u64)) & ((16 as u64)))) != 0))) && ((!((((((flags) as u64)) & ((128 as u64)))) != 0))))) && ((((*(cmd)).post_wait_ms) == ((0 as u32)))))) && ((!(((((((*(cmd)).ctrl_flags) as u64)) & ((1 as u64)))) != 0)))) {
                    { let __old = flags; let __nv = (__old | ((((512 as u64)) as u32))); flags = __nv; __nv };
                }
            }
            if ((((((*(msg)).flags) as u64)) & ((16 as u64)))) != 0 {
                { let __old = flags; let __nv = (__old | ((((512 as u64)) as u32))); flags = __nv; __nv };
            }
        }
    }
    { let __lp = ((&raw mut (*(cmd)).ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (flags)); *__lp = __nv; __nv };
}

// source line 955
unsafe extern "C" fn dsi_display_read_status(mut ctrl: *mut dsi_display_ctrl, mut display: *mut dsi_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut start: i32 = (0 as i32);
    let mut lenp: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut flags: u32 = (0 as u32);
    if (((((!(!((*(display)).panel).is_null()))) || ((!(!(ctrl).is_null()))))) || ((!(!((*(ctrl)).ctrl).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    panel = (*(display)).panel;
    if (!(dsi_ctrl_validate_host_state((*(ctrl)).ctrl))) {
        return (1 as i32);
    }
    if phy_pll_bypass(display) {
        return (0 as i32);
    }
    config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
    lenp = (({ let __kf_elvis = (*(config)).status_valid_params; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(config)).status_cmds_rlen } }) as *mut i32);
    count = ((((*(config)).status_cmd).count) as i32);
    cmds = ((*(config)).status_cmd).cmds;
    flags = (((1 as u64)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            memset((((*(config)).status_buf) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
            if ((((*(config)).status_cmd).state) == ((0 as u32))) {
                { let __lp = ((&raw mut (((*(cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u16))); *__lp = __nv; __nv };
            }
            { let __lp = ((&raw mut (((*(cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u16))); *__lp = __nv; __nv };
            (((*(cmds).wrapping_offset((i) as isize))).msg).rx_buf = (((*(config)).status_buf) as *mut core::ffi::c_void);
            (((*(cmds).wrapping_offset((i) as isize))).msg).rx_len = (((*((*(config)).status_cmds_rlen).wrapping_offset((i) as isize))) as u64);
            ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags = flags;
            dsi_display_set_cmd_tx_ctrl_flags(display, ((((cmds).wrapping_offset((i) as isize))) as *mut dsi_cmd_desc));
            rc = dsi_ctrl_transfer_prepare((*(ctrl)).ctrl, ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prepare for rx cmd transfer failed rc=%d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            rc = dsi_ctrl_cmd_transfer((*(ctrl)).ctrl, ((((cmds).wrapping_offset((i) as isize))) as *mut dsi_cmd_desc), ((0 as i32)) != 0);
            if ((rc) <= ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: rx cmd transfer failed rc=%d\n\0".as_ptr()) as *const u8), rc);
            } else {
                memcpy(((((*(config)).return_buf).wrapping_offset((start) as isize)) as *mut core::ffi::c_void), (((*(config)).status_buf) as *const core::ffi::c_void), (((*(lenp).wrapping_offset((i) as isize))) as u64));
                { let __old = start; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); start = __nv; __nv };
            }
            dsi_ctrl_transfer_unprepare((*(ctrl)).ctrl, ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags);
        }
    }
    return rc;
}

// source line 1019
unsafe extern "C" fn dsi_display_read_status_O3(mut ctrl: *mut dsi_display_ctrl, mut display: *mut dsi_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    let mut start: i32 = (0 as i32);
    let mut lenp: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut flags: u32 = (0 as u32);
    if (((((!(!((*(display)).panel).is_null()))) || ((!(!(ctrl).is_null()))))) || ((!(!((*(ctrl)).ctrl).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    panel = (*(display)).panel;
    if (!(dsi_ctrl_validate_host_state((*(ctrl)).ctrl))) {
        return (1 as i32);
    }
    if phy_pll_bypass(display) {
        return (0 as i32);
    }
    config = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
    lenp = (({ let __kf_elvis = (*(config)).status_valid_params; if !(__kf_elvis).is_null() { __kf_elvis } else { (*(config)).status_cmds_rlen } }) as *mut i32);
    count = ((((*(config)).status_cmd).count) as i32);
    cmds = ((*(config)).status_cmd).cmds;
    flags = (((1 as u64)) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            if ((((i) == ((1 as i32)))) && (((((*(config)).after_cmd).count) != ((0 as u32))))) {
                mi_dsi_panel_write_cmd_set((*(display)).panel, (((&raw mut (*(config)).after_cmd)) as *mut dsi_panel_cmd_set));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: wirte esd reg after command rc = %d\n\0".as_ptr()) as *const u8), rc);
            }
            memset((((*(config)).status_buf) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
            if ((((*(config)).status_cmd).state) == ((0 as u32))) {
                { let __lp = ((&raw mut (((*(cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u16))); *__lp = __nv; __nv };
            }
            { let __lp = ((&raw mut (((*(cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u16))); *__lp = __nv; __nv };
            (((*(cmds).wrapping_offset((i) as isize))).msg).rx_buf = (((*(config)).status_buf) as *mut core::ffi::c_void);
            (((*(cmds).wrapping_offset((i) as isize))).msg).rx_len = (((*((*(config)).status_cmds_rlen).wrapping_offset((i) as isize))) as u64);
            ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags = flags;
            dsi_display_set_cmd_tx_ctrl_flags(display, ((((cmds).wrapping_offset((i) as isize))) as *mut dsi_cmd_desc));
            rc = dsi_ctrl_transfer_prepare((*(ctrl)).ctrl, ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prepare for rx cmd transfer failed rc=%d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            rc = dsi_ctrl_cmd_transfer((*(ctrl)).ctrl, ((((cmds).wrapping_offset((i) as isize))) as *mut dsi_cmd_desc), ((0 as i32)) != 0);
            if ((rc) <= ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: rx cmd transfer failed rc=%d\n\0".as_ptr()) as *const u8), rc);
            } else {
                memcpy(((((*(config)).return_buf).wrapping_offset((start) as isize)) as *mut core::ffi::c_void), (((*(config)).status_buf) as *const core::ffi::c_void), (((*(lenp).wrapping_offset((i) as isize))) as u64));
                { let __old = start; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); start = __nv; __nv };
            }
            dsi_ctrl_transfer_unprepare((*(ctrl)).ctrl, ((*(cmds).wrapping_offset((i) as isize))).ctrl_flags);
        }
    }
    return rc;
}

// source line 1088
unsafe extern "C" fn dsi_display_validate_status(mut ctrl: *mut dsi_display_ctrl, mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if ((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((4 as i32)) as u32))) {
            rc = dsi_display_read_status_O3(ctrl, display);
        } else {
            rc = dsi_display_read_status(ctrl, display);
        }
        if ((rc) <= ((0 as i32))) {
            break '__lbl_exit;
        } else {
            if ((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((4 as i32)) as u32))) {
                rc = ((dsi_display_validate_reg_read_O3((*(display)).panel)) as i32);
            } else {
                rc = ((dsi_display_validate_reg_read((*(display)).panel)) as i32);
            }
            if (!((rc) != 0)) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1122
unsafe extern "C" fn dsi_display_status_reg_read(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_done: {
        rc = (0 as i32);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]:  ++\n\0".as_ptr()) as *const u8));
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
        if (((*(display)).tx_cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object))) {
            rc = dsi_host_alloc_cmd_tx_buffer(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate cmd tx buffer memory\n\0".as_ptr()) as *const u8));
                break '__lbl_done;
            }
        }
        rc = dsi_display_validate_status(m_ctrl, display);
        if ((rc) <= ((0 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] read status failed on master,rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_done;
        }
        if (!((*((*(display)).panel)).sync_broadcast_en)) {
            break '__lbl_done;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if ((ctrl) == (m_ctrl)) {
                    continue '__kf_loop_1;
                }
                rc = dsi_display_validate_status(ctrl, display);
                if ((rc) <= ((0 as i32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] read status failed on slave,rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_done;
                }
            }
        }
    } // label: done
    return rc;
    0 as i32
}

// source line 1166
unsafe extern "C" fn dsi_display_status_bta_request(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]:  ++\n\0".as_ptr()) as *const u8));
    return rc;
}

// source line 1176
unsafe extern "C" fn dsi_display_release_te_irq(mut display: *mut dsi_display) {
    let mut te_irq: i32 = (0 as i32);
    te_irq = gpio_to_irq((((*(display)).disp_te_gpio) as u32));
    if (te_irq) != 0 {
        free_irq(((te_irq) as u32), ((display) as *mut core::ffi::c_void));
    }
}

// source line 1185
unsafe extern "C" fn dsi_display_status_check_te(mut display: *mut dsi_display, mut rechecks: i32) -> i32 {
    let mut rc: i32 = (1 as i32);
    let mut i: i32 = (0 as i32);
    let mut esd_te_timeout: i32 = ((msecs_to_jiffies((((300 as i32)) as u32))) as i32);
    if (!((rechecks) != 0)) {
        return rc;
    }
    dsi_display_register_te_irq(display);
    dsi_display_change_te_irq_status(display, ((1 as i32)) != 0);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (rechecks))) { break '__kf_loop_1; }
            reinit_completion((((&raw mut (*(display)).esd_te_gate)) as *mut completion));
            if (!((wait_for_completion_timeout((((&raw mut (*(display)).esd_te_gate)) as *mut completion), ((esd_te_timeout) as u64))) != 0)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: TE check failed\n\0".as_ptr()) as *const u8));
                dsi_display_change_te_irq_status(display, ((0 as i32)) != 0);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    dsi_display_change_te_irq_status(display, ((0 as i32)) != 0);
    dsi_display_release_te_irq(display);
    return rc;
}

// source line 1219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_toggle_error_interrupt_status(mut display: *mut dsi_display, mut enable: bool) {
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_ctrl_toggle_error_interrupt_status((*(ctrl)).ctrl, enable);
        }
    }
}

// source line 1232
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_check_status(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut te_check_override: bool) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut esd: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut status_mode: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut te_rechecks: i32 = 0 as i32;
    '__lbl_release_panel_lock: {
        dsi_display = ((display) as *mut dsi_display);
        rc = (1 as i32);
        te_rechecks = (1 as i32);
        if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_check_status\0".as_ptr()) as *const u8), (0 as i32));
        panel = (*(dsi_display)).panel;
        dsi_panel_acquire_panel_lock(panel);
        if (!((*(panel)).panel_initialized)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Panel not initialized\n\0".as_ptr()) as *const u8));
            break '__lbl_release_panel_lock;
        }
        if (atomic_read((((((&raw mut (*(panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__lbl_release_panel_lock;
        }
        status_mode = ((*(panel)).esd_config).status_mode;
        if ((((status_mode) == ((((3 as i32)) as u32)))) || ((((is_sim_panel(((display) as *mut dsi_display))) as i32)) != 0)) {
            break '__lbl_release_panel_lock;
        }
        if ((status_mode) == ((((4 as i32)) as u32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_release_panel_lock;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_check_status\0".as_ptr()) as *const u8), (1273 as i32), ((-1i128) as i32), (4369 as i32), status_mode, ((te_check_override) as i32), (3235823343 as u32));
        if (((((te_check_override) as i32)) != 0) && ((((gpio_is_valid((*(dsi_display)).disp_te_gpio)) as i32)) != 0)) {
            status_mode = (((2 as i32)) as u32);
            te_rechecks = (5 as i32);
        }
        if ((((((*(dsi_display)).trusted_vm_env) as i32)) != 0) || ((((*(panel)).panel_mode) == ((((1 as i32)) as u32))))) {
            te_rechecks = (0 as i32);
        }
        dsi_display_set_ctrl_esd_check_flag(dsi_display, ((1 as i32)) != 0);
        dsi_display_clk_ctrl((*(dsi_display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
        dsi_display_toggle_error_interrupt_status(dsi_display, ((0 as i32)) != 0);
        if ((status_mode) == ((0 as u32))) {
            esd = (((&raw mut (*(panel)).esd_config)) as *mut drm_panel_esd_config);
            if ((((*(esd)).offset_cmd).count) != ((0 as u32))) {
                rc = mi_dsi_panel_write_cmd_set((*(dsi_display)).panel, (((&raw mut (*(esd)).offset_cmd)) as *mut dsi_panel_cmd_set));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: wirte esd reg offset command rc = %d\n\0".as_ptr()) as *const u8), rc);
            }
            rc = dsi_display_status_reg_read(dsi_display);
            if ((((*(esd)).after_cmd).count) != ((0 as u32))) {
                mi_dsi_panel_write_cmd_set((*(dsi_display)).panel, (((&raw mut (*(esd)).after_cmd)) as *mut dsi_panel_cmd_set));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: wirte esd reg after command rc = %d\n\0".as_ptr()) as *const u8), rc);
            }
        } else {
            if ((status_mode) == ((((1 as i32)) as u32))) {
                rc = dsi_display_status_bta_request(dsi_display);
            } else {
                if ((status_mode) == ((((2 as i32)) as u32))) {
                    rc = dsi_display_status_check_te(dsi_display, te_rechecks);
                    te_check_override = ((0 as i32)) != 0;
                } else {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Unsupported check status mode: %d\n\0".as_ptr()) as *const u8), status_mode);
                    ((*(panel)).esd_config).esd_enabled = ((0 as i32)) != 0;
                }
            }
        }
        if ((((rc) <= ((0 as i32)))) && ((((te_check_override) as i32)) != 0)) {
            rc = dsi_display_status_check_te(dsi_display, te_rechecks);
        }
        if ((rc) > ((0 as i32))) {
            dsi_display_set_ctrl_esd_check_flag(dsi_display, ((0 as i32)) != 0);
            if (((((te_check_override) as i32)) != 0) && (((((((*(panel)).esd_config).esd_enabled) as i32)) == ((0 as i32))))) {
                rc = dsi_display_status_check_te(dsi_display, te_rechecks);
            }
        }
        if ((rc) <= ((0 as i32))) {
            atomic_set((((&raw mut (*(panel)).esd_recovery_pending)) as *mut atomic_t), (1 as i32));
        } else {
            dsi_display_toggle_error_interrupt_status(dsi_display, ((1 as i32)) != 0);
        }
        dsi_display_clk_ctrl((*(dsi_display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    } // label: release_panel_lock
    dsi_panel_release_panel_lock(panel);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_check_status\0".as_ptr()) as *const u8), (1341 as i32), ((-1i128) as i32), (8738 as i32), rc, (3235823343 as u32));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"dsi_display_check_status\0".as_ptr()) as *const u8), (0 as i32));
    return rc;
    0 as i32
}

// source line 1350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_ctrl_get_host_init_state(mut dsi_display: *mut dsi_display, mut state: *mut bool) -> i32 {
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut final_state: bool = ((1 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            let mut ctrl_state: bool = ((0 as i32)) != 0;
            ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_get_host_engine_init_state((*(ctrl)).ctrl, (((&raw mut (ctrl_state))) as *mut bool));
            { let __old = final_state; let __nv = (__old & ((((ctrl_state) as i32)) != 0)); final_state = __nv; __nv };
            if (((rc) != 0) || ((!(final_state)))) {
                break '__kf_loop_1;
            }
        }
    }
    (*(state)) = final_state;
    return rc;
}

// source line 1374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cmd_rx(mut display: *mut dsi_display, mut cmd: *mut dsi_cmd_desc) -> i32 {
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut flags: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_release_panel_lock: {
        '__lbl_enable_error_interrupts: {
            m_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
            flags = (0 as u32);
            rc = (0 as i32);
            if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
            if (((!(!(m_ctrl).is_null()))) || ((!(!((*(m_ctrl)).ctrl).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            dsi_panel_acquire_panel_lock((*(display)).panel);
            if (!((*((*(display)).panel)).panel_initialized)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel not initialized\n\0".as_ptr()) as *const u8));
                break '__lbl_release_panel_lock;
            }
            if phy_pll_bypass(display) {
                break '__lbl_release_panel_lock;
            }
            flags = (((1 as u64)) as u32);
            dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
            dsi_display_toggle_error_interrupt_status(display, ((0 as i32)) != 0);
            (*(cmd)).ctrl_flags = flags;
            dsi_display_set_cmd_tx_ctrl_flags(display, cmd);
            rc = dsi_ctrl_transfer_prepare((*(m_ctrl)).ctrl, (*(cmd)).ctrl_flags);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prepare for rx cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_enable_error_interrupts;
            }
            rc = dsi_ctrl_cmd_transfer((*(m_ctrl)).ctrl, cmd, ((0 as i32)) != 0);
            if ((rc) <= ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: rx cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), rc);
            }
            dsi_ctrl_transfer_unprepare((*(m_ctrl)).ctrl, (*(cmd)).ctrl_flags);
        } // label: enable_error_interrupts
        dsi_display_toggle_error_interrupt_status(display, ((1 as i32)) != 0);
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    } // label: release_panel_lock
    dsi_panel_release_panel_lock((*(display)).panel);
    return rc;
    0 as i32
}

// source line 1427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cmd_rx_panel_locked(mut display: *mut dsi_display, mut cmd: *mut dsi_cmd_desc) -> i32 {
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut flags: u32 = (0 as u32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    if (((!(!(m_ctrl).is_null()))) || ((!(!((*(m_ctrl)).ctrl).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(display)).panel)).panel_initialized)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: panel not initialized\n\0".as_ptr()) as *const u8));
        return rc;
    }
    if phy_pll_bypass(display) {
        return rc;
    }
    flags = (((1 as u64)) as u32);
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
    dsi_display_toggle_error_interrupt_status(display, ((0 as i32)) != 0);
    (*(cmd)).ctrl_flags = flags;
    dsi_display_set_cmd_tx_ctrl_flags(display, cmd);
    rc = dsi_ctrl_transfer_prepare((*(m_ctrl)).ctrl, (*(cmd)).ctrl_flags);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: prepare for rx cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), rc);
        dsi_display_toggle_error_interrupt_status(display, ((1 as i32)) != 0);
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
        return rc;
    }
    rc = dsi_ctrl_cmd_transfer((*(m_ctrl)).ctrl, cmd, ((0 as i32)) != 0);
    if ((rc) <= ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: rx cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), rc);
    }
    dsi_ctrl_transfer_unprepare((*(m_ctrl)).ctrl, (*(cmd)).ctrl_flags);
    dsi_display_toggle_error_interrupt_status(display, ((1 as i32)) != 0);
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    return rc;
}

// source line 1472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cmd_transfer(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut cmd_buf: *const u8, mut cmd_buf_len: u32, mut do_peripheral_flush: bool) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut state: bool = false;
    let mut transfer: bool = false;
    let mut set: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        rc = (0 as i32);
        cnt = (0 as i32);
        i = (0 as i32);
        state = ((0 as i32)) != 0;
        transfer = ((0 as i32)) != 0;
        if (((!(!(dsi_display).is_null()))) || ((!(!(cmd_buf).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [DSI] Display command transfer\n\0".as_ptr()) as *const u8));
        if (!(((((((*(cmd_buf).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((64 as u64)))) != 0)) {
            transfer = ((1 as i32)) != 0;
        }
        mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
        rc = dsi_display_ctrl_get_host_init_state(dsi_display, (((&raw mut (state))) as *mut bool));
        if (((!((rc) != 0))) && ((!(state)))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dsi_display_cmd_transfer\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x014Command xfer attempted while device is in suspend state\n\0".as_ptr()) as *const u8)) };
}
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((rc) != 0) || ((!(state)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] Invalid host state %d rc %d\n\0".as_ptr()) as *const u8), ((state) as i32), rc);
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_cmd_transfer\0".as_ptr()) as *const u8), (1511 as i32), ((-1i128) as i32), (*(dsi_display)).tx_cmd_buf_ndx, cmd_buf_len, (3235823343 as u32));
        if (((*((*(dsi_display)).panel)).panel_mode) == ((((2 as i32)) as u32))) {
            if (((((((*(dsi_display)).tx_cmd_buf_ndx) as u32)).wrapping_add(cmd_buf_len))) > ((((4096 as i32)) as u32))) {
                memset((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
                (*(dsi_display)).tx_cmd_buf_ndx = (0 as i32);
            }
        } else {
            if (((((((*(dsi_display)).tx_cmd_buf_ndx) as u32)).wrapping_add(cmd_buf_len))) > ((((2048 as i32)) as u32))) {
                memset((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
                (*(dsi_display)).tx_cmd_buf_ndx = (0 as i32);
            }
        }
        memcpy((((((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)).wrapping_offset(((*(dsi_display)).tx_cmd_buf_ndx) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((cmd_buf) as *const core::ffi::c_void), ((cmd_buf_len) as u64));
        { let __lp = ((&raw mut (*(dsi_display)).tx_cmd_buf_ndx)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((cmd_buf_len) as i32)); *__lp = __nv; __nv };
        if transfer {
            set = (((&raw mut (*(dsi_display)).cmd_set)) as *mut dsi_panel_cmd_set);
            (*(set)).count = (0 as u32);
            dsi_panel_get_cmd_pkt_count((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)) as *const u8), (((*(dsi_display)).tx_cmd_buf_ndx) as u32), (((((&raw mut (cnt))) as *mut i32)) as *mut u32));
            dsi_panel_alloc_cmd_packets(set, ((cnt) as u32));
            dsi_panel_create_cmd_packets((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)) as *const u8), (((*(dsi_display)).tx_cmd_buf_ndx) as u32), ((cnt) as u32), (*(set)).cmds);
            cmds = (*(set)).cmds;
            (*(dsi_display)).tx_cmd_buf_ndx = (0 as i32);
            dsi_panel_acquire_panel_lock((*(dsi_display)).panel);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (cnt))) { break '__kf_loop_1; }
                    rc = dsi_host_transfer_sub((((&raw mut (*(dsi_display)).host)) as *mut mipi_dsi_host), cmds, do_peripheral_flush);
                    if ((rc) < ((0 as i32))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to send command, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        break '__kf_loop_1;
                    }
                    if ((*(cmds)).post_wait_ms) != 0 {
                        usleep_range((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((((((*(cmds)).post_wait_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
                    }
                    { let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old };
                }
            }
            dsi_panel_release_panel_lock((*(dsi_display)).panel);
            memset((((((&raw mut (dbgfs_tx_cmd_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((4096 as i32)) as u64));
            dsi_panel_destroy_cmd_packets(set);
            dsi_panel_dealloc_cmd_packets(set);
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1570
unsafe extern "C" fn _dsi_display_continuous_clk_ctrl(mut display: *mut dsi_display, mut enable: bool) {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (((!(!(display).is_null()))) || ((!(((*((*(display)).panel)).host_config).force_hs_clk_lane)))) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if ((((*((*(ctrl)).phy)).hw).ops).set_continuous_clk).is_some() {
                dsi_ctrl_hs_req_sel((*(ctrl)).ctrl, ((1 as i32)) != 0);
                dsi_ctrl_set_continuous_clk((*(ctrl)).ctrl, enable);
                dsi_phy_set_continuous_clk((*(ctrl)).phy, enable);
            } else {
                dsi_ctrl_set_continuous_clk((*(ctrl)).ctrl, enable);
            }
        }
    }
}

// source line 1597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cmd_receive(mut display: *mut core::ffi::c_void, mut cmd_buf: *const u8, mut cmd_buf_len: u32, mut recv_buf: *mut u8, mut recv_buf_len: u32, mut ts: *mut i64) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut cmd: dsi_cmd_desc = core::mem::zeroed::<dsi_cmd_desc>();
    let mut state: bool = false;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        cmd = core::mem::zeroed::<dsi_cmd_desc>();
        state = ((0 as i32)) != 0;
        rc = ((1 as i32)).wrapping_neg();
        if (((((!(!(dsi_display).is_null()))) || ((!(!(cmd_buf).is_null()))))) || ((!(!(recv_buf).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        rc = dsi_panel_create_cmd_packets(cmd_buf, cmd_buf_len, (((1 as i32)) as u32), (((&raw mut (cmd))) as *mut dsi_cmd_desc));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] command packet create failed, rc = %d\n\0".as_ptr()) as *const u8), rc);
            return rc;
        }
        ((cmd).msg).rx_buf = ((recv_buf) as *mut core::ffi::c_void);
        ((cmd).msg).rx_len = ((recv_buf_len) as u64);
        { let __lp = ((&raw mut ((cmd).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u16))); *__lp = __nv; __nv };
        mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
        if is_sim_panel(((display) as *mut dsi_display)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Simulation panel doesn't support read commands\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        rc = dsi_display_ctrl_get_host_init_state(dsi_display, (((&raw mut (state))) as *mut bool));
        if (((!((rc) != 0))) && ((!(state)))) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"dsi_display_cmd_receive\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x014Command xfer attempted while device is in suspend state\n\0".as_ptr()) as *const u8)) };
}
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((rc) != 0) || ((!(state)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] Invalid host state = %d rc = %d\n\0".as_ptr()) as *const u8), ((state) as i32), rc);
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_cmd_receive\0".as_ptr()) as *const u8), (1645 as i32), ((-1i128) as i32), cmd_buf_len, recv_buf_len, (3235823343 as u32));
        rc = dsi_display_cmd_rx(dsi_display, (((&raw mut (cmd))) as *mut dsi_cmd_desc));
        if ((rc) <= ((0 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [DSI] Display command receive failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        if !(ts).is_null() {
            (*(ts)) = (cmd).ts;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_soft_reset(mut display: *mut core::ffi::c_void) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (!(!(display).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dsi_display = ((display) as *mut dsi_display);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_soft_reset((*(ctrl)).ctrl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to soft reset host_%d, rc=%d\n\0".as_ptr()) as *const u8), (*(dsi_display)).name, i, rc);
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 1684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_dst_format(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> u32 {
    let mut format: u32 = (((8 as i32)) as u32);
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params(s) dsi_display %pK, panel %pK\n\0".as_ptr()) as *const u8), dsi_display, (if !(dsi_display).is_null() { (*(dsi_display)).panel } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel) }));
        return format;
    }
    format = ((*((*(dsi_display)).panel)).host_config).dst_format;
    return format;
}

// source line 1702
unsafe extern "C" fn _dsi_display_setup_misr(mut display: *mut dsi_display) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            dsi_ctrl_setup_misr(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, (*(display)).misr_enable, (*(display)).misr_frame_count);
        }
    }
}

// source line 1713
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_power(mut connector: *mut drm_connector, mut power_mode: i32, mut disp: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = ((disp) as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    let mut prev_power_mode: i32 = 0 as i32;
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display/panel\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*((*(display)).panel)).mi_cfg).doze_lock)) as *mut mutex));
    (0 as i32);
    prev_power_mode = (*((*(display)).panel)).power_mode;
    let __kf_sw_s_1: usize = match ((power_mode) as i128) {
        1 => 0,
        2 => 1,
        0 => 2,
        5 => 3,
        _ => 4,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if ((prev_power_mode) == ((2 as i32))) {
                if (dsi_display_set_lp2_load(display, ((0 as i32)) != 0)) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Failed to remove load of lp2 state\n\0".as_ptr()) as *const u8));
                }
            }
            rc = dsi_panel_set_lp1((*(display)).panel);
            if (!((rc) != 0)) {
                if (((((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((prev_power_mode) != ((1 as i32)))))) && (((prev_power_mode) != ((2 as i32))))) {
                    pm_stay_awake((((&raw mut (*((*(display)).pdev)).dev)) as *mut device));
                }
                (*((*(display)).panel)).power_mode = power_mode;
                mi_dsi_display_wakeup_pending_doze_work(display);
                if (((!((((*((*(display)).panel)).mi_cfg).fullscreen_aod_status) != 0))) && (((((*((*(display)).panel)).mi_cfg).panel_state) == ((1 as i32))))) {
                    mi_dsi_panel_set_doze_brightness((*(display)).panel, ((*((*(display)).panel)).mi_cfg).doze_brightness);
                }
                if (((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((8 as i32)) as u32))))))) {
                    mutex_lock((((&raw mut (*((*(display)).panel)).panel_lock)) as *mut mutex));
                    dsi_panel_video_mode_post_aod_locked((*(display)).panel);
                    mutex_unlock((((&raw mut (*((*(display)).panel)).panel_lock)) as *mut mutex));
                }
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            (*((*(display)).panel)).power_mode = power_mode;
            rc = dsi_panel_set_lp2((*(display)).panel);
            if (rc) != 0 {
                (*((*(display)).panel)).power_mode = prev_power_mode;
            } else {
                if (((((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((prev_power_mode) != ((1 as i32)))))) && (((prev_power_mode) != ((2 as i32))))) {
                    pm_stay_awake((((&raw mut (*((*(display)).pdev)).dev)) as *mut device));
                }
                mi_dsi_display_wakeup_pending_doze_work(display);
                if (((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32)))) && (((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((8 as i32)) as u32))))))) {
                    mutex_lock((((&raw mut (*((*(display)).panel)).panel_lock)) as *mut mutex));
                    dsi_panel_video_mode_post_aod_locked((*(display)).panel);
                    mutex_unlock((((&raw mut (*((*(display)).panel)).panel_lock)) as *mut mutex));
                }
            }
            if (((!((rc) != 0))) && ((dsi_display_set_lp2_load(display, ((1 as i32)) != 0)) != 0)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Failed to set load for lp2 state\n\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            if ((prev_power_mode) == ((2 as i32))) {
                if (dsi_display_set_lp2_load(display, ((0 as i32)) != 0)) != 0 {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: Failed to remove load of lp2 state\n\0".as_ptr()) as *const u8));
                }
            }
            if ((((prev_power_mode) == ((1 as i32)))) || (((prev_power_mode) == ((2 as i32))))) {
                rc = dsi_panel_set_nolp((*(display)).panel);
            }
            if mi_disp_lhbm_fod_enabled((*(display)).panel) {
                mi_disp_lhbm_fod_allow_tx_lhbm(display, ((1 as i32)) != 0);
            }
            if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
                pm_relax((((&raw mut (*((*(display)).pdev)).dev)) as *mut device));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            if mi_disp_lhbm_fod_enabled((*(display)).panel) {
                mi_disp_lhbm_fod_allow_tx_lhbm(display, ((0 as i32)) != 0);
            }
            mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(display)).display_type), (0 as u32), (((4u64)) as u32), ((power_mode) as u64));
        }
        if __kf_sw_s_1 <= 4 {
            mutex_unlock((((&raw mut ((*((*(display)).panel)).mi_cfg).doze_lock)) as *mut mutex));
            if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
                pm_relax((((&raw mut (*((*(display)).pdev)).dev)) as *mut device));
            }
            return rc;
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_set_power\0".as_ptr()) as *const u8), (1830 as i32), ((-1i128) as i32), (*((*(display)).panel)).power_mode, power_mode, rc, (3235823343 as u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Power mode transition from %d to %d %s\0".as_ptr()) as *const u8), (*((*(display)).panel)).power_mode, power_mode, (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"successful\0".as_ptr()) as *mut u8) }));
    if (!((rc) != 0)) {
        (*((*(display)).panel)).power_mode = power_mode;
        mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(display)).display_type), (0 as u32), (((4u64)) as u32), ((power_mode) as u64));
    }
    mutex_unlock((((&raw mut ((*((*(display)).panel)).mi_cfg).doze_lock)) as *mut mutex));
    return rc;
}

// source line 1852
unsafe extern "C" fn dsi_display_is_te_based_esd(mut display: *mut dsi_display) -> bool {
    let mut status_mode: u32 = (0 as u32);
    if (!(!((*(display)).panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid panel data\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    status_mode = ((*((*(display)).panel)).esd_config).status_mode;
    if ((((status_mode) == ((((2 as i32)) as u32)))) && ((((gpio_is_valid((*(display)).disp_te_gpio)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1869
unsafe extern "C" fn debugfs_dump_info_read(mut file: *mut file, mut user_buf: *mut u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (((*(file)).private_data) as *mut dsi_display);
    let mut m: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (!(!(display).is_null())) {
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
    m = (((&raw mut ((*(display)).config).video_timing)) as *mut dsi_mode_info);
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"name = %s\n\0".as_ptr()) as *const u8), (*(display)).name)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tResolution = %d(%d|%d|%d|%d)x%d(%d|%d|%d|%d)@%dfps %llu Hz\n\0".as_ptr()) as *const u8), (*(m)).h_active, (*(m)).h_back_porch, (*(m)).h_front_porch, (*(m)).h_sync_width, (((*(m)).h_sync_polarity) as i32), (*(m)).v_active, (*(m)).v_back_porch, (*(m)).v_front_porch, (*(m)).v_sync_width, (((*(m)).v_sync_polarity) as i32), (*(m)).refresh_rate, (*(m)).clk_rate_hz)) as u32)); len = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tCTRL_%d:\n\t\tctrl = %s\n\t\tphy = %s\n\0".as_ptr()) as *const u8), i, (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).name, (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).phy)).name)) as u32)); len = __nv; __nv };
        }
    }
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tPanel = %s\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), (((((((4096 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"\tClock master = %s\n\0".as_ptr()) as *const u8), (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))).ctrl)).name)) as u32)); len = __nv; __nv };
    if ((((len) as u64)) > (user_len)) {
        len = ((user_len) as u32);
    }
    if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
}

// source line 1927
unsafe extern "C" fn debugfs_misr_setup(mut file: *mut file, mut user_buf: *const u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut enable: u32 = 0 as u32;
    let mut frame_count: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__763: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__764: u64 = 0 as u64;
    '__lbl_error: {
        '__lbl_unlock: {
            display = (((*(file)).private_data) as *mut dsi_display);
            rc = (0 as i32);
            if (!(!(display).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(buf).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            len = { let mut __UNIQUE_ID_x__763: u64 = user_len;
let mut __UNIQUE_ID_y__764: u64 = (((255 as i32)) as u64);
(if ((__UNIQUE_ID_x__763) < (__UNIQUE_ID_y__764)) { __UNIQUE_ID_x__763 } else { __UNIQUE_ID_y__764 }) };
            if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
            if ((sscanf(((buf) as *const u8), ((b"%u %u\0".as_ptr()) as *const u8), (((&raw mut (enable))) as *mut u32), (((&raw mut (frame_count))) as *mut u32))) != ((2 as i32))) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(display)).misr_enable = (enable) != 0;
            (*(display)).misr_frame_count = frame_count;
            mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            if (!((*(display)).hw_ownership)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] op not supported due to HW unavailability\n\0".as_ptr()) as *const u8), (*(display)).name);
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
            rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_unlock;
            }
            _dsi_display_setup_misr(display);
            rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_unlock;
            }
            rc = ((user_len) as i32);
        } // label: unlock
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 2000
unsafe extern "C" fn debugfs_misr_read(mut file: *mut file, mut user_buf: *mut u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut i: i32 = 0 as i32;
    let mut misr: u32 = 0 as u32;
    let mut max_len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__765: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__766: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        display = (((*(file)).private_data) as *mut dsi_display);
        len = (0 as u32);
        rc = (0 as i32);
        max_len = { let mut __UNIQUE_ID_x__765: u64 = user_len;
let mut __UNIQUE_ID_y__766: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__765) < (__UNIQUE_ID_y__766)) { __UNIQUE_ID_x__765 } else { __UNIQUE_ID_y__766 }) };
        if (!(!(display).is_null())) {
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
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        if (!((*(display)).hw_ownership)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] op not supported due to HW unavailability\n\0".as_ptr()) as *const u8), (*(display)).name);
            rc = ((95 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (((1 as i32)) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                dsi_ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl;
                misr = dsi_ctrl_collect_misr(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl);
                { let __old = len; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((len) as isize), ((max_len).wrapping_sub(((len) as u64))), ((b"DSI_%d MISR: 0x%x\n\0".as_ptr()) as *const u8), (*(dsi_ctrl)).cell_index, misr)) as u32)); len = __nv; __nv };
                if ((((len) as u64)) >= (max_len)) {
                    break '__kf_loop_1;
                }
            }
        }
        rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), max_len)) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 2073
unsafe extern "C" fn debugfs_esd_trigger_check(mut file: *mut file, mut user_buf: *const u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut esd_trigger: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__767: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__768: u64 = 0 as u64;
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    '__lbl_error: {
        '__lbl_unlock: {
            display = (((*(file)).private_data) as *mut dsi_display);
            rc = (0 as i32);
            if (!(!(display).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            if ((user_len) > ((4u64))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (((!((user_len) != 0))) || ((!(!(user_buf).is_null())))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (((!(!((*(display)).panel).is_null()))) || ((atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                return ((user_len) as i64);
            }
            buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((10 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((10 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(buf).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            len = { let mut __UNIQUE_ID_x__767: u64 = user_len;
let mut __UNIQUE_ID_y__768: u64 = (((9 as i32)) as u64);
(if ((__UNIQUE_ID_x__767) < (__UNIQUE_ID_y__768)) { __UNIQUE_ID_x__767 } else { __UNIQUE_ID_y__768 }) };
            if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
            if (kstrtouint(((buf) as *const u8), (((10 as i32)) as u32), (((&raw mut (esd_trigger))) as *mut u32))) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if ((esd_trigger) != ((((1 as i32)) as u32))) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            (*(display)).esd_trigger = esd_trigger;
            mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            if (!((*(display)).hw_ownership)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] op not supported due to HW unavailability\n\0".as_ptr()) as *const u8), (*(display)).name);
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
            if ((*(display)).esd_trigger) != 0 {
                panel = (*(display)).panel;
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: ESD attack triggered by user\n\0".as_ptr()) as *const u8));
                rc = ((((*(panel)).panel_ops).trigger_esd_attack).unwrap_unchecked())(panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to trigger ESD attack\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
            rc = ((len) as i32);
        } // label: unlock
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 2161
unsafe extern "C" fn debugfs_alter_esd_check_mode(mut file: *mut file, mut user_buf: *const u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__769: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__770: u64 = 0 as u64;
    '__lbl_error: {
        display = (((*(file)).private_data) as *mut dsi_display);
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        len = { let mut __UNIQUE_ID_x__769: u64 = user_len;
let mut __UNIQUE_ID_y__770: u64 = (((255 as i32)) as u64);
(if ((__UNIQUE_ID_x__769) < (__UNIQUE_ID_y__770)) { __UNIQUE_ID_x__769 } else { __UNIQUE_ID_y__770 }) };
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
        if (!(!((*(display)).panel).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        esd_config = (((&raw mut (*((*(display)).panel)).esd_config)) as *mut drm_panel_esd_config);
        if (!(!(esd_config).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid panel esd config\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!((*(esd_config)).esd_enabled)) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!((strcmp(((buf) as *const u8), ((b"te_signal_check\n\0".as_ptr()) as *const u8))) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: TE based ESD check for panels is not allowed\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!((strcmp(((buf) as *const u8), ((b"reg_read\n\0".as_ptr()) as *const u8))) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: ESD check is switched to reg read by user\n\0".as_ptr()) as *const u8));
            rc = dsi_panel_parse_esd_reg_read_configs((*(display)).panel);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to alter esd check mode,rc=%d\n\0".as_ptr()) as *const u8), rc);
                rc = ((user_len) as i32);
                break '__lbl_error;
            }
            (*(esd_config)).status_mode = (0 as u32);
            if dsi_display_is_te_based_esd(display) {
                dsi_display_change_te_irq_status(display, ((0 as i32)) != 0);
            }
        }
        if (!((strcmp(((buf) as *const u8), ((b"esd_sw_sim_success\n\0".as_ptr()) as *const u8))) != 0)) {
            (*(esd_config)).status_mode = (((3 as i32)) as u32);
        }
        if (!((strcmp(((buf) as *const u8), ((b"esd_sw_sim_failure\n\0".as_ptr()) as *const u8))) != 0)) {
            (*(esd_config)).status_mode = (((4 as i32)) as u32);
        }
        rc = ((len) as i32);
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 2238
unsafe extern "C" fn debugfs_read_esd_check_mode(mut file: *mut file, mut user_buf: *mut u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__771: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__772: u64 = 0 as u64;
    '__lbl_error: {
        '__lbl_output_mode: {
            display = (((*(file)).private_data) as *mut dsi_display);
            rc = (0 as i32);
            len = (0 as u64);
            if (!(!(display).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            if (!(!((*(display)).panel).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid panel data\n\0".as_ptr()) as *const u8));
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            esd_config = (((&raw mut (*((*(display)).panel)).esd_config)) as *mut drm_panel_esd_config);
            if (!(!(esd_config).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid panel esd config\n\0".as_ptr()) as *const u8));
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            len = { let mut __UNIQUE_ID_x__771: u64 = user_len;
let mut __UNIQUE_ID_y__772: u64 = (((255 as i32)) as u64);
(if ((__UNIQUE_ID_x__771) < (__UNIQUE_ID_y__772)) { __UNIQUE_ID_x__771 } else { __UNIQUE_ID_y__772 }) };
            if (!((*(esd_config)).esd_enabled)) {
                rc = snprintf(buf, len, ((b"ESD feature not enabled\0".as_ptr()) as *const u8));
                break '__lbl_output_mode;
            }
            match (((*(esd_config)).status_mode) as i128) {
                0 => '__kf_sw_1: {
                    rc = snprintf(buf, len, ((b"reg_read\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    rc = snprintf(buf, len, ((b"te_signal_check\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
                4 => '__kf_sw_1: {
                    rc = snprintf(buf, len, ((b"esd_sw_sim_failure\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    rc = snprintf(buf, len, ((b"esd_sw_sim_success\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    rc = snprintf(buf, len, ((b"invalid\0".as_ptr()) as *const u8));
                    break '__kf_sw_1;
                },
            }
        } // label: output_mode
        if (!((rc) != 0)) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), len)) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((len) as i64);
    0 as i64
}

// source line 2313
unsafe extern "C" fn debugfs_update_cmd_scheduling_params(mut file: *mut file, mut user_buf: *const u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut line: u32 = 0 as u32;
    let mut window: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__773: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__774: u64 = 0 as u64;
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    '__lbl_error: {
        display = (((*(file)).private_data) as *mut dsi_display);
        rc = (0 as i32);
        line = (0 as u32);
        window = (0 as u32);
        if (!(!(display).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        len = { let mut __UNIQUE_ID_x__773: u64 = user_len;
let mut __UNIQUE_ID_y__774: u64 = (((255 as i32)) as u64);
(if ((__UNIQUE_ID_x__773) < (__UNIQUE_ID_y__774)) { __UNIQUE_ID_x__773 } else { __UNIQUE_ID_y__774 }) };
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf(((buf) as *const u8), ((b"%d %d\0".as_ptr()) as *const u8), (((&raw mut (line))) as *mut u32), (((&raw mut (window))) as *mut u32))) != ((2 as i32))) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(display_ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                ctrl = (*(display_ctrl)).ctrl;
                (((*(ctrl)).host_config).common_config).dma_sched_line = line;
                (((*(ctrl)).host_config).common_config).dma_sched_window = window;
            }
        }
        rc = ((len) as i32);
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 2366
unsafe extern "C" fn debugfs_read_cmd_scheduling_params(mut file: *mut file, mut user_buf: *mut u8, mut user_len: u64, mut ppos: *mut i64) -> i64 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut max_len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__775: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__776: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        display = (((*(file)).private_data) as *mut dsi_display);
        len = (0 as u32);
        rc = (0 as i32);
        max_len = { let mut __UNIQUE_ID_x__775: u64 = user_len;
let mut __UNIQUE_ID_y__776: u64 = (((4096 as i32)) as u64);
(if ((__UNIQUE_ID_x__775) < (__UNIQUE_ID_y__776)) { __UNIQUE_ID_x__775 } else { __UNIQUE_ID_y__776 }) };
        if (!(!(display).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
        ctrl = (*(m_ctrl)).ctrl;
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
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(buf, max_len, ((b"Schedule command window start: %d\n\0".as_ptr()) as *const u8), (((*(ctrl)).host_config).common_config).dma_sched_line)) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((len) as isize), ((max_len).wrapping_sub(((len) as u64))), ((b"Schedule command window width: %d\n\0".as_ptr()) as *const u8), (((*(ctrl)).host_config).common_config).dma_sched_window)) as u32)); len = __nv; __nv };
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

// source line 2442
unsafe extern "C" fn dsi_display_debugfs_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dump_file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut misr_data: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut panel_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut secondary_panel_str: [u8; 11] = core::mem::zeroed::<[u8; 11]>();
    let mut i: i32 = 0 as i32;
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    '__lbl_error: {
        '__lbl_error_remove_dir: {
            rc = (0 as i32);
            secondary_panel_str = [95u8, 115u8, 101u8, 99u8, 111u8, 110u8, 100u8, 97u8, 114u8, 121u8, 0u8];
            sized_strscpy((((&raw mut (panel_name))) as *mut u8), (*(display)).name, (((256 as i32)) as u64));
            if ((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                strlcat((((&raw mut (panel_name))) as *mut u8), (((((&raw mut (secondary_panel_str))) as *mut u8)) as *const u8), (((256 as i32)) as u64));
            }
            dir = debugfs_create_dir((((((&raw mut (panel_name))) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error;
            }
            dump_file = debugfs_create_file_full(((b"dump_info\0".as_ptr()) as *const u8), (((256 as i32)) as u16), dir, ((display) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dump_info_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((dump_file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dump_file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs create dump info file failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_remove_dir;
            }
            dump_file = debugfs_create_file_full(((b"esd_trigger\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((display) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (esd_trigger_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((dump_file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dump_file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs for esd trigger file failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_remove_dir;
            }
            dump_file = debugfs_create_file_full(((b"esd_check_mode\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((display) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (esd_check_mode_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((dump_file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dump_file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs for esd check mode failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_remove_dir;
            }
            dump_file = debugfs_create_file_full(((b"cmd_sched_params\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((display) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dsi_command_scheduling_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((dump_file) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((dump_file) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs for cmd scheduling file failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_remove_dir;
            }
            misr_data = debugfs_create_file_full(((b"misr_data\0".as_ptr()) as *const u8), (((384 as i32)) as u16), dir, ((display) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (misr_data_fops))) as *const file_operations));
            if IS_ERR_OR_NULL(((misr_data) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((misr_data) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs create misr datafile failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_remove_dir;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    phy = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).phy;
                    if (((!(!(phy).is_null()))) || ((!(!((*(phy)).name).is_null())))) {
                        continue '__kf_loop_1;
                    }
                    snprintf((((&raw mut (name))) as *mut u8), (64 as u64), ((b"%s_allow_phy_power_off\0".as_ptr()) as *const u8), (*(phy)).name);
                    debugfs_create_bool((((((&raw mut (name))) as *mut u8)) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*(phy)).allow_phy_power_off)) as *mut bool));
                    snprintf((((&raw mut (name))) as *mut u8), (64 as u64), ((b"%s_regulator_min_datarate_bps\0".as_ptr()) as *const u8), (*(phy)).name);
                    debugfs_create_u32((((((&raw mut (name))) as *mut u8)) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*(phy)).regulator_min_datarate_bps)) as *mut u32));
                }
            }
            debugfs_create_bool(((b"ulps_feature_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*((*(display)).panel)).ulps_feature_enabled)) as *mut bool));
            debugfs_create_bool(((b"ulps_suspend_feature_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*((*(display)).panel)).ulps_suspend_enabled)) as *mut bool));
            debugfs_create_bool(((b"ulps_status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), dir, (((&raw mut (*(display)).ulps_enabled)) as *mut bool));
            debugfs_create_u32(((b"clk_gating_config\0".as_ptr()) as *const u8), (((384 as i32)) as u16), dir, (((&raw mut (*(display)).clk_gating_config)) as *mut u32));
            (*(display)).root = dir;
            dsi_parser_dbg_init((*(display)).parser, dir);
            return rc;
        } // label: error_remove_dir
        debugfs_remove(dir);
    } // label: error
    return rc;
    0 as i32
}

// source line 2558
unsafe extern "C" fn dsi_display_debugfs_deinit(mut display: *mut dsi_display) -> i32 {
    if !((*(display)).root).is_null() {
        debugfs_remove((*(display)).root);
        (*(display)).root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    }
    return (0 as i32);
}

// source line 2578
unsafe extern "C" fn adjust_timing_by_ctrl_count(mut display: *const dsi_display, mut mode: *mut dsi_display_mode) {
    let mut host: *mut dsi_host_common_cfg = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    let mut is_split_link: bool = ((*(host)).split_link).enabled;
    let mut sublinks_count: u32 = ((*(host)).split_link).num_sublinks;
    if (((((is_split_link) as i32)) != 0) && (((sublinks_count) > ((((1 as i32)) as u32))))) {
        { let __lp = ((&raw mut ((*(mode)).timing).h_active)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_sync_width)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_skew)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(mode)).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = sublinks_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    } else {
        if (*((*(mode)).priv_info)).dsc_enabled {
            (((*((*(mode)).priv_info)).dsc).config).pic_width = ((((*(mode)).timing).h_active) as u16);
        }
        { let __lp = ((&raw mut ((*(mode)).timing).h_active)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_sync_width)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(mode)).timing).h_skew)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(mode)).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (*(display)).ctrl_count; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    }
}

// source line 2605
unsafe extern "C" fn dsi_display_is_ulps_req_valid(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: checking ulps req validity\n\0".as_ptr()) as *const u8));
    if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ESD recovery sequence underway\n\0".as_ptr()) as *const u8), ((b"dsi_display_is_ulps_req_valid\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (((!(dsi_panel_ulps_feature_enabled((*(display)).panel)))) && ((!((*((*(display)).panel)).ulps_suspend_enabled)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: ULPS feature is not enabled\n\0".as_ptr()) as *const u8), ((b"dsi_display_is_ulps_req_valid\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (((!(dsi_panel_initialized((*(display)).panel)))) && ((!((*((*(display)).panel)).ulps_suspend_enabled)))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: panel not yet initialized\n\0".as_ptr()) as *const u8), ((b"dsi_display_is_ulps_req_valid\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (((((enable) as i32)) != 0) && (((((*(display)).ulps_enabled) as i32)) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ULPS already enabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    } else {
        if (((!(enable))) && ((!((*(display)).ulps_enabled)))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ULPS already disabled\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
    }
    if (((((enable) as i32)) != 0) && ((((is_skip_op_required(display)) as i32)) != 0)) {
        return (0 as i32);
    }
    return (1 as i32);
}

// source line 2658
unsafe extern "C" fn dsi_display_set_ulps(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((dsi_display_is_ulps_req_valid(display, enable)) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: skipping ULPS config, enable=%d\n\0".as_ptr()) as *const u8), ((b"dsi_display_set_ulps\0".as_ptr()) as *const u8), ((enable) as i32));
        return (0 as i32);
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    rc = dsi_phy_set_ulps((*(m_ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), enable, (*(display)).clamp_enabled);
    if ((rc) == ((2 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Ulps PHY state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((rc) == ((0 as i32))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_phy_set_ulps((*(ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), enable, (*(display)).clamp_enabled);
                    if ((rc) == ((2 as i32))) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Ulps PHY state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        } else {
            if ((rc) == ((1 as i32))) {
                rc = dsi_ctrl_set_ulps((*(m_ctrl)).ctrl, enable);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Ulps controller state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
                    return rc;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                        if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                            continue '__kf_loop_2;
                        }
                        rc = dsi_ctrl_set_ulps((*(ctrl)).ctrl, enable);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Ulps controller state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
                            return rc;
                        }
                    }
                }
            }
        }
    }
    (*(display)).ulps_enabled = enable;
    return (0 as i32);
}

// source line 2742
unsafe extern "C" fn dsi_display_set_clamp(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ulps_enabled: bool = ((0 as i32)) != 0;
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    ulps_enabled = (*(display)).ulps_enabled;
    rc = dsi_ctrl_set_clamp_state((*(m_ctrl)).ctrl, enable, ulps_enabled);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI ctrl clamp state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
        return rc;
    }
    rc = dsi_phy_set_clamp_state((*(m_ctrl)).phy, enable);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI phy clamp state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_ctrl_set_clamp_state((*(ctrl)).ctrl, enable, ulps_enabled);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI Clamp state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
                return rc;
            }
            rc = dsi_phy_set_clamp_state((*(ctrl)).phy, enable);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI phy clamp state change(%d) failed\n\0".as_ptr()) as *const u8), ((enable) as i32));
                return rc;
            }
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Clamps %s for ctrl%d\n\0".as_ptr()) as *const u8), (if (((enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), i);
        }
    }
    (*(display)).clamp_enabled = enable;
    return (0 as i32);
}

// source line 2806
unsafe extern "C" fn dsi_display_ctrl_setup(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    rc = dsi_ctrl_setup((*(m_ctrl)).ctrl);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI controller setup failed\n\0".as_ptr()) as *const u8));
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_ctrl_setup((*(ctrl)).ctrl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI controller setup failed\n\0".as_ptr()) as *const u8));
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 2846
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_idle_on(mut display: *mut dsi_display, mut mmss_clamp: bool, mut m_src: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((mmss_clamp) as i32)) != 0) && ((!((*(display)).phy_idle_power_off)))) {
        dsi_display_phy_enable(display, m_src);
        return (0 as i32);
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    rc = dsi_phy_idle_ctrl((*(m_ctrl)).phy, ((1 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI controller setup failed\n\0".as_ptr()) as *const u8));
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_phy_idle_ctrl((*(ctrl)).phy, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI controller setup failed\n\0".as_ptr()) as *const u8));
                return rc;
            }
        }
    }
    (*(display)).phy_idle_power_off = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 2892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_idle_off(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            let mut phy: *mut msm_dsi_phy = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).phy;
            if (!(!(phy).is_null())) {
                continue '__kf_loop_1;
            }
            if (!((*(phy)).allow_phy_power_off)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: phy doesn't support this feature\n\0".as_ptr()) as *const u8));
                return (0 as i32);
            }
        }
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    rc = dsi_phy_idle_ctrl((*(m_ctrl)).phy, ((0 as i32)) != 0);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable cmd engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_2;
            }
            rc = dsi_phy_idle_ctrl((*(ctrl)).phy, ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI controller setup failed\n\0".as_ptr()) as *const u8));
                return rc;
            }
        }
    }
    (*(display)).phy_idle_power_off = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 2939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_enable_event(mut connector: *mut drm_connector, mut display: *mut dsi_display, mut event_idx: u32, mut event_info: *mut dsi_event_cb_info, mut enable: bool) {
    let mut irq_status_idx: u32 = (((11 as i32)) as u32);
    let mut i: i32 = 0 as i32;
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display\n\0".as_ptr()) as *const u8));
        return;
    }
    if !(event_info).is_null() {
        (*(event_info)).event_idx = event_idx;
    }
    match ((event_idx) as i128) {
        0 => '__kf_sw_1: {
            irq_status_idx = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            irq_status_idx = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            if !(event_info).is_null() {
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                        (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).recovery_cb = (*(event_info));
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if !(event_info).is_null() {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                        (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).panel_id_cb = (*(event_info));
                    }
                }
            }
            dsi_display_panel_id_notification(display);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: [%s] unhandled event %d\n\0".as_ptr()) as *const u8), (*(display)).name, event_idx);
            return;
        },
    }
    if enable {
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_4; }
                dsi_ctrl_enable_status_interrupt(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, irq_status_idx, event_info);
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_5; }
                dsi_ctrl_disable_status_interrupt(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, irq_status_idx);
            }
        }
    }
}

// source line 2995
unsafe extern "C" fn dsi_display_ctrl_power_on(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                rc = dsi_ctrl_set_power_state((*(ctrl)).ctrl, (((1 as i32)) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to set power state, rc=%d\n\0".as_ptr()) as *const u8), (*((*(ctrl)).ctrl)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        return rc;
    } // label: error
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_2;
            }
            dsi_ctrl_set_power_state((*(ctrl)).ctrl, (0 as u32));
        }
    }
    return rc;
    0 as i32
}

// source line 3028
unsafe extern "C" fn dsi_display_ctrl_power_off(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                rc = dsi_ctrl_set_power_state((*(ctrl)).ctrl, (0 as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to power off, rc=%d\n\0".as_ptr()) as *const u8), (*((*(ctrl)).ctrl)).name, rc);
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3052
unsafe extern "C" fn dsi_display_parse_cmdline_topology(mut display: *mut dsi_display, mut display_type: u32) {
    let mut boot_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sw_te: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cmdline_topology: u64 = 0 as u64;
    let mut cmdline_timing: u64 = 0 as u64;
    '__lbl_end: {
        boot_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        sw_te = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        cmdline_topology = ((((1 as i32)).wrapping_neg()) as u64);
        cmdline_timing = ((((1 as i32)).wrapping_neg()) as u64);
        if ((display_type) >= ((((2 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: display_type=%d not supported\n\0".as_ptr()) as *const u8), display_type);
            break '__lbl_end;
        }
        if ((display_type) == ((0 as u32))) {
            boot_str = (((&raw mut (dsi_display_primary))) as *mut u8);
        } else {
            boot_str = (((&raw mut (dsi_display_secondary))) as *mut u8);
        }
        sw_te = strnstr(((boot_str) as *const u8), ((b":sim-swte\0".as_ptr()) as *const u8), strlen(((boot_str) as *const u8)));
        if !(sw_te).is_null() {
            (*(display)).sw_te_using_wd = ((1 as i32)) != 0;
        }
        str = strnstr(((boot_str) as *const u8), ((b":config\0".as_ptr()) as *const u8), strlen(((boot_str) as *const u8)));
        if !(str).is_null() {
            if ((sscanf(((str) as *const u8), ((b":config%lu\0".as_ptr()) as *const u8), (((&raw mut (cmdline_topology))) as *mut u64))) != ((1 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid config index override: %s\n\0".as_ptr()) as *const u8), boot_str);
                break '__lbl_end;
            }
        }
        str = strnstr(((boot_str) as *const u8), ((b":timing\0".as_ptr()) as *const u8), strlen(((boot_str) as *const u8)));
        if !(str).is_null() {
            if ((sscanf(((str) as *const u8), ((b":timing%lu\0".as_ptr()) as *const u8), (((&raw mut (cmdline_timing))) as *mut u64))) != ((1 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid timing index override: %s\n\0".as_ptr()) as *const u8), boot_str);
                cmdline_topology = ((((1 as i32)).wrapping_neg()) as u64);
                break '__lbl_end;
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: successfully parsed command line topology and timing\n\0".as_ptr()) as *const u8));
    } // label: end
    (*(display)).cmdline_topology = ((cmdline_topology) as i32);
    (*(display)).cmdline_timing = ((cmdline_timing) as i32);
}

// source line 3104
unsafe extern "C" fn dsi_display_parse_boot_display_selection() -> i32 {
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut disp_buf: [u8; 512] = { let mut __init: [u8; 512] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            sized_strscpy((((&raw mut (disp_buf))) as *mut u8), ((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).boot_param) as *const u8), (((512 as i32)) as u64));
            pos = strnstr((((((&raw mut (disp_buf))) as *mut u8)) as *const u8), ((b":\0".as_ptr()) as *const u8), strlen((((((&raw mut (disp_buf))) as *mut u8)) as *const u8)));
            if (!(!(pos).is_null())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: display name[%s]is not valid\n\0".as_ptr()) as *const u8), (((&raw mut (disp_buf))) as *mut u8));
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((((&raw mut (disp_buf))) as *mut u8)).wrapping_offset((j) as isize)) < (pos))) { break '__kf_loop_2; }
                    (*((((&raw mut ((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).name)) as *mut u8)).wrapping_offset((j) as isize)) = (*(((((&raw mut (disp_buf))) as *mut u8)).wrapping_offset((j) as isize)));
                }
            }
            (*((((&raw mut ((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).name)) as *mut u8)).wrapping_offset((j) as isize)) = (0 as u8);
            ((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).boot_disp_en = ((1 as i32)) != 0;
        }
    }
    return (0 as i32);
}

// source line 3133
unsafe extern "C" fn dsi_display_phy_power_on(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || ((!(!((*(ctrl)).phy).is_null())))) {
                    continue '__kf_loop_1;
                }
                if !((*((*(ctrl)).ctrl)).cesta_client).is_null() {
                    return (0 as i32);
                }
                rc = dsi_phy_set_power_state((*(ctrl)).phy, ((1 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to set power state, rc=%d\n\0".as_ptr()) as *const u8), (*((*(ctrl)).phy)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        return rc;
    } // label: error
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).phy).is_null())) {
                continue '__kf_loop_2;
            }
            dsi_phy_set_power_state((*(ctrl)).phy, ((0 as i32)) != 0);
        }
    }
    return rc;
    0 as i32
}

// source line 3171
unsafe extern "C" fn dsi_display_phy_power_off(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || ((!(!((*(ctrl)).phy).is_null())))) {
                    continue '__kf_loop_1;
                }
                if !((*((*(ctrl)).ctrl)).cesta_client).is_null() {
                    return (0 as i32);
                }
                rc = dsi_phy_set_power_state((*(ctrl)).phy, ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to power off, rc=%d\n\0".as_ptr()) as *const u8), (*((*(ctrl)).ctrl)).name, rc);
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_clk_src(mut display: *mut dsi_display, mut set_xo: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut info: *mut dsi_ctrl_clk_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl_clk_info);
    if (*(display)).trusted_vm_env {
        return (0 as i32);
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    info = (((&raw mut (*((*(m_ctrl)).ctrl)).clk_info)) as *mut dsi_ctrl_clk_info);
    if (!(set_xo)) {
        rc = dsi_ctrl_set_clock_source((*(m_ctrl)).ctrl, (((&raw mut ((*(display)).clock_info).pll_clks)) as *mut dsi_clk_link_set));
    } else {
        if ((!(((*(info)).xo_clk).byte_clk).is_null()) && (!(((*(info)).xo_clk).pixel_clk).is_null())) {
            rc = dsi_ctrl_set_clock_source((*(m_ctrl)).ctrl, (((&raw mut (*(info)).xo_clk)) as *mut dsi_clk_link_set));
        }
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set source clocks for master, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        return rc;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            info = (((&raw mut (*((*(ctrl)).ctrl)).clk_info)) as *mut dsi_ctrl_clk_info);
            if (!(set_xo)) {
                rc = dsi_ctrl_set_clock_source((*(ctrl)).ctrl, (((&raw mut ((*(display)).clock_info).pll_clks)) as *mut dsi_clk_link_set));
            } else {
                if ((!(((*(info)).xo_clk).byte_clk).is_null()) && (!(((*(info)).xo_clk).pixel_clk).is_null())) {
                    rc = dsi_ctrl_set_clock_source((*(ctrl)).ctrl, (((&raw mut (*(info)).xo_clk)) as *mut dsi_clk_link_set));
                }
            }
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set source clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 3247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_pll_toggle(mut r#priv: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut display: *mut dsi_display = ((r#priv) as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((is_skip_op_required(display)) as i32)) != 0) || ((((phy_pll_bypass(display)) as i32)) != 0)) {
        return (0 as i32);
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    if (!(!((*(m_ctrl)).phy).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PHY not found\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        return dsi_phy_pll_toggle((*(m_ctrl)).phy, ((1 as i32)) != 0);
    } else {
        return dsi_phy_pll_toggle((*(m_ctrl)).phy, ((0 as i32)) != 0);
    }
    0 as i32
}

// source line 3272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_configure(mut r#priv: *mut core::ffi::c_void, mut commit: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = ((r#priv) as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut pll_res: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if is_skip_op_required(display) {
        return (0 as i32);
    }
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    if (((!(!((*(m_ctrl)).phy).is_null()))) || ((!(!((*(m_ctrl)).ctrl).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PHY not found\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((22 as i32)).wrapping_neg();
    }
    pll_res = (*((*(m_ctrl)).phy)).pll;
    if (!(!(pll_res).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PLL res not found\n\0".as_ptr()) as *const u8), (*(display)).name);
        return ((22 as i32)).wrapping_neg();
    }
    ctrl = (*(m_ctrl)).ctrl;
    (*(pll_res)).byteclk_rate = ((((*(ctrl)).clk_freq).byte_clk_rate) as i64);
    (*(pll_res)).pclk_rate = ((((*(ctrl)).clk_freq).pix_clk_rate) as i64);
    rc = dsi_phy_configure((*(m_ctrl)).phy, commit);
    return rc;
}

// source line 3309
unsafe extern "C" fn dsi_display_phy_reset_config(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_phy_reset_config((*(ctrl)).ctrl, enable);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to %s phy reset, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, (if (((enable) as i32)) != 0 { ((b"mask\0".as_ptr()) as *mut u8) } else { ((b"unmask\0".as_ptr()) as *mut u8) }), rc);
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 3328
unsafe extern "C" fn dsi_display_toggle_resync_fifo(mut display: *mut dsi_display) {
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_phy_toggle_resync_fifo((*(ctrl)).phy);
        }
    }
    if dsi_is_type_cphy((((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_phy_reset_clk_en_sel((*(ctrl)).phy);
        }
    }
}

// source line 3356
unsafe extern "C" fn dsi_display_ctrl_update(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error_host_deinit: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_host_timing_update((*(ctrl)).ctrl);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to update host_%d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                    break '__lbl_error_host_deinit;
                }
            }
        }
        return (0 as i32);
    } // label: error_host_deinit
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_ctrl_host_deinit((*(ctrl)).ctrl);
        }
    }
    return rc;
    0 as i32
}

// source line 3382
unsafe extern "C" fn dsi_display_ctrl_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    '__lbl_error_host_deinit: {
        rc = (0 as i32);
        skip_op = is_skip_op_required(display);
        if (((!((*((*(display)).panel)).ulps_suspend_enabled))) || ((!((*(display)).ulps_enabled)))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_host_init((*(ctrl)).ctrl, skip_op);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to init host_%d, skip_op=%d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, ((skip_op) as i32), rc);
                        break '__lbl_error_host_deinit;
                    }
                }
            }
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_update_host_state((*(ctrl)).ctrl, (((5 as i32)) as u32), ((1 as i32)) != 0);
                    if (rc) != 0 {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: host init update failed rc=%d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
            }
        }
        return rc;
    } // label: error_host_deinit
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_ctrl_host_deinit((*(ctrl)).ctrl);
        }
    }
    return rc;
    0 as i32
}

// source line 3428
unsafe extern "C" fn dsi_display_ctrl_deinit(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_host_deinit((*(ctrl)).ctrl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit host_%d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
            }
        }
    }
    return rc;
}

// source line 3446
unsafe extern "C" fn dsi_display_ctrl_host_enable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    '__lbl_error: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            skip_op = is_skip_op_required(display);
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_set_host_engine_state((*(m_ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]enable host engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_ctrl_set_host_engine_state((*(ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] enable host engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                        break '__lbl_error_disable_master;
                    }
                }
            }
            return rc;
        } // label: error_disable_master
        dsi_ctrl_set_host_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
    } // label: error
    return rc;
    0 as i32
}

// source line 3486
unsafe extern "C" fn dsi_display_ctrl_host_disable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    '__lbl_error: {
        rc = (0 as i32);
        skip_op = is_skip_op_required(display);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || ((!((*((*(ctrl)).ctrl)).post_tx_queued)))) {
                    continue '__kf_loop_1;
                }
                { let mut _wq: *mut workqueue_struct = (*(display)).post_cmd_tx_workq;
__flush_workqueue(_wq);
 };
                cancel_work_sync((((&raw mut (*((*(ctrl)).ctrl)).post_cmd_tx_work)) as *mut work_struct));
                (*((*(ctrl)).ctrl)).post_tx_queued = ((0 as i32)) != 0;
            }
        }
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
        if ((((((*((*(display)).panel)).ulps_suspend_enabled) as i32)) != 0) && ((!((((((*((*(m_ctrl)).phy)).hw).ops).ulps_ops).ulps_request).is_some())))) {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_update_host_state((*(ctrl)).ctrl, (((3 as i32)) as u32), ((0 as i32)) != 0);
                    if (rc) != 0 {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: host state update failed %d\n\0".as_ptr()) as *const u8), rc);
                    }
                }
            }
            return rc;
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                    continue '__kf_loop_3;
                }
                rc = dsi_ctrl_set_host_engine_state((*(ctrl)).ctrl, (0 as u32), skip_op);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable host engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                }
            }
        }
        rc = dsi_ctrl_set_host_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable mhost engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3552
unsafe extern "C" fn dsi_display_vid_engine_enable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    '__lbl_error: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            skip_op = is_skip_op_required(display);
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).video_master_idx) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_set_vid_engine_state((*(m_ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] enable mvid engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_ctrl_set_vid_engine_state((*(ctrl)).ctrl, (((1 as i32)) as u32), skip_op);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] enable vid engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                        break '__lbl_error_disable_master;
                    }
                }
            }
            return rc;
        } // label: error_disable_master
        dsi_ctrl_set_vid_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
    } // label: error
    return rc;
    0 as i32
}

// source line 3592
unsafe extern "C" fn dsi_display_vid_engine_disable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = is_skip_op_required(display);
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).video_master_idx) as isize))) as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_ctrl_set_vid_engine_state((*(ctrl)).ctrl, (0 as u32), skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable vid engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
            }
        }
    }
    rc = dsi_ctrl_set_vid_engine_state((*(m_ctrl)).ctrl, (0 as u32), skip_op);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] disable mvid engine failed, skip_op:%d rc:%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
    }
    return rc;
}

// source line 3623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_enable(mut display: *mut dsi_display, mut m_src: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = false;
    '__lbl_error: {
        '__lbl_error_disable_master: {
            rc = (0 as i32);
            skip_op = is_skip_op_required(display);
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_phy_enable((*(m_ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), m_src, ((1 as i32)) != 0, skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI PHY, skip_op=%d rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_phy_enable((*(ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), (((2 as i32)) as u32), ((1 as i32)) != 0, skip_op);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI PHY, skip_op: %d rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
                        break '__lbl_error_disable_master;
                    }
                }
            }
            return rc;
        } // label: error_disable_master
        dsi_phy_disable((*(m_ctrl)).phy, skip_op);
    } // label: error
    return rc;
    0 as i32
}

// source line 3663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_disable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut skip_op: bool = is_skip_op_required(display);
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                continue '__kf_loop_1;
            }
            rc = dsi_phy_disable((*(ctrl)).phy, skip_op);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI PHY, skip_op=%d rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
            }
        }
    }
    rc = dsi_phy_disable((*(m_ctrl)).phy, skip_op);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI PHY, skip_op=%d rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, ((skip_op) as i32), rc);
    }
    return rc;
}

// source line 3692
unsafe extern "C" fn dsi_display_wake_up(mut display: *mut dsi_display) -> i32 {
    return (0 as i32);
}

// source line 3697
unsafe extern "C" fn dsi_display_broadcast_cmd(mut display: *mut dsi_display, mut cmd: *mut dsi_cmd_desc, mut do_peripheral_flush: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut flags: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        flags = (0 as u32);
        if phy_pll_bypass(display) {
            return (0 as i32);
        }
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                flags = (*(cmd)).ctrl_flags;
                if ((ctrl) == (m_ctrl)) {
                    { let __old = flags; let __nv = (__old | ((((4 as u64)) as u32))); flags = __nv; __nv };
                }
                rc = dsi_ctrl_transfer_prepare((*(ctrl)).ctrl, flags);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] prepare for cmd transfer failed,rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    if ((ctrl) != (m_ctrl)) {
                        dsi_ctrl_transfer_unprepare((*(m_ctrl)).ctrl, ((((((flags) as u64)) | ((4 as u64)))) as u32));
                    }
                    return rc;
                }
            }
        }
        { let __lp = ((&raw mut (*(cmd)).ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as u64)) as u32))); *__lp = __nv; __nv };
        rc = dsi_ctrl_cmd_transfer((*(m_ctrl)).ctrl, cmd, do_peripheral_flush);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd transfer failed on master,rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(cmd)).ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as u64)))) as u32))); *__lp = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if ((ctrl) == (m_ctrl)) {
                    continue '__kf_loop_2;
                }
                rc = dsi_ctrl_cmd_transfer((*(ctrl)).ctrl, cmd, do_peripheral_flush);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd transfer failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
                rc = dsi_ctrl_cmd_tx_trigger((*(ctrl)).ctrl, (*(cmd)).ctrl_flags);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd trigger failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        rc = dsi_ctrl_cmd_tx_trigger((*(m_ctrl)).ctrl, (((((((*(cmd)).ctrl_flags) as u64)) | ((4 as u64)))) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd trigger failed for master, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            flags = (*(cmd)).ctrl_flags;
            if ((ctrl) == (m_ctrl)) {
                { let __old = flags; let __nv = (__old | ((((4 as u64)) as u32))); flags = __nv; __nv };
            }
            dsi_ctrl_transfer_unprepare((*(ctrl)).ctrl, flags);
        }
    }
    return rc;
    0 as i32
}

// source line 3778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_phy_sw_reset(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((is_skip_op_required(display)) as i32)) != 0) || ((((phy_pll_bypass(display)) as i32)) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: cont splash/trusted vm use case, phy sw reset not required\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
        rc = dsi_ctrl_phy_sw_reset((*(m_ctrl)).ctrl);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to reset phy, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                    continue '__kf_loop_1;
                }
                rc = dsi_ctrl_phy_sw_reset((*(ctrl)).ctrl);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to reset phy, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3820
unsafe extern "C" fn dsi_host_attach(mut host: *mut mipi_dsi_host, mut dsi: *mut mipi_dsi_device) -> i32 {
    return (0 as i32);
}

// source line 3826
unsafe extern "C" fn dsi_host_detach(mut host: *mut mipi_dsi_host, mut dsi: *mut mipi_dsi_device) -> i32 {
    return (0 as i32);
}

// source line 3832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_host_transfer_sub(mut host: *mut mipi_dsi_host, mut cmd: *mut dsi_cmd_desc, mut do_peripheral_flush: bool) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(host).is_null()))) || ((!(!(cmd).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        display = { {
}
(((((((host) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1552 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
        if phy_pll_bypass(display) {
            return (0 as i32);
        }
        if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ESD recovery pending\n\0".as_ptr()) as *const u8));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!(ctrl).is_null()))) || ((!(!((*(ctrl)).ctrl).is_null())))) {
                        continue '__kf_loop_1;
                    }
                    if ((((((((*((*(ctrl)).ctrl)).pending_cmd_flags) as u64)) & ((32 as u64)))) != 0) && ((((*((*(ctrl)).ctrl)).cmd_len) != ((0 as u32))))) {
                        dsi_ctrl_transfer_cleanup((*(ctrl)).ctrl);
                        (*((*(ctrl)).ctrl)).cmd_len = (0 as u32);
                    }
                }
            }
            return (0 as i32);
        }
        rc = dsi_display_wake_up(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to wake up display, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        if (((*(display)).tx_cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object))) {
            rc = dsi_host_alloc_cmd_tx_buffer(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate cmd tx buffer memory\n\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        if ((((((*(cmd)).msg).r#type) as i32)) == ((6 as i32))) {
            { let __lp = ((&raw mut (*(cmd)).ctrl_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        }
        mi_dsi_print_register_value_log((*(display)).panel, cmd);
        dsi_display_set_cmd_tx_ctrl_flags(display, cmd);
        if ((((((*(cmd)).ctrl_flags) as u64)) & ((2 as u64)))) != 0 {
            rc = dsi_display_broadcast_cmd(display, cmd, do_peripheral_flush);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd broadcast failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error;
            }
        } else {
            idx = (((*(cmd)).ctrl) as i32);
            rc = dsi_ctrl_transfer_prepare(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((idx) as isize))).ctrl, (*(cmd)).ctrl_flags);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to prepare for command transfer: %d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            rc = dsi_ctrl_cmd_transfer(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((idx) as isize))).ctrl, cmd, do_peripheral_flush);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] cmd transfer failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            }
            dsi_ctrl_transfer_unprepare(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((idx) as isize))).ctrl, (*(cmd)).ctrl_flags);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3912
unsafe extern "C" fn dsi_host_transfer(mut host: *mut mipi_dsi_host, mut msg: *const mipi_dsi_msg) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut cmd: dsi_cmd_desc = core::mem::zeroed::<dsi_cmd_desc>();
    if (!(!(msg).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return (0 as i64);
    }
    memcpy((((((&raw mut (cmd).msg)) as *mut mipi_dsi_msg)) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (40u64));
    (cmd).ctrl = (0 as u32);
    (cmd).post_wait_ms = (0 as u32);
    (cmd).ctrl_flags = (0 as u32);
    rc = dsi_host_transfer_sub(host, (((&raw mut (cmd))) as *mut dsi_cmd_desc), ((0 as i32)) != 0);
    return ((rc) as i64);
}

// source line 3939
unsafe extern "C" fn dsi_display_mipi_host_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut host: *mut mipi_dsi_host = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_host);
    '__lbl_error: {
        rc = (0 as i32);
        host = (((&raw mut (*(display)).host)) as *mut mipi_dsi_host);
        (*(host)).dev = (((&raw mut (*((*(display)).pdev)).dev)) as *mut device);
        (*(host)).ops = (((((&raw mut (dsi_host_ops))) as *mut mipi_dsi_host_ops)) as *const mipi_dsi_host_ops);
        rc = mipi_dsi_host_register(host);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to register mipi dsi host, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3957
unsafe extern "C" fn dsi_display_mipi_host_deinit(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut host: *mut mipi_dsi_host = (((&raw mut (*(display)).host)) as *mut mipi_dsi_host);
    mipi_dsi_host_unregister(host);
    (*(host)).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    (*(host)).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const mipi_dsi_host_ops);
    return rc;
}

// source line 3970
unsafe extern "C" fn dsi_display_check_prefix(mut clk_prefix: *const u8, mut clk_name: *const u8) -> bool {
    return (!((!(!(strnstr(clk_name, clk_prefix, strlen(clk_name))).is_null()))));
}

// source line 3976
unsafe extern "C" fn dsi_display_get_clocks_count(mut display: *mut dsi_display, mut dsi_clk_name: *mut u8) -> i32 {
    if !((*(display)).fw).is_null() {
        return dsi_parser_count_strings((((*(display)).parser_node) as *const device_node), ((dsi_clk_name) as *const u8));
    } else {
        return of_property_count_strings((((*(display)).panel_node) as *const device_node), ((dsi_clk_name) as *const u8));
    }
    0 as i32
}

// source line 3987
unsafe extern "C" fn dsi_display_get_clock_name(mut display: *mut dsi_display, mut dsi_clk_name: *mut u8, mut index: i32, mut clk_name: *mut *const u8) {
    if !((*(display)).fw).is_null() {
        dsi_parser_read_string_index((((*(display)).parser_node) as *const device_node), ((dsi_clk_name) as *const u8), index, clk_name);
    } else {
        of_property_read_string_index((((*(display)).panel_node) as *const device_node), ((dsi_clk_name) as *const u8), index, clk_name);
    }
}

// source line 3999
unsafe extern "C" fn dsi_display_clocks_init(mut display: *mut dsi_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut num_clk: i32 = 0 as i32;
    let mut clk_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pll_byte: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pll_dsi: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut esync_clk_rcg: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut dsi_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut pll: *mut dsi_clk_link_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_link_set);
    let mut dsi_clock_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_error: {
        rc = (0 as i32);
        num_clk = (0 as i32);
        pll_byte = ((b"pll_byte\0".as_ptr()) as *const u8);
        pll_dsi = ((b"pll_dsi\0".as_ptr()) as *const u8);
        pll = (((&raw mut ((*(display)).clock_info).pll_clks)) as *mut dsi_clk_link_set);
        if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            dsi_clock_name = ((b"qcom,dsi-select-clocks\0".as_ptr()) as *mut u8);
        } else {
            dsi_clock_name = ((b"qcom,dsi-select-sec-clocks\0".as_ptr()) as *mut u8);
        }
        num_clk = dsi_display_get_clocks_count(display, dsi_clock_name);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_clk))) { break '__kf_loop_1; }
                dsi_display_get_clock_name(display, dsi_clock_name, i, (((&raw mut (clk_name))) as *mut *const u8));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: clock name:%s\n\0".as_ptr()) as *const u8), clk_name);
                dsi_clk = devm_clk_get((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), clk_name);
                if IS_ERR_OR_NULL(((dsi_clk) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((dsi_clk) as *const core::ffi::c_void))) as i32);
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get %s, rc=%d\n\0".as_ptr()) as *const u8), clk_name, rc);
                    if dsi_display_check_prefix(pll_byte, clk_name) {
                        (*(pll)).byte_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                        break '__lbl_error;
                    }
                    if dsi_display_check_prefix(pll_dsi, clk_name) {
                        (*(pll)).pixel_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                        break '__lbl_error;
                    }
                }
                if dsi_display_check_prefix(pll_byte, clk_name) {
                    (*(pll)).byte_clk = dsi_clk;
                    continue '__kf_loop_1;
                }
                if dsi_display_check_prefix(pll_dsi, clk_name) {
                    (*(pll)).pixel_clk = dsi_clk;
                    continue '__kf_loop_1;
                }
            }
        }
        if ((*((*(display)).panel)).esync_caps).esync_support {
            esync_clk_rcg = devm_clk_get((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), ((b"esync_clk_rcg\0".as_ptr()) as *const u8));
            if __kforge_is_err(((esync_clk_rcg) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err(((esync_clk_rcg) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: panel needs esync, but failed to get esync_clk_rcg, rc=%d\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            rc = clk_set_parent(esync_clk_rcg, (*(pll)).pixel_clk);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set esync_clk parent, rc=%d\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        return (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 4070
unsafe extern "C" fn dsi_display_clk_ctrl_cb(mut r#priv: *mut core::ffi::c_void, mut clk_state_info: dsi_clk_ctrl_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut clk_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(r#priv).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    display = ((r#priv) as *mut dsi_display);
    if (((clk_state_info).client) == ((0 as u32))) {
        clk_handle = (*(display)).mdp_clk_handle;
    } else {
        if (((clk_state_info).client) == ((((1 as i32)) as u32))) {
            clk_handle = (*(display)).dsi_clk_handle;
        } else {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid clk handle, return error\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = dsi_display_clk_ctrl(clk_handle, (clk_state_info).clk_type, (clk_state_info).clk_state);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to %d DSI %d clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, (clk_state_info).clk_state, (clk_state_info).clk_type, rc);
        return rc;
    }
    return (0 as i32);
}

// source line 4108
unsafe extern "C" fn dsi_display_ctrl_isr_configure(mut display: *mut dsi_display, mut en: bool) {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!(ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_ctrl_isr_configure((*(ctrl)).ctrl, en);
        }
    }
}

// source line 4124
unsafe extern "C" fn dsi_display_cleanup_post_esd_failure(mut display: *mut dsi_display) {
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_phy_lane_reset((*(ctrl)).phy);
            dsi_ctrl_soft_reset((*(ctrl)).ctrl);
        }
    }
}

// source line 4139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pre_clkoff_cb(mut r#priv: *mut core::ffi::c_void, mut clk: u32, mut l_type: u32, mut new_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut display: *mut dsi_display = ((r#priv) as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (((((((clk) & ((((2 as i32)) as u32)))) != 0) && (((new_state) == ((0 as u32)))))) && ((((l_type) & ((((1 as i32)) as u32)))) != 0)) {
        if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            dsi_display_cleanup_post_esd_failure(display);
        }
        if ((*((*(display)).panel)).host_config).force_hs_clk_lane {
            _dsi_display_continuous_clk_ctrl(display, ((0 as i32)) != 0);
        }
        if (!(dsi_panel_initialized((*(display)).panel))) {
            if (*((*(display)).panel)).ulps_suspend_enabled {
                rc = dsi_display_set_ulps(display, ((1 as i32)) != 0);
            }
        } else {
            if dsi_panel_ulps_feature_enabled((*(display)).panel) {
                rc = dsi_display_set_ulps(display, ((1 as i32)) != 0);
            }
        }
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed enable ulps, rc = %d\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkoff_cb\0".as_ptr()) as *const u8), rc);
        }
    }
    if (((((((clk) & ((((2 as i32)) as u32)))) != 0) && (((new_state) == ((0 as u32)))))) && ((((l_type) & ((((2 as i32)) as u32)))) != 0)) {
        rc = dsi_display_config_clk_gating(display, ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable clk gating, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    if (((((clk) & ((((1 as i32)) as u32)))) != 0) && (((new_state) == ((0 as u32))))) {
        if (((((dsi_panel_initialized((*(display)).panel)) as i32)) != 0) || (((((*((*(display)).panel)).ulps_suspend_enabled) as i32)) != 0)) {
            dsi_display_mgr_phy_idle_off(display);
            rc = dsi_display_set_clamp(display, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to enable dsi clamps. rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkoff_cb\0".as_ptr()) as *const u8), rc);
            }
            rc = dsi_display_phy_reset_config(display, ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to reset phy, rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkoff_cb\0".as_ptr()) as *const u8), rc);
            }
        } else {
            rc = dsi_display_set_ulps(display, ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable ulps. rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkoff_cb\0".as_ptr()) as *const u8), rc);
            }
        }
        dsi_display_ctrl_irq_update(display, ((0 as i32)) != 0);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                dsi_ctrl_cache_misr((*(ctrl)).ctrl);
            }
        }
    }
    return rc;
}

// source line 4236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_post_clkon_cb(mut r#priv: *mut core::ffi::c_void, mut clk: u32, mut l_type: u32, mut curr_state: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut mmss_clamp: bool = false;
    '__lbl_error: {
        rc = (0 as i32);
        display = ((r#priv) as *mut dsi_display);
        mmss_clamp = ((0 as i32)) != 0;
        if (((((clk) & ((((2 as i32)) as u32)))) != 0) && ((((l_type) & ((((1 as i32)) as u32)))) != 0)) {
            mmss_clamp = (*(display)).clamp_enabled;
            if mmss_clamp {
                dsi_display_ctrl_setup(display);
            }
            if ((((((*(display)).phy_idle_power_off) as i32)) != 0) || ((((mmss_clamp) as i32)) != 0)) {
                dsi_display_mgr_phy_idle_on(display);
            }
            if ((((((*(display)).ulps_enabled) as i32)) != 0) && ((((mmss_clamp) as i32)) != 0)) {
                (*(display)).ulps_enabled = ((0 as i32)) != 0;
                rc = dsi_display_set_ulps(display, ((1 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to enter ULPS. rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_post_clkon_cb\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            rc = dsi_display_phy_reset_config(display, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to reset phy, rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_post_clkon_cb\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
            rc = dsi_display_set_clamp(display, ((0 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to disable dsi clamps. rc=%d\n\0".as_ptr()) as *const u8), ((b"dsi_post_clkon_cb\0".as_ptr()) as *const u8), rc);
                break '__lbl_error;
            }
        }
        if (((((clk) & ((((2 as i32)) as u32)))) != 0) && ((((l_type) & ((((2 as i32)) as u32)))) != 0)) {
            if (!((*(display)).is_cont_splash_enabled)) {
                dsi_display_toggle_resync_fifo(display);
            }
            if (*(display)).ulps_enabled {
                rc = dsi_display_set_ulps(display, ((0 as i32)) != 0);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: failed to disable ulps, rc= %d\n\0".as_ptr()) as *const u8), ((b"dsi_post_clkon_cb\0".as_ptr()) as *const u8), rc);
                    break '__lbl_error;
                }
            }
            if ((*((*(display)).panel)).host_config).force_hs_clk_lane {
                _dsi_display_continuous_clk_ctrl(display, ((1 as i32)) != 0);
            }
            rc = dsi_display_config_clk_gating(display, ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable clk gating %d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error;
            }
        }
        if (((clk) & ((((1 as i32)) as u32)))) != 0 {
            dsi_display_ctrl_irq_update(display, ((1 as i32)) != 0);
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 4338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_post_clkoff_cb(mut r#priv: *mut core::ffi::c_void, mut clk_type: u32, mut l_type: u32, mut curr_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = ((r#priv) as *mut dsi_display);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Invalid arg\n\0".as_ptr()) as *const u8), ((b"dsi_post_clkoff_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((clk_type) & ((((2 as i32)) as u32)))) != 0) && (((curr_state) == ((0 as u32)))))) && (((l_type) == ((((2 as i32)) as u32))))) {
        if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            dsi_display_phy_sw_reset(display);
        }
    }
    if (((((clk_type) & ((((1 as i32)) as u32)))) != 0) && (((curr_state) == ((0 as u32))))) {
        rc = dsi_display_phy_power_off(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to power off PHY, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
        rc = dsi_display_ctrl_power_off(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to power DSI vregs, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    return rc;
}

// source line 4373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pre_clkon_cb(mut r#priv: *mut core::ffi::c_void, mut clk_type: u32, mut l_type: u32, mut new_state: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = ((r#priv) as *mut dsi_display);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: invalid input\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkon_cb\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((clk_type) & ((((1 as i32)) as u32)))) != 0) && (((new_state) == ((((1 as i32)) as u32))))) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: updating power states for ctrl and phy\n\0".as_ptr()) as *const u8));
        rc = dsi_display_ctrl_power_on(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to power on dsi controllers, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            return rc;
        }
        rc = dsi_display_phy_power_on(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to power on dsi phy, rc = %d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            return rc;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: Enable DSI core power\n\0".as_ptr()) as *const u8), ((b"dsi_pre_clkon_cb\0".as_ptr()) as *const u8));
    }
    return rc;
}

// source line 4417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_lp2_load(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(display_ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            ctrl = (*(display_ctrl)).ctrl;
            rc = dsi_ctrl_set_lp2_load(ctrl, enable);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set lp2 load for dsi ctrl, rc = %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
        }
    }
    panel = (*(display)).panel;
    rc = dsi_panel_set_lp2_load(panel, enable);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set lp2 load for dsi panel, rc = %d\n\0".as_ptr()) as *const u8), rc);
        return rc;
    }
    return rc;
}

// source line 4455
unsafe extern "C" fn __set_lane_map_v2(mut lane_map_v2: *mut u8, mut lane0: u32, mut lane1: u32, mut lane2: u32, mut lane3: u32) {
    (*(lane_map_v2).wrapping_offset(((0 as i32)) as isize)) = ((lane0) as u8);
    (*(lane_map_v2).wrapping_offset(((1 as i32)) as isize)) = ((lane1) as u8);
    (*(lane_map_v2).wrapping_offset(((2 as i32)) as isize)) = ((lane2) as u8);
    (*(lane_map_v2).wrapping_offset(((3 as i32)) as isize)) = ((lane3) as u8);
}

// source line 4467
unsafe extern "C" fn dsi_display_parse_lane_map(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut temp: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    '__lbl_set_default: {
        rc = (0 as i32);
        i = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        utils = (((&raw mut (*((*(display)).panel)).utils)) as *mut dsi_parser_utils);
        rc = (((*(utils)).read_u32_array).unwrap_unchecked())(((((*((*(display)).pdev)).dev).of_node) as *const device_node), ((b"qcom,lane-map-v2\0".as_ptr()) as *const u8), (((&raw mut (temp))) as *mut u32), (((4 as i32)) as u64));
        if (!((rc) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8)).wrapping_offset((i) as isize)) = (((((1 as u64)) << (((*((((&raw mut (temp))) as *mut u32)).wrapping_offset((i) as isize))) as u32))) as u8);
                }
            }
            return (0 as i32);
        } else {
            if ((rc) != (((22 as i32)).wrapping_neg())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Incorrect mapping, configuring default\n\0".as_ptr()) as *const u8));
                break '__lbl_set_default;
            }
        }
        data = ((of_get_property(((((*((*(display)).pdev)).dev).of_node) as *const device_node), ((b"qcom,lane-map\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!(data).is_null())) {
            break '__lbl_set_default;
        }
        if (!((strcmp(data, ((b"lane_map_3012\0".as_ptr()) as *const u8))) != 0)) {
            ((*(display)).lane_map).lane_map_v1 = (((1 as i32)) as u32);
            __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((2 as i32)) as u32), (((4 as i32)) as u32), (((8 as i32)) as u32), (((1 as i32)) as u32));
        } else {
            if (!((strcmp(data, ((b"lane_map_2301\0".as_ptr()) as *const u8))) != 0)) {
                ((*(display)).lane_map).lane_map_v1 = (((2 as i32)) as u32);
                __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((4 as i32)) as u32), (((8 as i32)) as u32), (((1 as i32)) as u32), (((2 as i32)) as u32));
            } else {
                if (!((strcmp(data, ((b"lane_map_1230\0".as_ptr()) as *const u8))) != 0)) {
                    ((*(display)).lane_map).lane_map_v1 = (((3 as i32)) as u32);
                    __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((8 as i32)) as u32), (((1 as i32)) as u32), (((2 as i32)) as u32), (((4 as i32)) as u32));
                } else {
                    if (!((strcmp(data, ((b"lane_map_0321\0".as_ptr()) as *const u8))) != 0)) {
                        ((*(display)).lane_map).lane_map_v1 = (((4 as i32)) as u32);
                        __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((1 as i32)) as u32), (((8 as i32)) as u32), (((4 as i32)) as u32), (((2 as i32)) as u32));
                    } else {
                        if (!((strcmp(data, ((b"lane_map_1032\0".as_ptr()) as *const u8))) != 0)) {
                            ((*(display)).lane_map).lane_map_v1 = (((5 as i32)) as u32);
                            __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((2 as i32)) as u32), (((1 as i32)) as u32), (((8 as i32)) as u32), (((4 as i32)) as u32));
                        } else {
                            if (!((strcmp(data, ((b"lane_map_2103\0".as_ptr()) as *const u8))) != 0)) {
                                ((*(display)).lane_map).lane_map_v1 = (((6 as i32)) as u32);
                                __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((4 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u32), (((8 as i32)) as u32));
                            } else {
                                if (!((strcmp(data, ((b"lane_map_3210\0".as_ptr()) as *const u8))) != 0)) {
                                    ((*(display)).lane_map).lane_map_v1 = (((7 as i32)) as u32);
                                    __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((8 as i32)) as u32), (((4 as i32)) as u32), (((2 as i32)) as u32), (((1 as i32)) as u32));
                                } else {
                                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: %s: invalid lane map %s specified. defaulting to lane_map0123\n\0".as_ptr()) as *const u8), ((b"dsi_display_parse_lane_map\0".as_ptr()) as *const u8), data);
                                    break '__lbl_set_default;
                                }
                            }
                        }
                    }
                }
            }
        }
        return (0 as i32);
    } // label: set_default
    __set_lane_map_v2((((&raw mut ((*(display)).lane_map).lane_map_v2)) as *mut u8), (((1 as i32)) as u32), (((2 as i32)) as u32), (((4 as i32)) as u32), (((8 as i32)) as u32));
    ((*(display)).lane_map).lane_map_v1 = (0 as u32);
    return (0 as i32);
    0 as i32
}

// source line 4563
unsafe extern "C" fn dsi_display_get_phandle_index(mut display: *mut dsi_display, mut propname: *const u8, mut count: i32, mut index: i32) -> i32 {
    let mut disp_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        disp_node = (*(display)).panel_node;
        val = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        rc = (0 as i32);
        val = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if ((((val) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((index) >= (count)) {
            break '__lbl_end;
        }
        if !((*(display)).fw).is_null() {
            rc = dsi_parser_read_u32_array((((*(display)).parser_node) as *const device_node), propname, val, ((count) as u64));
        } else {
            rc = of_property_read_u32_array(((disp_node) as *const device_node), propname, val, ((count) as u64));
        }
        if (rc) != 0 {
            break '__lbl_end;
        }
        rc = (((*(val).wrapping_offset((index) as isize))) as i32);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s index=%d\n\0".as_ptr()) as *const u8), propname, rc);
    } // label: end
    kfree(((val) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4597
unsafe extern "C" fn dsi_display_validate_res(mut display: *mut dsi_display) -> bool {
    let mut of_node: *mut device_node = ((*((*(display)).pdev)).dev).of_node;
    let mut it: of_phandle_iterator = core::mem::zeroed::<of_phandle_iterator>();
    let mut ctrl_avail: bool = ((0 as i32)) != 0;
    let mut phy_avail: bool = ((0 as i32)) != 0;
    of_phandle_iterator_init((((&raw mut (it))) as *mut of_phandle_iterator), ((of_node) as *const device_node), ((b"qcom,dsi-ctrl\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as i32));
    '__kf_loop_1: while ((of_phandle_iterator_next((((&raw mut (it))) as *mut of_phandle_iterator))) == ((0 as i32))) {
        { let __old = ctrl_avail; let __nv = (__old | ((((dsi_ctrl_check_resource((it).node)) as i32)) != 0)); ctrl_avail = __nv; __nv };
    }
    of_phandle_iterator_init((((&raw mut (it))) as *mut of_phandle_iterator), ((of_node) as *const device_node), ((b"qcom,dsi-phy\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as i32));
    '__kf_loop_2: while ((of_phandle_iterator_next((((&raw mut (it))) as *mut of_phandle_iterator))) == ((0 as i32))) {
        { let __old = phy_avail; let __nv = (__old | ((((dsi_phy_check_resource((it).node)) as i32)) != 0)); phy_avail = __nv; __nv };
    }
    return (((((ctrl_avail) as i32)) & (((phy_avail) as i32)))) != 0;
}

// source line 4620
unsafe extern "C" fn dsi_display_get_phandle_count(mut display: *mut dsi_display, mut propname: *const u8) -> i32 {
    if !((*(display)).fw).is_null() {
        return dsi_parser_count_u32_elems((((*(display)).parser_node) as *const device_node), propname);
    } else {
        return of_property_count_u32_elems((((*(display)).panel_node) as *const device_node), propname);
    }
    0 as i32
}

// source line 4631
unsafe extern "C" fn dsi_display_parse_dt(mut display: *mut dsi_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut phy_count: u32 = 0 as u32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut dsi_ctrl_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dsi_phy_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut index: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        phy_count = (0 as u32);
        of_node = ((*((*(display)).pdev)).dev).of_node;
        if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            dsi_ctrl_name = ((b"qcom,dsi-ctrl-num\0".as_ptr()) as *mut u8);
            dsi_phy_name = ((b"qcom,dsi-phy-num\0".as_ptr()) as *mut u8);
        } else {
            dsi_ctrl_name = ((b"qcom,dsi-sec-ctrl-num\0".as_ptr()) as *mut u8);
            dsi_phy_name = ((b"qcom,dsi-sec-phy-num\0".as_ptr()) as *mut u8);
        }
        (*(display)).ctrl_count = ((dsi_display_get_phandle_count(display, ((dsi_ctrl_name) as *const u8))) as u32);
        phy_count = ((dsi_display_get_phandle_count(display, ((dsi_phy_name) as *const u8))) as u32);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ctrl count=%d, phy count=%d\n\0".as_ptr()) as *const u8), (*(display)).ctrl_count, phy_count);
        if (((!((phy_count) != 0))) || ((!(((*(display)).ctrl_count) != 0)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no ctrl/phys found\n\0".as_ptr()) as *const u8));
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((phy_count) != ((*(display)).ctrl_count)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: different ctrl and phy counts\n\0".as_ptr()) as *const u8));
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                index = dsi_display_get_phandle_index(display, ((dsi_ctrl_name) as *const u8), (((*(display)).ctrl_count) as i32), i);
                (*(ctrl)).ctrl_of_node = of_parse_phandle(((of_node) as *const device_node), ((b"qcom,dsi-ctrl\0".as_ptr()) as *const u8), index);
                of_node_put((*(ctrl)).ctrl_of_node);
                index = dsi_display_get_phandle_index(display, ((dsi_phy_name) as *const u8), (((*(display)).ctrl_count) as i32), i);
                (*(ctrl)).phy_of_node = of_parse_phandle(((of_node) as *const device_node), ((b"qcom,dsi-phy\0".as_ptr()) as *const u8), index);
                of_node_put((*(ctrl)).phy_of_node);
            }
        }
        dsi_display_parse_te_data(display);
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ((*((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))).node_of = of_graph_get_remote_node(((of_node) as *const device_node), (0 as u32), ((i) as u32));
                if !(((*((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))).node_of).is_null() {
                    { let __lp = ((&raw mut (*(display)).ext_bridge_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    break '__kf_loop_2;
                }
            }
        }
        dsi_display_parse_demura_data(display);
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: success\n\0".as_ptr()) as *const u8));
    } // label: error
    return rc;
    0 as i32
}

// source line 4702
unsafe extern "C" fn dsi_display_validate_panel_resources(mut display: *mut dsi_display) -> bool {
    if ((((((*((*(display)).panel)).ctl_op_sync) as i32)) != 0) && ((!((*(display)).is_master)))) {
        return ((1 as i32)) != 0;
    }
    if (!(is_sim_panel(display))) {
        if (((!(((*((*(display)).panel)).host_config).ext_bridge_mode))) && ((!(gpio_is_valid(((*((*(display)).panel)).reset_config).reset_gpio))))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid reset gpio for the panel\n\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 4718
unsafe extern "C" fn dsi_display_check_sync_mode(mut display: *mut dsi_display) {
    let mut dsi_sec_clock_name: *mut u8 = ((b"qcom,dsi-select-sec-clocks\0".as_ptr()) as *mut u8);
    let mut num_sec_clk: i32 = 0 as i32;
    let mut m_clk: [*const u8; 2] = { let mut __init: [*const u8; 2] = core::mem::zeroed();
__init[0] = ((b"pll_byte_mclk\0".as_ptr()) as *const u8);
__init[1] = ((b"pll_dsi_mclk\0".as_ptr()) as *const u8);
__init };
    let mut sec_clk: [*const u8; 2] = core::mem::zeroed::<[*const u8; 2]>();
    let mut i: i32 = 0 as i32;
    num_sec_clk = dsi_display_get_clocks_count(display, dsi_sec_clock_name);
    if ((num_sec_clk) <= ((0 as i32))) {
        (*((*(display)).panel)).ctl_op_sync = ((0 as i32)) != 0;
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_sec_clk))) { break '__kf_loop_1; }
            dsi_display_get_clock_name(display, dsi_sec_clock_name, i, (((((((&raw mut (sec_clk))) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            if (strcmp((*((((&raw mut (m_clk))) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (sec_clk))) as *mut *const u8)).wrapping_offset((i) as isize)))) != 0 {
                (*((*(display)).panel)).ctl_op_sync = ((0 as i32)) != 0;
                return;
            }
        }
    }
    (*((*(display)).panel)).ctl_op_sync = ((1 as i32)) != 0;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: sync mode detected\n\0".as_ptr()) as *const u8));
}

// source line 4746
unsafe extern "C" fn dsi_display_res_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut host: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    '__lbl_error_ctrl_put: {
        '__lbl_error_panel_put: {
            rc = (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    (*(ctrl)).ctrl = dsi_ctrl_get((*(ctrl)).ctrl_of_node);
                    if IS_ERR_OR_NULL((((*(ctrl)).ctrl) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(ctrl)).ctrl) as *const core::ffi::c_void))) as i32);
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get dsi controller, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        (*(ctrl)).ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
                        break '__lbl_error_ctrl_put;
                    }
                    (*(ctrl)).phy = dsi_phy_get((*(ctrl)).phy_of_node);
                    if IS_ERR_OR_NULL((((*(ctrl)).phy) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(ctrl)).phy) as *const core::ffi::c_void))) as i32);
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get phy controller, rc=%d\n\0".as_ptr()) as *const u8), rc);
                        dsi_ctrl_put((*(ctrl)).ctrl);
                        (*(ctrl)).phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
                        break '__lbl_error_ctrl_put;
                    }
                }
            }
            (*(display)).panel = dsi_panel_get((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), (*(display)).panel_node, (*(display)).parser_node, (*(display)).display_type, (*(display)).cmdline_topology, (*(display)).trusted_vm_env);
            if IS_ERR_OR_NULL((((*(display)).panel) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*(display)).panel) as *const core::ffi::c_void))) as i32);
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get panel, rc=%d\n\0".as_ptr()) as *const u8), rc);
                (*(display)).panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
                break '__lbl_error_ctrl_put;
            }
            { let __lp = ((&raw mut (*((*(display)).panel)).te_using_watchdog_timer)) as *mut bool; let __old = *__lp; let __nv = (__old | (((((*(display)).sw_te_using_wd) as i32)) != 0)); *__lp = __nv; __nv };
            dsi_display_check_sync_mode(display);
            if (!(dsi_display_validate_panel_resources(display))) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_error_panel_put;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    phy = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).phy;
                    host = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
                    ((*(phy)).cfg).force_clk_lane_hs = ((*((*(display)).panel)).host_config).force_hs_clk_lane;
                    ((*(phy)).cfg).phy_type = ((*((*(display)).panel)).host_config).phy_type;
                    if (((((((*((*(display)).panel)).dyn_clk_caps).dyn_clk_support) as i32)) != 0) && ((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))))) {
                        dsi_phy_pll_parse_dfps_data(phy);
                    }
                    (((*(phy)).cfg).split_link).enabled = ((*(host)).split_link).enabled;
                    (((*(phy)).cfg).split_link).num_sublinks = ((*(host)).split_link).num_sublinks;
                    (((*(phy)).cfg).split_link).lanes_per_sublink = ((*(host)).split_link).lanes_per_sublink;
                }
            }
            rc = dsi_display_parse_lane_map(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Lane map not found, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error_panel_put;
            }
            rc = dsi_display_clocks_init(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to parse clock data, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_error_panel_put;
            }
            if (*(display)).trusted_vm_env {
                (*(display)).is_active = ((0 as i32)) != 0;
                (*(display)).hw_ownership = ((0 as i32)) != 0;
            } else {
                (*(display)).is_active = ((1 as i32)) != 0;
                (*(display)).hw_ownership = ((1 as i32)) != 0;
            }
            INIT_LIST_HEAD((((&raw mut (*(display)).list)) as *mut list_head));
            return (0 as i32);
        } // label: error_panel_put
        dsi_panel_put((*(display)).panel);
    } // label: error_ctrl_put
    {
        i = ((i).wrapping_sub((1 as i32)));
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_3; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_ctrl_put((*(ctrl)).ctrl);
            dsi_phy_put((*(ctrl)).phy);
        }
    }
    return rc;
    0 as i32
}

// source line 4855
unsafe extern "C" fn dsi_display_res_deinit(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            dsi_phy_put((*(ctrl)).phy);
            dsi_ctrl_put((*(ctrl)).ctrl);
        }
    }
    if !((*(display)).panel).is_null() {
        dsi_panel_put((*(display)).panel);
    }
    return rc;
}

// source line 4873
unsafe extern "C" fn dsi_display_validate_mode_set(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode, mut flags: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((((*(ctrl)).power_state) > ((((1 as i32)) as u32)))) || (((((*(ctrl)).phy_enabled) as i32)) != 0)) {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 4901
unsafe extern "C" fn dsi_display_is_seamless_dfps_possible(mut display: *const dsi_display, mut tgt: *const dsi_display_mode, mut dfps_type: u32) -> bool {
    let mut cur: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    if (((((!(!(display).is_null()))) || ((!(!(tgt).is_null()))))) || ((!(!((*(display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    cur = (*((*(display)).panel)).cur_mode;
    if ((((*(cur)).timing).h_active) != (((*(tgt)).timing).h_active)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.h_active differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).h_active, ((*(tgt)).timing).h_active);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).h_back_porch) != (((*(tgt)).timing).h_back_porch)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.h_back_porch differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).h_back_porch, ((*(tgt)).timing).h_back_porch);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).h_sync_width) != (((*(tgt)).timing).h_sync_width)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.h_sync_width differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).h_sync_width, ((*(tgt)).timing).h_sync_width);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).h_front_porch) != (((*(tgt)).timing).h_front_porch)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.h_front_porch differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).h_front_porch, ((*(tgt)).timing).h_front_porch);
        if ((dfps_type) != ((((3 as i32)) as u32))) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((*(cur)).timing).h_skew) != (((*(tgt)).timing).h_skew)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.h_skew differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).h_skew, ((*(tgt)).timing).h_skew);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).v_active) != (((*(tgt)).timing).v_active)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.v_active differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).v_active, ((*(tgt)).timing).v_active);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).v_back_porch) != (((*(tgt)).timing).v_back_porch)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.v_back_porch differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).v_back_porch, ((*(tgt)).timing).v_back_porch);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).v_sync_width) != (((*(tgt)).timing).v_sync_width)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.v_sync_width differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).v_sync_width, ((*(tgt)).timing).v_sync_width);
        return ((0 as i32)) != 0;
    }
    if ((((*(cur)).timing).v_front_porch) != (((*(tgt)).timing).v_front_porch)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.v_front_porch differs %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).v_front_porch, ((*(tgt)).timing).v_front_porch);
        if ((dfps_type) != ((((4 as i32)) as u32))) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((*(cur)).timing).refresh_rate) == (((*(tgt)).timing).refresh_rate)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: timing.refresh_rate identical %d %d\n\0".as_ptr()) as *const u8), ((*(cur)).timing).refresh_rate, ((*(tgt)).timing).refresh_rate);
    }
    if (((*(cur)).pixel_clk_khz) != ((*(tgt)).pixel_clk_khz)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pixel_clk_khz differs %d %d\n\0".as_ptr()) as *const u8), (*(cur)).pixel_clk_khz, (*(tgt)).pixel_clk_khz);
    }
    if (((*(cur)).dsi_mode_flags) != ((*(tgt)).dsi_mode_flags)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: flags differs %d %d\n\0".as_ptr()) as *const u8), (*(cur)).dsi_mode_flags, (*(tgt)).dsi_mode_flags);
    }
    return ((1 as i32)) != 0;
}

// source line 4999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_update_byte_intf_div(mut display: *mut dsi_display) {
    let mut config: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut phy_ver: i32 = 0 as i32;
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).cmd_master_idx) as isize))) as *mut dsi_display_ctrl);
    config = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    phy_ver = dsi_phy_get_version((*(m_ctrl)).phy);
    (*(config)).byte_intf_clk_div = (((2 as i32)) as u32);
}

// source line 5012
unsafe extern "C" fn dsi_display_update_dsi_bitrate(mut display: *mut dsi_display, mut bit_clk_rate: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dsi_disp_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut num_of_lanes: u32 = 0 as u32;
    let mut bpp: u32 = 0 as u32;
    let mut byte_intf_clk_div: u32 = 0 as u32;
    let mut bit_rate: u64 = 0 as u64;
    let mut pclk_rate: u64 = 0 as u64;
    let mut bit_rate_per_lane: u64 = 0 as u64;
    let mut byte_clk_rate: u64 = 0 as u64;
    let mut byte_intf_clk_rate: u64 = 0 as u64;
    let mut bits_per_symbol: u32 = 0 as u32;
    let mut num_of_symbols: u32 = 0 as u32;
    let mut host_cfg: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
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
    let mut __base__9: u32 = 0 as u32;
    let mut __rem__10: u32 = 0 as u32;
    let mut __base__11: u32 = 0 as u32;
    let mut __rem__12: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s:bit rate:%d\n\0".as_ptr()) as *const u8), ((b"dsi_display_update_dsi_bitrate\0".as_ptr()) as *const u8), bit_clk_rate);
                if (!(!((*(display)).panel).is_null())) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                if ((bit_clk_rate) == ((0 as u32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid bit clock rate\n\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                ((*(display)).config).bit_clk_rate_hz = ((bit_clk_rate) as u64);
                i = (0 as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32))))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                dsi_disp_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                ctrl = (*(dsi_disp_ctrl)).ctrl;
                num_of_lanes = (0 as u32);
                bits_per_symbol = (((16 as i32)) as u32);
                num_of_symbols = (((7 as i32)) as u32);
                mutex_lock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
                host_cfg = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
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
                if ((num_of_lanes) == ((0 as u32))) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid lane count\n\0".as_ptr()) as *const u8));
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                bpp = ((dsi_pixel_format_to_bpp((*(host_cfg)).dst_format)) as u32);
                bit_rate = ((((*(display)).config).bit_clk_rate_hz).wrapping_mul(((num_of_lanes) as u64)));
                bit_rate_per_lane = bit_rate;
                { let mut __base: u32 = num_of_lanes;
let mut __rem: u32 = (({ let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate_per_lane = { let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                pclk_rate = bit_rate;
                { let mut __base__1: u32 = bpp;
let mut __rem__2: u32 = (({ let __a: u64 = pclk_rate; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_rate = { let __a: u64 = pclk_rate; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 };
                if (((*(host_cfg)).phy_type) == ((0 as u32))) {
                    bit_rate_per_lane = bit_rate;
                    { let mut __base__3: u32 = num_of_lanes;
let mut __rem__4: u32 = (({ let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
bit_rate_per_lane = { let __a: u64 = bit_rate_per_lane; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 };
                    byte_clk_rate = bit_rate_per_lane;
                    { let mut __base__5: u32 = (((8 as i32)) as u32);
let mut __rem__6: u32 = (({ let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
byte_clk_rate = { let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__6 };
                    byte_intf_clk_rate = byte_clk_rate;
                    byte_intf_clk_div = (*(host_cfg)).byte_intf_clk_div;
                    { let mut __base__7: u32 = byte_intf_clk_div;
let mut __rem__8: u32 = (({ let __a: u64 = byte_intf_clk_rate; let __b: u64 = ((__base__7) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
byte_intf_clk_rate = { let __a: u64 = byte_intf_clk_rate; let __b: u64 = ((__base__7) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__8 };
                } else {
                    bit_rate_per_lane = ((bit_clk_rate) as u64);
                    { let __old = pclk_rate; let __nv = __old.wrapping_mul(((bits_per_symbol) as u64)); pclk_rate = __nv; __nv };
                    { let mut __base__9: u32 = num_of_symbols;
let mut __rem__10: u32 = (({ let __a: u64 = pclk_rate; let __b: u64 = ((__base__9) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
pclk_rate = { let __a: u64 = pclk_rate; let __b: u64 = ((__base__9) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__10 };
                    byte_clk_rate = ((bit_clk_rate) as u64);
                    { let mut __base__11: u32 = num_of_symbols;
let mut __rem__12: u32 = (({ let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__11) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
byte_clk_rate = { let __a: u64 = byte_clk_rate; let __b: u64 = ((__base__11) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__12 };
                    byte_intf_clk_rate = byte_clk_rate;
                }
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: bit_clk_rate = %llu, bit_clk_rate_per_lane = %llu\n\0".as_ptr()) as *const u8), bit_rate, bit_rate_per_lane);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: byte_clk_rate = %llu, byte_intf_clk_rate = %llu\n\0".as_ptr()) as *const u8), byte_clk_rate, byte_intf_clk_rate);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: pclk_rate = %llu\n\0".as_ptr()) as *const u8), pclk_rate);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_update_dsi_bitrate\0".as_ptr()) as *const u8), (5089 as i32), ((-1i128) as i32), i, bit_rate, byte_clk_rate, pclk_rate, (3235823343 as u32));
                ((*(ctrl)).clk_freq).byte_clk_rate = ((byte_clk_rate) as u32);
                ((*(ctrl)).clk_freq).byte_intf_clk_rate = ((byte_intf_clk_rate) as u32);
                ((*(ctrl)).clk_freq).pix_clk_rate = ((pclk_rate) as u32);
                rc = dsi_clk_set_link_frequencies((*(display)).dsi_clk_handle, (*(ctrl)).clk_freq, (*(ctrl)).cell_index);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to update link frequencies\n\0".as_ptr()) as *const u8));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((*(display)).config).esync_enabled {
                    (*(ctrl)).esync_clk_freq = pclk_rate;
                    rc = dsi_clk_set_esync_frequency((*(display)).dsi_clk_handle, (*(ctrl)).esync_clk_freq, (*(ctrl)).cell_index);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to update esync frequency\n\0".as_ptr()) as *const u8));
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                }
                ((*(ctrl)).host_config).bit_clk_rate_hz = ((bit_clk_rate) as u64);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: error
            2 => {
                mutex_unlock((((&raw mut (*(ctrl)).ctrl_lock)) as *mut mutex));
                if (rc) != 0 {
                    return rc;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 5123
unsafe extern "C" fn _dsi_display_calc_pipe_delay(mut display: *mut dsi_display, mut delay: *mut dsi_dyn_clk_delay, mut mode: *mut dsi_display_mode) {
    let mut esc_clk_rate_hz: u32 = 0 as u32;
    let mut pclk_to_esc_ratio: u32 = 0 as u32;
    let mut byte_to_esc_ratio: u32 = 0 as u32;
    let mut hr_bit_to_esc_ratio: u32 = 0 as u32;
    let mut hsync_period: u32 = (0 as u32);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut cfg: *mut dsi_phy_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_phy_cfg);
    let mut phy_ver: i32 = 0 as i32;
    m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
    dsi_ctrl = (*(m_ctrl)).ctrl;
    cfg = (((&raw mut (*((*(m_ctrl)).phy)).cfg)) as *mut dsi_phy_cfg);
    esc_clk_rate_hz = ((*(dsi_ctrl)).clk_freq).esc_clk_rate;
    pclk_to_esc_ratio = { let __a: u32 = ((*(dsi_ctrl)).clk_freq).pix_clk_rate; let __b: u32 = esc_clk_rate_hz; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    byte_to_esc_ratio = { let __a: u32 = ((*(dsi_ctrl)).clk_freq).byte_clk_rate; let __b: u32 = esc_clk_rate_hz; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    hr_bit_to_esc_ratio = { let __a: u32 = ((((*(dsi_ctrl)).clk_freq).byte_clk_rate).wrapping_mul((((4 as i32)) as u32))); let __b: u32 = esc_clk_rate_hz; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    hsync_period = ((dsi_h_total_dce((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))) as u32);
    (*(delay)).pipe_delay = { let __a: u32 = ((hsync_period).wrapping_add((((1 as i32)) as u32))); let __b: u32 = pclk_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if (!(((*((*(display)).panel)).video_config).eof_bllp_lp11_en)) {
        { let __lp = ((&raw mut (*(delay)).pipe_delay)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((({ let __a: u32 = (((17 as i32)) as u32); let __b: u32 = pclk_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u32 = (((((((21 as i32)) as u32)).wrapping_add((((((*(display)).config).common_config).t_clk_pre).wrapping_add((((1 as i32)) as u32)))))).wrapping_add((((((*(display)).config).common_config).t_clk_post).wrapping_add((((1 as i32)) as u32))))); let __b: u32 = byte_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add({ let __a: u32 = (((((((((((((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_add((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))))).wrapping_add((((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)).wrapping_mul((4 as i32)))).wrapping_add((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))))).wrapping_add((1 as i32)))))).wrapping_add((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))))).wrapping_add((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))))).wrapping_add((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))))) as u32); let __b: u32 = hr_bit_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))); *__lp = __nv; __nv };
    }
    (*(delay)).pipe_delay2 = (0 as u32);
    if ((*((*(display)).panel)).host_config).force_hs_clk_lane {
        (*(delay)).pipe_delay2 = (({ let __a: u32 = (((6 as i32)) as u32); let __b: u32 = byte_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u32 = (((((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))).wrapping_add((((((((*((((&raw mut ((*(cfg)).timing).lane_v3)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))).wrapping_add((1 as i32)))))) as u32); let __b: u32 = hr_bit_to_esc_ratio; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    }
    phy_ver = dsi_phy_get_version((*(m_ctrl)).phy);
    if ((phy_ver) <= ((1 as i32))) {
        (*(delay)).pll_delay = (((100 as i32)) as u32);
    } else {
        (*(delay)).pll_delay = (((25 as i32)) as u32);
    }
    (*(delay)).pll_delay = { let __a: u32 = (((*(delay)).pll_delay).wrapping_mul(esc_clk_rate_hz)); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 5184
unsafe extern "C" fn _dsi_display_calc_pipe_delay_prog_dr(mut display: *mut dsi_display, mut delay: *mut dsi_dyn_clk_delay, mut mode: *mut dsi_display_mode, mut cts: bool) {
    let mut dsi_ctrl: *mut dsi_ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))).ctrl;
    let mut pix_clk_rate: u64 = ((((*(dsi_ctrl)).clk_freq).pix_clk_rate) as u64);
    let mut esc_clk_rate: u64 = ((((*(dsi_ctrl)).clk_freq).esc_clk_rate) as u64);
    let mut split: bool = ((0 as i32)) != 0;
    let mut line_time_pix: u32 = ((dsi_h_total_dce((((&raw mut (*(mode)).timing)) as *mut dsi_mode_info))) as u32);
    let mut line_time_esc: u32 = (({ let __a: u64 = ((((line_time_pix) as u64)).wrapping_mul(esc_clk_rate)); let __b: u64 = pix_clk_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    let mut pipe_delay_esc: u32 = line_time_esc;
    let mut pipe_delay2_esc: u32 = (((if (((cts) as i32)) != 0 { (20 as i32) } else { (0 as i32) })) as u32);
    let mut pipe_delay3_esc: u32 = (((if (((cts) as i32)) != 0 { (20 as i32) } else { (0 as i32) })) as u32);
    let mut pll_reg_flush_delay_esc: u32 = (((50 as i32)) as u32);
    let mut pll_reg_post_flush_delay_esc: u32 = (((20 as i32)) as u32);
    let mut min_pll_lock_time_esc: u32 = (((480 as i32)) as u32);
    let mut delay_start_dr_esc_comp: u32 = (((3 as i32)) as u32);
    let mut delay_start_dr_pix_comp: u32 = (((1 as i32)) as u32);
    let mut mdp_stop_deassertion_esc_comp: u32 = (((1 as i32)) as u32);
    let mut mdp_stop_deassertion_pix_comp: u32 = (((3 as i32)) as u32);
    let mut mask_clkln_fsm_delay_esc: u32 = (((if (((cts) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    let mut delay_end_dr_pix: u32 = (((if (((split) as i32)) != 0 { (23 as i32) } else { (17 as i32) })) as u32);
    let mut min_dr_duration_pix_comp: u32 = ((((delay_start_dr_pix_comp).wrapping_add(delay_end_dr_pix))).wrapping_add(mdp_stop_deassertion_pix_comp));
    let mut min_dr_duration_esc_comp: u32 = ((((((((((((((((delay_start_dr_esc_comp).wrapping_add(pll_reg_flush_delay_esc))).wrapping_add(pll_reg_post_flush_delay_esc))).wrapping_add(min_pll_lock_time_esc))).wrapping_add(mdp_stop_deassertion_esc_comp))).wrapping_add(mask_clkln_fsm_delay_esc))).wrapping_add(pipe_delay_esc))).wrapping_add(pipe_delay2_esc))).wrapping_add(pipe_delay3_esc));
    let mut min_dr_duration_esc: u32 = ((((((min_dr_duration_esc_comp) as u64)).wrapping_add({ let __a: u64 = ((((min_dr_duration_pix_comp) as u64)).wrapping_mul(esc_clk_rate)); let __b: u64 = pix_clk_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
    let mut pll_delay_esc: u32 = ((min_dr_duration_esc).wrapping_add(((line_time_esc).wrapping_sub({ let __a: u32 = min_dr_duration_esc; let __b: u32 = line_time_esc; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))));
    (*(delay)).pipe_delay = ((pipe_delay_esc).wrapping_sub((((1 as i32)) as u32)));
    (*(delay)).pipe_delay2 = (if (((cts) as i32)) != 0 { ((pipe_delay2_esc).wrapping_sub((((1 as i32)) as u32))) } else { (0 as u32) });
    (*(delay)).pipe_delay3 = (if (((cts) as i32)) != 0 { ((pipe_delay3_esc).wrapping_sub((((1 as i32)) as u32))) } else { (0 as u32) });
    (*(delay)).pll_reg_flush_delay = ((pll_reg_flush_delay_esc).wrapping_sub((((1 as i32)) as u32)));
    (*(delay)).pll_reg_post_flush_delay = ((pll_reg_post_flush_delay_esc).wrapping_sub((((1 as i32)) as u32)));
    (*(delay)).pll_delay = ((pll_delay_esc).wrapping_sub((((1 as i32)) as u32)));
}

// source line 5246
unsafe extern "C" fn _dsi_display_dyn_update_clks(mut display: *mut dsi_display, mut bkp_freq: *mut link_clk_freq) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl_version: u8 = 0 as u8;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut enable_clk: *mut dsi_clk_link_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_clk_link_set);
    '__lbl_recover_byte_clk: {
        '__lbl_recover_pix_clk: {
            rc = (0 as i32);
            m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
            dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
            ctrl_version = (((*((*(m_ctrl)).ctrl)).version) as u8);
            enable_clk = (((&raw mut ((*(display)).clock_info).pll_clks)) as *mut dsi_clk_link_set);
            dsi_clk_prepare_enable(enable_clk);
            dsi_display_phy_configure(((display) as *mut core::ffi::c_void), ((0 as i32)) != 0);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (!(!((*(ctrl)).ctrl).is_null())) {
                        continue '__kf_loop_1;
                    }
                    rc = dsi_clk_set_byte_clk_rate((*(display)).dsi_clk_handle, ((((*((*(ctrl)).ctrl)).clk_freq).byte_clk_rate) as u64), ((((*((*(ctrl)).ctrl)).clk_freq).byte_intf_clk_rate) as u64), ((i) as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set byte rate for index:%d\n\0".as_ptr()) as *const u8), i);
                        break '__lbl_recover_byte_clk;
                    }
                    rc = dsi_clk_set_pixel_clk_rate((*(display)).dsi_clk_handle, ((((*((*(ctrl)).ctrl)).clk_freq).pix_clk_rate) as u64), ((i) as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set pix rate for index:%d\n\0".as_ptr()) as *const u8), i);
                        break '__lbl_recover_pix_clk;
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if ((ctrl) == (m_ctrl)) {
                        continue '__kf_loop_2;
                    }
                    dsi_phy_dynamic_refresh_trigger((*(ctrl)).phy, ((0 as i32)) != 0, ((*((*(display)).panel)).esync_caps).esync_support);
                }
            }
            dsi_phy_dynamic_refresh_trigger((*(m_ctrl)).phy, ((1 as i32)) != 0, ((*((*(display)).panel)).esync_caps).esync_support);
            if ((((((ctrl_version) as i32)) >= ((4 as i32)))) && (((((*(dyn_clk_caps)).maintain_const_fps) as i32)) != 0)) {
                return (0 as i32);
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_wait4dynamic_refresh_done((*(ctrl)).ctrl);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: wait4dynamic refresh failed for dsi:%d\n\0".as_ptr()) as *const u8), i);
                        break '__lbl_recover_pix_clk;
                    } else {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: dynamic refresh done on dsi: %s\n\0".as_ptr()) as *const u8), (if (i) != 0 { ((b"slave\0".as_ptr()) as *mut u8) } else { ((b"master\0".as_ptr()) as *mut u8) }));
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_4; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    dsi_phy_dynamic_refresh_clear((*(ctrl)).phy);
                }
            }
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: could not switch back to src clks %d\n\0".as_ptr()) as *const u8), rc);
            }
            dsi_clk_disable_unprepare(enable_clk);
            return rc;
        } // label: recover_pix_clk
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_5; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_5;
                }
                dsi_clk_set_pixel_clk_rate((*(display)).dsi_clk_handle, (((*(bkp_freq)).pix_clk_rate) as u64), ((i) as u32));
            }
        }
    } // label: recover_byte_clk
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_6; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_6;
            }
            dsi_clk_set_byte_clk_rate((*(display)).dsi_clk_handle, (((*(bkp_freq)).byte_clk_rate) as u64), (((*(bkp_freq)).byte_intf_clk_rate) as u64), ((i) as u32));
        }
    }
    return rc;
    0 as i32
}

// source line 5350
unsafe extern "C" fn dsi_display_dynamic_clk_switch_vid(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mask: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut delay: dsi_dyn_clk_delay = core::mem::zeroed::<dsi_dyn_clk_delay>();
    let mut bkp_freq: link_clk_freq = core::mem::zeroed::<link_clk_freq>();
    '__lbl_exit: {
        rc = (0 as i32);
        dsi_panel_acquire_panel_lock((*(display)).panel);
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
        mask = (((22 as u64)) as i32);
        dsi_display_mask_ctrl_error_interrupts(display, ((mask) as u32), ((1 as i32)) != 0);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                dsi_phy_update_phy_timings((*(ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), ((1 as i32)) != 0);
            }
        }
        (bkp_freq).byte_clk_rate = ((*((*(m_ctrl)).ctrl)).clk_freq).byte_clk_rate;
        (bkp_freq).byte_intf_clk_rate = ((*((*(m_ctrl)).ctrl)).clk_freq).byte_intf_clk_rate;
        (bkp_freq).pix_clk_rate = ((*((*(m_ctrl)).ctrl)).clk_freq).pix_clk_rate;
        (bkp_freq).esc_clk_rate = ((*((*(m_ctrl)).ctrl)).clk_freq).esc_clk_rate;
        rc = dsi_display_update_dsi_bitrate(display, ((((*(mode)).timing).clk_rate_hz) as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed set link frequencies %d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_exit;
        }
        if ((*((*(display)).panel)).esync_caps).esync_support {
            _dsi_display_calc_pipe_delay_prog_dr(display, (((&raw mut (delay))) as *mut dsi_dyn_clk_delay), mode, ((0 as i32)) != 0);
        } else {
            _dsi_display_calc_pipe_delay(display, (((&raw mut (delay))) as *mut dsi_dyn_clk_delay), mode);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).phy).is_null())) {
                    continue '__kf_loop_2;
                }
                if ((ctrl) == (m_ctrl)) {
                    dsi_phy_config_dynamic_refresh((*(ctrl)).phy, (((&raw mut (delay))) as *mut dsi_dyn_clk_delay), ((1 as i32)) != 0);
                } else {
                    dsi_phy_config_dynamic_refresh((*(ctrl)).phy, (((&raw mut (delay))) as *mut dsi_dyn_clk_delay), ((0 as i32)) != 0);
                }
            }
        }
        rc = _dsi_display_dyn_update_clks(display, (((&raw mut (bkp_freq))) as *mut link_clk_freq));
    } // label: exit
    dsi_display_mask_ctrl_error_interrupts(display, ((mask) as u32), ((0 as i32)) != 0);
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    dsi_phy_dyn_refresh_cache_phy_timings((*(m_ctrl)).phy, (*((*(mode)).priv_info)).phy_timing_val, (*((*(mode)).priv_info)).phy_timing_len);
    dsi_panel_release_panel_lock((*(display)).panel);
    return rc;
    0 as i32
}

// source line 5423
unsafe extern "C" fn dsi_display_dynamic_clk_configure_cmd(mut display: *mut dsi_display, mut clk_rate: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((clk_rate) <= ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: bitrate should be greater than 0\n\0".as_ptr()) as *const u8), ((b"dsi_display_dynamic_clk_configure_cmd\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((clk_rate) as u32)) == ((*(display)).cached_clk_rate)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: %s: ignore duplicated DSI clk setting\n\0".as_ptr()) as *const u8), ((b"dsi_display_dynamic_clk_configure_cmd\0".as_ptr()) as *const u8));
        return rc;
    }
    (*(display)).cached_clk_rate = ((clk_rate) as u32);
    rc = dsi_display_update_dsi_bitrate(display, ((clk_rate) as u32));
    if (!((rc) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s: bit clk is ready to be configured to '%d'\n\0".as_ptr()) as *const u8), ((b"dsi_display_dynamic_clk_configure_cmd\0".as_ptr()) as *const u8), clk_rate);
        atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (1 as i32));
    } else {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s: Failed to prepare to configure '%d'. rc = %d\n\0".as_ptr()) as *const u8), ((b"dsi_display_dynamic_clk_configure_cmd\0".as_ptr()) as *const u8), clk_rate, rc);
        atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (0 as i32));
        (*(display)).cached_clk_rate = (0 as u32);
    }
    return rc;
}

// source line 5456
unsafe extern "C" fn dsi_display_dfps_update(mut display: *mut dsi_display, mut dsi_mode: *mut dsi_display_mode) -> i32 {
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut panel_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut dfps_caps: dsi_dfps_capabilities = core::mem::zeroed::<dsi_dfps_capabilities>();
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    '__lbl_error: {
        rc = (0 as i32);
        i = (0 as i32);
        if (((((!(!(display).is_null()))) || ((!(!(dsi_mode).is_null()))))) || ((!(!((*(display)).panel).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        timing = (((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info);
        dsi_panel_get_dfps_caps((*(display)).panel, (((&raw mut (dfps_caps))) as *mut dsi_dfps_capabilities));
        dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
        if (((!((dfps_caps).dfps_support))) && ((!((*(dyn_clk_caps)).maintain_const_fps)))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dfps or constant fps not supported\n\0".as_ptr()) as *const u8));
            return ((524 as i32)).wrapping_neg();
        }
        if (((dfps_caps).r#type) == ((((2 as i32)) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dfps clock method not supported\n\0".as_ptr()) as *const u8));
            return ((524 as i32)).wrapping_neg();
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: configuring seamless dynamic fps\n\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_dfps_update\0".as_ptr()) as *const u8), (5488 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
        m_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        rc = dsi_ctrl_async_timing_update((*(m_ctrl)).ctrl, timing);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to dfps update host_%d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) == (m_ctrl)))) {
                    continue '__kf_loop_1;
                }
                rc = dsi_ctrl_async_timing_update((*(ctrl)).ctrl, timing);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to dfps update host_%d, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                    break '__lbl_error;
                }
            }
        }
        panel_mode = (*((*(display)).panel)).cur_mode;
        memcpy(((panel_mode) as *mut core::ffi::c_void), ((dsi_mode) as *const core::ffi::c_void), (208u64));
        (*(panel_mode)).dsi_mode_flags = (0 as u32);
    } // label: error
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_dfps_update\0".as_ptr()) as *const u8), (5523 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 5527
unsafe extern "C" fn dsi_display_dfps_calc_front_porch(mut old_fps: u32, mut new_fps: u32, mut a_total: u32, mut b_total: u32, mut b_fp: u32, mut b_fp_out: *mut u32) -> i32 {
    let mut b_fp_new: i32 = 0 as i32;
    let mut add_porches: i32 = 0 as i32;
    let mut diff: i32 = 0 as i32;
    if (!(!(b_fp_out).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((a_total) != 0))) || ((!((new_fps) != 0)))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid pixel total or new fps in mode request\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    diff = { let mut __x: i32 = ((((old_fps).wrapping_sub(new_fps))) as i32);
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) };
    add_porches = (({ let mut x_: u32 = b_total;
let mut n_: i32 = diff;
let mut d_: u32 = new_fps;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u32)))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(((n_) as u32))); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    if ((old_fps) > (new_fps)) {
        b_fp_new = ((((b_fp).wrapping_add(((add_porches) as u32)))) as i32);
    } else {
        b_fp_new = ((((b_fp).wrapping_sub(((add_porches) as u32)))) as i32);
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: fps %u a %u b %u b_fp %u new_fp %d\n\0".as_ptr()) as *const u8), new_fps, a_total, b_total, b_fp, b_fp_new);
    if ((b_fp_new) < ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid new_hfp calcluated%d\n\0".as_ptr()) as *const u8), b_fp_new);
        return ((22 as i32)).wrapping_neg();
    }
    (*(b_fp_out)) = ((b_fp_new) as u32);
    return (0 as i32);
}

// source line 5590
unsafe extern "C" fn dsi_display_get_dfps_timing(mut display: *mut dsi_display, mut adj_mode: *mut dsi_display_mode, mut curr_refresh_rate: u32) -> i32 {
    let mut dfps_caps: dsi_dfps_capabilities = core::mem::zeroed::<dsi_dfps_capabilities>();
    let mut per_ctrl_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut timing: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut m_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut rc: i32 = (0 as i32);
    if (((!(!(display).is_null()))) || ((!(!(adj_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    m_ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))).ctrl;
    dsi_panel_get_dfps_caps((*(display)).panel, (((&raw mut (dfps_caps))) as *mut dsi_dfps_capabilities));
    if (!((dfps_caps).dfps_support)) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dfps not supported by panel\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    per_ctrl_mode = (*(adj_mode));
    adjust_timing_by_ctrl_count(((display) as *const dsi_display), (((&raw mut (per_ctrl_mode))) as *mut dsi_display_mode));
    if (!((curr_refresh_rate) != 0)) {
        if (!(dsi_display_is_seamless_dfps_possible(((display) as *const dsi_display), (((((&raw mut (per_ctrl_mode))) as *mut dsi_display_mode)) as *const dsi_display_mode), (dfps_caps).r#type))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: seamless dynamic fps not supported for mode\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((*(display)).panel)).cur_mode).is_null() {
            curr_refresh_rate = ((*((*((*(display)).panel)).cur_mode)).timing).refresh_rate;
        } else {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: cur_mode is not initialized\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    timing = (((&raw mut (per_ctrl_mode).timing)) as *mut dsi_mode_info);
    match (((dfps_caps).r#type) as i128) {
        4 => '__kf_sw_1: {
            rc = dsi_display_dfps_calc_front_porch(curr_refresh_rate, (*(timing)).refresh_rate, ((dsi_h_total_dce(timing)) as u32), (((((((*(timing)).v_active).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_front_porch)), (*(timing)).v_front_porch, (((&raw mut ((*(adj_mode)).timing).v_front_porch)) as *mut u32));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_get_dfps_timing\0".as_ptr()) as *const u8), (5644 as i32), ((-1i128) as i32), (13107 as i32), (4 as i32), curr_refresh_rate, (*(timing)).refresh_rate, (*(timing)).v_front_porch, ((*(adj_mode)).timing).v_front_porch, (3235823343 as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = dsi_display_dfps_calc_front_porch(curr_refresh_rate, (*(timing)).refresh_rate, (((((((*(timing)).v_active).wrapping_add((*(timing)).v_back_porch))).wrapping_add((*(timing)).v_sync_width))).wrapping_add((*(timing)).v_front_porch)), ((dsi_h_total_dce(timing)) as u32), (*(timing)).h_front_porch, (((&raw mut ((*(adj_mode)).timing).h_front_porch)) as *mut u32));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_get_dfps_timing\0".as_ptr()) as *const u8), (5657 as i32), ((-1i128) as i32), (17476 as i32), (3 as i32), curr_refresh_rate, (*(timing)).refresh_rate, (*(timing)).h_front_porch, ((*(adj_mode)).timing).h_front_porch, (3235823343 as u32));
            if (!((rc) != 0)) {
                { let __lp = ((&raw mut ((*(adj_mode)).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Unsupported DFPS mode %d\n\0".as_ptr()) as *const u8), (dfps_caps).r#type);
            rc = ((524 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 5670
unsafe extern "C" fn dsi_display_validate_mode_seamless(mut display: *mut dsi_display, mut adj_mode: *mut dsi_display_mode) -> bool {
    let mut rc: i32 = (0 as i32);
    if (((!(!(display).is_null()))) || ((!(!(adj_mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    rc = dsi_display_get_dfps_timing(display, adj_mode, (0 as u32));
    if (rc) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Dynamic FPS not supported for seamless\n\0".as_ptr()) as *const u8));
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Mode switch is seamless Dynamic FPS\n\0".as_ptr()) as *const u8));
        { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((6 as i32)) as u32))); *__lp = __nv; __nv };
    }
    return (rc) != 0;
}

// source line 5693
unsafe extern "C" fn dsi_display_validate_dms_fps(mut cur_mode: *mut dsi_display_mode, mut to_mode: *mut dsi_display_mode) {
    let mut cur_fps: u32 = 0 as u32;
    let mut to_fps: u32 = 0 as u32;
    let mut cur_h_active: u32 = 0 as u32;
    let mut to_h_active: u32 = 0 as u32;
    let mut cur_v_active: u32 = 0 as u32;
    let mut to_v_active: u32 = 0 as u32;
    cur_fps = ((*(cur_mode)).timing).refresh_rate;
    to_fps = ((*(to_mode)).timing).refresh_rate;
    cur_h_active = ((*(cur_mode)).timing).h_active;
    cur_v_active = ((*(cur_mode)).timing).v_active;
    to_h_active = ((*(to_mode)).timing).h_active;
    to_v_active = ((*(to_mode)).timing).v_active;
    if ((((((cur_h_active) == (to_h_active))) && (((cur_v_active) == (to_v_active))))) && (((cur_fps) != (to_fps)))) {
        { let __lp = ((&raw mut (*(to_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DMS Modeset with FPS change\n\0".as_ptr()) as *const u8));
    } else {
        { let __lp = ((&raw mut (*(to_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
    }
}

// source line 5717
unsafe extern "C" fn dsi_display_set_mode_sub(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode, mut flags: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut clk_rate: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut mctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    let mut commit_phy_timing: bool = false;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut cur_bitclk: u64 = 0 as u64;
    let mut to_bitclk: u64 = 0 as u64;
    '__lbl_error: {
        rc = (0 as i32);
        clk_rate = (0 as i32);
        commit_phy_timing = ((0 as i32)) != 0;
        priv_info = (*(mode)).priv_info;
        if (!(!(priv_info).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get private info of the display mode\n\0".as_ptr()) as *const u8), (*(display)).name);
            return ((22 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_set_mode_sub\0".as_ptr()) as *const u8), (5736 as i32), ((-1i128) as i32), (*(mode)).dsi_mode_flags, (*((*(display)).panel)).panel_mode, (3235823343 as u32));
        if ((((*(mode)).dsi_mode_flags) & ((((128 as i32)) as u32)))) != 0 {
            (*((*(display)).panel)).panel_mode = (((1 as i32)) as u32);
        } else {
            if ((((*(mode)).dsi_mode_flags) & ((((256 as i32)) as u32)))) != 0 {
                (*((*(display)).panel)).panel_mode = (((2 as i32)) as u32);
            }
        }
        rc = dsi_panel_get_host_cfg_for_mode((*(display)).panel, mode, (((&raw mut (*(display)).config)) as *mut dsi_host_config));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get host config for mode, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        memcpy((((((&raw mut ((*(display)).config).lane_map)) as *mut dsi_lane_map)) as *mut core::ffi::c_void), (((((&raw mut (*(display)).lane_map)) as *mut dsi_lane_map)) as *const core::ffi::c_void), (8u64));
        mctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
        if ((((*(mode)).dsi_mode_flags) & ((((18 as i32)) as u32)))) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    if (((!(!((*(ctrl)).ctrl).is_null()))) || (((ctrl) != (mctrl)))) {
                        continue '__kf_loop_1;
                    }
                    (((((*((*(ctrl)).ctrl)).hw).ops).set_timing_db).unwrap_unchecked())((((&raw mut (*((*(ctrl)).ctrl)).hw)) as *mut dsi_ctrl_hw), ((1 as i32)) != 0);
                    dsi_phy_dynamic_refresh_clear((*(ctrl)).phy);
                    if (((((((*((*(ctrl)).ctrl)).version) >= ((((4 as i32)) as u32)))) && ((((*((*(ctrl)).ctrl)).version) != ((((8 as i32)) as u32)))))) && (((((*(dyn_clk_caps)).maintain_const_fps) as i32)) != 0)) {
                        dsi_phy_dynamic_refresh_trigger_sel((*(ctrl)).phy, ((1 as i32)) != 0);
                    }
                }
            }
            rc = dsi_display_dfps_update(display, mode);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]DSI dfps update failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_ctrl_update_host_config((*(ctrl)).ctrl, (((&raw mut (*(display)).config)) as *mut dsi_host_config), mode, (((*(mode)).dsi_mode_flags) as i32), (*(display)).dsi_clk_handle);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to update ctrl config\n\0".as_ptr()) as *const u8));
                        break '__lbl_error;
                    }
                }
            }
            if ((*(priv_info)).phy_timing_len) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                        rc = dsi_phy_set_timing_params((*(ctrl)).phy, (*(priv_info)).phy_timing_val, (*(priv_info)).phy_timing_len, commit_phy_timing);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Fail to add timing params\n\0".as_ptr()) as *const u8));
                        }
                    }
                }
            }
            if (!(((((*(mode)).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0)) {
                return rc;
            }
        }
        if ((((*(mode)).dsi_mode_flags) & ((((32 as i32)) as u32)))) != 0 {
            if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
                rc = dsi_display_dynamic_clk_switch_vid(display, mode);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dynamic clk change failed %d\n\0".as_ptr()) as *const u8), rc);
                }
                return rc;
            } else {
                if (((*((*(display)).panel)).panel_mode) == ((((2 as i32)) as u32))) {
                    clk_rate = ((((*(mode)).timing).clk_rate_hz) as i32);
                    rc = dsi_display_dynamic_clk_configure_cmd(display, clk_rate);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to configure dynamic clk\n\0".as_ptr()) as *const u8));
                        return rc;
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_4; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_update_host_config((*(ctrl)).ctrl, (((&raw mut (*(display)).config)) as *mut dsi_host_config), mode, (((*(mode)).dsi_mode_flags) as i32), (*(display)).dsi_clk_handle);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to update ctrl config, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        if ((((((*(mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0) && ((((*((*(display)).panel)).panel_mode) == ((((2 as i32)) as u32))))) {
            cur_bitclk = ((*((*((*(display)).panel)).cur_mode)).timing).clk_rate_hz;
            to_bitclk = ((*(mode)).timing).clk_rate_hz;
            commit_phy_timing = ((1 as i32)) != 0;
            if (((((!((cur_bitclk) != 0))) && ((!((to_bitclk) != 0))))) || (((cur_bitclk) != (to_bitclk)))) {
                atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (1 as i32));
            }
            dsi_display_validate_dms_fps((*((*(display)).panel)).cur_mode, mode);
        }
        if ((((*(priv_info)).phy_timing_len) != 0) && ((!((atomic_read((((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)))) {
            {
                i = (0 as i32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_5; }
                    ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    rc = dsi_phy_set_timing_params((*(ctrl)).phy, (*(priv_info)).phy_timing_val, (*(priv_info)).phy_timing_len, commit_phy_timing);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to add DSI PHY timing params\n\0".as_ptr()) as *const u8));
                    }
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 5883
unsafe extern "C" fn _dsi_display_dev_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(!((*(display)).panel_node).is_null()))) && ((!(!((*(display)).fw).is_null())))) {
            return (0 as i32);
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        (*(display)).parser = dsi_parser_get((((&raw mut (*((*(display)).pdev)).dev)) as *mut device));
        if ((!((*(display)).fw).is_null()) && (!((*(display)).parser).is_null())) {
            (*(display)).parser_node = ((dsi_parser_get_head_node((*(display)).parser, (*((*(display)).fw)).data, (((*((*(display)).fw)).size) as u32))) as *mut device_node);
        }
        rc = dsi_display_parse_dt(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to parse dt, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        rc = dsi_display_res_init(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to initialize resources, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 5926
unsafe extern "C" fn _dsi_display_dev_deinit(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    rc = dsi_display_res_deinit(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinitialize resource, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 5952
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cont_splash_res_disable(mut dsi_display: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = ((dsi_display) as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    if (!(((((((*((*(display)).panel)).ctl_op_sync) as i32)) != 0) && ((!((strcmp((*((*(display)).panel)).r#type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)))))) {
        rc = dsi_pwr_enable_regulator((((&raw mut (*((*(display)).panel)).power_info)) as *mut dsi_regulator_info), ((0 as i32)) != 0);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable vregs, rc=%d\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name, rc);
        }
    }
    return rc;
}

// source line 5972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_cont_splash_config(mut dsi_display: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    '__lbl_clk_manager_update: {
        '__lbl_esync_clk_err: {
            display = ((dsi_display) as *mut dsi_display);
            rc = (0 as i32);
            if (!(!(display).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid input display param\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            rc = pm_runtime_resume_and_get((*((*(display)).drm_dev)).dev);
            if ((rc) < ((0 as i32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable power resource %d\n\0".as_ptr()) as *const u8), rc);
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_cont_splash_config\0".as_ptr()) as *const u8), (5986 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                return rc;
            }
            mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            (*(display)).is_cont_splash_enabled = ((1 as i32)) != 0;
            dsi_display_clk_mngr_update_splash_status((*(display)).clk_mngr, (*(display)).is_cont_splash_enabled);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_cont_splash_config\0".as_ptr()) as *const u8), (5997 as i32), ((-1i128) as i32), (4369 as i32), (((*(display)).is_cont_splash_enabled) as i32), (3235823343 as u32));
            dsi_display_ctrl_isr_configure(display, ((1 as i32)) != 0);
            rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_clk_manager_update;
            }
            if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && ((((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))))) {
                rc = dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (((1 as i32)) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_esync_clk_err;
                }
            }
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            dsi_panel_bl_handoff((*(display)).panel);
            return rc;
        } // label: esync_clk_err
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    } // label: clk_manager_update
    dsi_display_ctrl_isr_configure(display, ((0 as i32)) != 0);
    dsi_display_clk_mngr_update_splash_status((*(display)).clk_mngr, ((0 as i32)) != 0);
    pm_runtime_put_sync((*((*(display)).drm_dev)).dev);
    (*(display)).is_cont_splash_enabled = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_splash_res_cleanup(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!((*(display)).is_cont_splash_enabled)) {
        return (0 as i32);
    }
    if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
        rc = dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    pm_runtime_put_sync((*((*(display)).drm_dev)).dev);
    (*(display)).is_cont_splash_enabled = ((0 as i32)) != 0;
    dsi_display_clk_mngr_update_splash_status((*(display)).clk_mngr, (*(display)).is_cont_splash_enabled);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_splash_res_cleanup\0".as_ptr()) as *const u8), (6080 as i32), ((-1i128) as i32), (8738 as i32), (((*(display)).is_cont_splash_enabled) as i32), (3235823343 as u32));
    return rc;
}

// source line 6084
unsafe extern "C" fn dsi_display_force_update_dsi_clk(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || ((!((*((*(ctrl)).ctrl)).post_tx_queued)))) {
                continue '__kf_loop_1;
            }
            { let mut _wq: *mut workqueue_struct = (*(display)).post_cmd_tx_workq;
__flush_workqueue(_wq);
 };
            cancel_work_sync((((&raw mut (*((*(ctrl)).ctrl)).post_cmd_tx_work)) as *mut work_struct));
            (*((*(ctrl)).ctrl)).post_tx_queued = ((0 as i32)) != 0;
        }
    }
    rc = dsi_display_link_clk_force_update_ctrl((*(display)).dsi_clk_handle);
    if (!((rc) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dsi bit clk has been configured to %d\n\0".as_ptr()) as *const u8), (*(display)).cached_clk_rate);
        atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (0 as i32));
    } else {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Failed to configure dsi bit clock '%d'. rc = %d\n\0".as_ptr()) as *const u8), (*(display)).cached_clk_rate, rc);
    }
    return rc;
}

// source line 6118
unsafe extern "C" fn dsi_display_validate_split_link(mut display: *mut dsi_display) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut host: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    '__lbl_error: {
        rc = (0 as i32);
        host = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
        if (!(((*(host)).split_link).enabled)) {
            return (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!((*((*(ctrl)).ctrl)).split_link_supported)) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] split link is not supported by hw\n\0".as_ptr()) as *const u8), (*(display)).name);
                    rc = ((524 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                set_bit((((2 as i32)) as i64), (((((&raw mut ((*((*(ctrl)).phy)).hw).feature_map)) as *mut u64)) as *mut u64));
                ((*(host)).split_link).panel_mode = (*((*(display)).panel)).panel_mode;
            }
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Split link is enabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: error
    ((*(host)).split_link).enabled = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 6148
unsafe extern "C" fn dsi_display_get_io_resources(mut io_res: *mut msm_io_res, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut te_gpio: i32 = 0 as i32;
    let mut avdd_gpio: i32 = 0 as i32;
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    display = ((data) as *mut dsi_display);
    pdev = (*(display)).pdev;
    if (!(!(pdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = dsi_ctrl_get_io_resources(io_res);
    if (rc) != 0 {
        return rc;
    }
    rc = dsi_phy_get_io_resources(io_res);
    if (rc) != 0 {
        return rc;
    }
    rc = dsi_panel_get_io_resources((*(display)).panel, io_res);
    if (rc) != 0 {
        return rc;
    }
    te_gpio = of_get_named_gpio(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,platform-te-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if gpio_is_valid(te_gpio) {
        rc = msm_dss_get_gpio_io_mem(te_gpio, (((&raw mut (*(io_res)).mem)) as *mut list_head));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to retrieve the te gpio address\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name);
            return rc;
        }
    }
    avdd_gpio = of_get_named_gpio(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,avdd-regulator-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if gpio_is_valid(avdd_gpio) {
        rc = msm_dss_get_gpio_io_mem(avdd_gpio, (((&raw mut (*(io_res)).mem)) as *mut list_head));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to retrieve the avdd gpio address\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name);
        }
    }
    return rc;
}

// source line 6198
unsafe extern "C" fn dsi_display_pre_release(mut data: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut i: i32 = 0 as i32;
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    display = ((data) as *mut dsi_display);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    (*(display)).hw_ownership = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            let mut ctrl: *mut dsi_display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (((!(!((*(ctrl)).ctrl).is_null()))) || ((!((*((*(ctrl)).ctrl)).post_tx_queued)))) {
                continue '__kf_loop_1;
            }
            { let mut _wq: *mut workqueue_struct = (*(display)).post_cmd_tx_workq;
__flush_workqueue(_wq);
 };
            cancel_work_sync((((&raw mut (*((*(ctrl)).ctrl)).post_cmd_tx_work)) as *mut work_struct));
            (*((*(ctrl)).ctrl)).post_tx_queued = ((0 as i32)) != 0;
        }
    }
    dsi_display_ctrl_irq_update(display, ((0 as i32)) != 0);
    return (0 as i32);
}

// source line 6227
unsafe extern "C" fn dsi_display_pre_acquire(mut data: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    display = ((data) as *mut dsi_display);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    (*(display)).hw_ownership = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_display_ctrl_irq_update(((data) as *mut dsi_display), ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 6244
unsafe extern "C" fn dsi_display_init_ctrl(mut display: *mut dsi_display) -> i32 {
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut clk_cb: clk_ctrl_cb = core::mem::zeroed::<clk_ctrl_cb>();
    (clk_cb).r#priv = ((display) as *mut core::ffi::c_void);
    (clk_cb).dsi_clk_cb = Some(dsi_display_clk_ctrl_cb);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            (*((*(display_ctrl)).ctrl)).post_cmd_tx_workq = (*(display)).post_cmd_tx_workq;
            rc = dsi_ctrl_clk_cb_register((*(display_ctrl)).ctrl, (((&raw mut (clk_cb))) as *mut clk_ctrl_cb));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to register ctrl clk_cb[%d], rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                return rc;
            }
            rc = dsi_phy_clk_cb_register((*(display_ctrl)).phy, (((&raw mut (clk_cb))) as *mut clk_ctrl_cb));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to register phy clk_cb[%d], rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                return rc;
            }
        }
    }
    return rc;
}

// source line 6283
unsafe extern "C" fn dsi_display_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut drm: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut info: dsi_clk_info = core::mem::zeroed::<dsi_clk_info>();
    let mut handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut client1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut client2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vm_event_ops: msm_vm_ops = core::mem::zeroed::<msm_vm_ops>();
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_ctrl_deinit: {
            '__lbl_error_clk_deinit: {
                '__lbl_error_clk_client_deinit: {
                    '__lbl_error_host_deinit: {
                        handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        client1 = ((b"dsi_clk_client\0".as_ptr()) as *mut u8);
                        client2 = ((b"mdp_event_client\0".as_ptr()) as *mut u8);
                        vm_event_ops = { let mut __init: msm_vm_ops = core::mem::zeroed();
__init.vm_get_io_resources = Some(dsi_display_get_io_resources);
__init.vm_pre_hw_release = Some(dsi_display_pre_release);
__init.vm_post_hw_acquire = Some(dsi_display_pre_acquire);
__init };
                        rc = (0 as i32);
                        if (((((!(!(dev).is_null()))) || ((!(!(pdev).is_null()))))) || ((!(!(master).is_null())))) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid param(s), dev %pK, pdev %pK, master %pK\n\0".as_ptr()) as *const u8), dev, pdev, master);
                            return ((22 as i32)).wrapping_neg();
                        }
                        drm = ((dev_get_drvdata(((master) as *const device))) as *mut drm_device);
                        display = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dsi_display);
                        if (((!(!(drm).is_null()))) || ((!(!(display).is_null())))) {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid param(s), drm %pK, display %pK\n\0".as_ptr()) as *const u8), drm, display);
                            return ((22 as i32)).wrapping_neg();
                        }
                        if (((!(!((*(display)).panel_node).is_null()))) && ((!(!((*(display)).fw).is_null())))) {
                            return (0 as i32);
                        }
                        if (!(!((*(display)).fw).is_null())) {
                            (*(display)).name = (*((*(display)).panel_node)).name;
                        }
                        if ((!((*(display)).panel).is_null()) && ((((((*((*(display)).panel)).host_config).ext_bridge_mode) as i32)) != 0)) {
                            {
                                i = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                    if !(((((i) as u32)) < ((*(display)).ext_bridge_cnt))) { break '__kf_loop_1; }
                                    if (!(!(of_drm_find_bridge(((*((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))).node_of)).is_null())) {
                                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: defer for bridge[%d] %s\n\0".as_ptr()) as *const u8), i, (*(((*((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))).node_of)).full_name);
                                        return ((517 as i32)).wrapping_neg();
                                    }
                                }
                            }
                        }
                        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
                        rc = dsi_display_validate_split_link(display);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] split link validation failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                            break '__lbl_error;
                        }
                        rc = dsi_display_debugfs_init(display);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] debugfs init failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                            break '__lbl_error;
                        }
                        atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (0 as i32));
                        (*(display)).cached_clk_rate = (0 as u32);
                        memset((((((&raw mut (info))) as *mut dsi_clk_info)) as *mut core::ffi::c_void), (0 as i32), (296u64));
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                                rc = dsi_ctrl_drv_init((*(display_ctrl)).ctrl, (*(display)).root);
                                if (rc) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to initialize ctrl[%d], rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                                    break '__lbl_error_ctrl_deinit;
                                }
                                (*((*(display_ctrl)).ctrl)).horiz_index = ((i) as u32);
                                rc = dsi_phy_drv_init((*(display_ctrl)).phy);
                                if (rc) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Failed to initialize phy[%d], rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
                                    dsi_ctrl_drv_deinit((*(display_ctrl)).ctrl);
                                    break '__lbl_error_ctrl_deinit;
                                }
                                memcpy((((((((((&raw mut (info).c_clks)) as *mut dsi_core_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_core_clk_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(display_ctrl)).ctrl)).clk_info).core_clks)) as *mut dsi_core_clk_info)) as *const core::ffi::c_void), (48u64));
                                memcpy((((((((((&raw mut (info).l_hs_clks)) as *mut dsi_link_hs_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_link_hs_clk_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(display_ctrl)).ctrl)).clk_info).hs_link_clks)) as *mut dsi_link_hs_clk_info)) as *const core::ffi::c_void), (24u64));
                                memcpy((((((((((&raw mut (info).l_lp_clks)) as *mut dsi_link_lp_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_link_lp_clk_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(display_ctrl)).ctrl)).clk_info).lp_link_clks)) as *mut dsi_link_lp_clk_info)) as *const core::ffi::c_void), (8u64));
                                memcpy((((((((((&raw mut (info).e_clks)) as *mut dsi_esync_clk_info)).wrapping_offset((i) as isize))) as *mut dsi_esync_clk_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(display_ctrl)).ctrl)).clk_info).esync_clk)) as *mut dsi_esync_clk_info)) as *const core::ffi::c_void), (8u64));
                                ((*((((&raw mut (info).c_clks)) as *mut dsi_core_clk_info)).wrapping_offset((i) as isize))).drm = drm;
                                (*((((&raw mut (info).ctrl_index)) as *mut u32)).wrapping_offset((i) as isize)) = (*((*(display_ctrl)).ctrl)).cell_index;
                            }
                        }
                        memcpy((((((&raw mut (info).o_clk)) as *mut dsi_osc_clk_info)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(display_ctrl)).ctrl)).clk_info).osc_clk)) as *mut dsi_osc_clk_info)) as *const core::ffi::c_void), (8u64));
                        (info).pre_clkoff_cb = Some(dsi_pre_clkoff_cb);
                        (info).pre_clkon_cb = Some(dsi_pre_clkon_cb);
                        (info).post_clkoff_cb = Some(dsi_post_clkoff_cb);
                        (info).post_clkon_cb = Some(dsi_post_clkon_cb);
                        (info).phy_config_cb = Some(dsi_display_mgr_phy_configure);
                        (info).phy_pll_toggle_cb = Some(dsi_display_mgr_phy_pll_toggle);
                        (info).priv_data = ((display) as *mut core::ffi::c_void);
                        (info).master_ndx = (*(display)).clk_master_idx;
                        (info).dsi_ctrl_count = (*(display)).ctrl_count;
                        (info).phy_pll_bypass = phy_pll_bypass(display);
                        snprintf((((&raw mut (info).name)) as *mut u8), (((32 as i32)) as u64), ((b"DSI_MNGR-%s\0".as_ptr()) as *const u8), (*(display)).name);
                        (*(display)).clk_mngr = dsi_display_clk_mngr_register((((&raw mut (info))) as *mut dsi_clk_info));
                        if IS_ERR_OR_NULL((((*(display)).clk_mngr) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(display)).clk_mngr) as *const core::ffi::c_void))) as i32);
                            (*(display)).clk_mngr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dsi clock registration failed, rc = %d\n\0".as_ptr()) as *const u8), rc);
                            break '__lbl_error_ctrl_deinit;
                        }
                        handle = dsi_register_clk_handle((*(display)).clk_mngr, client1);
                        if IS_ERR_OR_NULL(((handle) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err(((handle) as *const core::ffi::c_void))) as i32);
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to register %s client, rc = %d\n\0".as_ptr()) as *const u8), client1, rc);
                            break '__lbl_error_clk_deinit;
                        } else {
                            (*(display)).dsi_clk_handle = handle;
                        }
                        handle = dsi_register_clk_handle((*(display)).clk_mngr, client2);
                        if IS_ERR_OR_NULL(((handle) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err(((handle) as *const core::ffi::c_void))) as i32);
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to register %s client, rc = %d\n\0".as_ptr()) as *const u8), client2, rc);
                            break '__lbl_error_clk_client_deinit;
                        } else {
                            (*(display)).mdp_clk_handle = handle;
                        }
                        dsi_display_update_byte_intf_div(display);
                        rc = dsi_display_mipi_host_init(display);
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to initialize mipi host, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                            break '__lbl_error_ctrl_deinit;
                        }
                        rc = dsi_panel_drv_init((*(display)).panel, (((&raw mut (*(display)).host)) as *mut mipi_dsi_host));
                        if (rc) != 0 {
                            if ((rc) != (((517 as i32)).wrapping_neg())) {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to initialize panel driver, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                            }
                            break '__lbl_error_host_deinit;
                        }
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: Successfully bind display panel '%s %s'\n\0".as_ptr()) as *const u8), (*(display)).name, (if ((((*((*(display)).panel)).te_using_watchdog_timer) as i32)) != 0 { ((b"as sim panel\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
                        (*(display)).drm_dev = drm;
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_3; }
                                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                                if (((!(!((*(display_ctrl)).phy).is_null()))) || ((!(!((*(display_ctrl)).ctrl).is_null())))) {
                                    continue '__kf_loop_3;
                                }
                                (*((*(display_ctrl)).ctrl)).drm_dev = drm;
                                rc = dsi_phy_set_clk_freq((*(display_ctrl)).phy, (((&raw mut (*((*(display_ctrl)).ctrl)).clk_freq)) as *mut link_clk_freq));
                                if (rc) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set phy clk freq, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                    break '__lbl_error;
                                }
                            }
                        }
                        msm_register_vm_event(master, dev, (((&raw mut (vm_event_ops))) as *mut msm_vm_ops), ((display) as *mut core::ffi::c_void));
                        if (!((rc) != 0)) {
                            dsi_display_manager_register(display);
                        }
                        rc = mi_disp_feature_attach_display(((display) as *mut core::ffi::c_void), mi_get_disp_id((*(display)).display_type), (0 as i32));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013failed to attach %s display(%s intf)\n\0".as_ptr()) as *const u8), get_disp_id_name(((mi_get_disp_id((*(display)).display_type)) as u32)), get_disp_intf_type_name((0 as i32))) };
                        }
                        break '__lbl_error;
                    } // label: error_host_deinit
                    dsi_display_mipi_host_deinit(display);
                } // label: error_clk_client_deinit
                dsi_deregister_clk_handle((*(display)).dsi_clk_handle);
            } // label: error_clk_deinit
            dsi_display_clk_mngr_deregister((*(display)).clk_mngr);
        } // label: error_ctrl_deinit
        {
            i = ((i).wrapping_sub((1 as i32)));
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_4; }
                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                dsi_phy_drv_deinit((*(display_ctrl)).phy);
                dsi_ctrl_drv_deinit((*(display_ctrl)).ctrl);
                dsi_ctrl_put((*(display_ctrl)).ctrl);
                dsi_phy_put((*(display_ctrl)).phy);
            }
        }
        dsi_display_debugfs_deinit(display);
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 6511
unsafe extern "C" fn dsi_display_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((((!(!(dev).is_null()))) || ((!(!(pdev).is_null()))))) || ((!(!(master).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid param(s)\n\0".as_ptr()) as *const u8));
        return;
    }
    display = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dsi_display);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel_node).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display\n\0".as_ptr()) as *const u8));
        return;
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_display_manager_unregister(display);
    rc = dsi_display_mipi_host_deinit(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit mipi hosts, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_phy_drv_deinit((*(display_ctrl)).phy);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit phy%d driver, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
            }
            (*((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl))).ctrl)).post_cmd_tx_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
            rc = dsi_ctrl_drv_deinit((*(display_ctrl)).ctrl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit ctrl%d driver, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, i, rc);
            }
        }
    }
    atomic_set((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t), (0 as i32));
    dsi_display_debugfs_deinit(display);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
}

// source line 6577
unsafe extern "C" fn dsi_display_init(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_end: {
        rc = (0 as i32);
        pdev = (*(display)).pdev;
        {
            __mutex_init((((&raw mut (*(display)).display_lock)) as *mut mutex), ((b"&display->display_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        rc = _dsi_display_dev_init(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: device init failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_end;
        }
        if ((!((*(display)).panel).is_null()) && ((!(((((((*((*(display)).panel)).ctl_op_sync) as i32)) != 0) && ((!((strcmp((*((*(display)).panel)).r#type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)))))))) {
            rc = dsi_pwr_enable_regulator((((&raw mut (*((*(display)).panel)).power_info)) as *mut dsi_regulator_info), ((1 as i32)) != 0);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable vregs, rc=%d\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name, rc);
                return rc;
            }
        }
        rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (dsi_display_comp_ops))) as *const component_ops));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: component add failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: component add success: %s\n\0".as_ptr()) as *const u8), (*(display)).name);
    } // label: end
    return rc;
    0 as i32
}

// source line 6624
unsafe extern "C" fn dsi_display_firmware_display(mut fw: *const firmware, mut context: *mut core::ffi::c_void) {
    let mut display: *mut dsi_display = ((context) as *mut dsi_display);
    if !(fw).is_null() {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: reading data from firmware, size=%zd\n\0".as_ptr()) as *const u8), (*(fw)).size);
        (*(display)).fw = fw;
        if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            (*(display)).name = ((b"dsi_firmware_display\0".as_ptr()) as *const u8);
        } else {
            if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                (*(display)).name = ((b"dsi_firmware_display_secondary\0".as_ptr()) as *const u8);
            }
        }
    } else {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: no firmware available, fallback to device node\n\0".as_ptr()) as *const u8));
    }
    if (dsi_display_init(display)) != 0 {
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: success\n\0".as_ptr()) as *const u8));
}

// source line 6700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_dev_probe(mut pdev: *mut platform_device) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mdp_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut firm_req: bool = false;
    let mut boot_disp: *mut dsi_display_boot_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_boot_param);
    let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        panel_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        mdp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        rc = (0 as i32);
        index = (0 as i32);
        firm_req = ((0 as i32)) != 0;
        boot_disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_boot_param);
        if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: pdev not found\n\0".as_ptr()) as *const u8));
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        display = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (1936u64), (3264 as u32))) as *mut dsi_display);
        if (!(!(display).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(display)).post_cmd_tx_workq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dsi_post_cmd_tx_workq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dsi_post_cmd_tx_workq\0".as_ptr()) as *mut u8));
}
_res } };
        if (!(!((*(display)).post_cmd_tx_workq).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create work queue\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mdp_node = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,mdp\0".as_ptr()) as *const u8), (0 as i32));
        if (!(!(mdp_node).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: mdp_node not found\n\0".as_ptr()) as *const u8));
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(display)).trusted_vm_env = of_property_read_bool(((mdp_node) as *const device_node), ((b"qcom,sde-trusted-vm-env\0".as_ptr()) as *const u8));
        if (*(display)).trusted_vm_env {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: Display enabled with trusted vm path\n\0".as_ptr()) as *const u8));
        }
        (*(display)).panel_id = (((!((0 as i32)))) as u64);
        (*(display)).display_type = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if (!(!((*(display)).display_type).is_null())) {
            (*(display)).display_type = ((b"primary\0".as_ptr()) as *const u8);
        }
        if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
            index = (1 as i32);
        }
        boot_disp = (((((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((index) as isize))) as *mut dsi_display_boot_param);
        node = ((*(pdev)).dev).of_node;
        if (*(boot_disp)).boot_disp_en {
            panel_node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((((&raw mut (*(boot_disp)).name)) as *mut u8)) as *const u8));
            if (!(!(panel_node).is_null())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: %s panel_node %s not found\n\0".as_ptr()) as *const u8), (*(display)).display_type, (((&raw mut (*(boot_disp)).name)) as *mut u8));
            }
        } else {
            panel_node = of_parse_phandle(((node) as *const device_node), ((b"qcom,dsi-default-panel\0".as_ptr()) as *const u8), (0 as i32));
            if (!(!(panel_node).is_null())) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: %s default panel not found\n\0".as_ptr()) as *const u8), (*(display)).display_type);
            }
        }
        (*(boot_disp)).node = ((*(pdev)).dev).of_node;
        (*(boot_disp)).disp = ((display) as *mut core::ffi::c_void);
        (*(display)).panel_node = panel_node;
        if !((*(display)).panel_node).is_null() {
            (*(display)).name = (*((*(display)).panel_node)).name;
        }
        (*(display)).pdev = pdev;
        (*(display)).boot_disp = boot_disp;
        dsi_display_parse_cmdline_topology(display, ((index) as u32));
        platform_set_drvdata(pdev, ((display) as *mut core::ffi::c_void));
        if (!(dsi_display_validate_res(display))) {
            rc = ((517 as i32)).wrapping_neg();
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: resources required for display probe not present: rc=%d\n\0".as_ptr()) as *const u8), rc);
            break '__lbl_end;
        }
        if (((!((((((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset(((0 as i32)) as isize))).boot_disp_en) as i32)) != 0) || ((((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset(((1 as i32)) as isize))).boot_disp_en) as i32)) != 0))))) && (((1 as i32)) != 0)) {
            if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
                firm_req = (!((request_firmware_nowait((((&raw mut (__this_module))) as *mut module), ((1 as i32)) != 0, ((b"dsi_prop\0".as_ptr()) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device), (3264 as u32), ((display) as *mut core::ffi::c_void), Some(dsi_display_firmware_display))) != 0));
            } else {
                if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                    firm_req = (!((request_firmware_nowait((((&raw mut (__this_module))) as *mut module), ((1 as i32)) != 0, ((b"dsi_prop_sec\0".as_ptr()) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device), (3264 as u32), ((display) as *mut core::ffi::c_void), Some(dsi_display_firmware_display))) != 0));
                }
            }
        }
        if (!(firm_req)) {
            rc = dsi_display_init(display);
            if (rc) != 0 {
                break '__lbl_end;
            }
        }
        if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
            device_init_wakeup((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), ((1 as i32)) != 0);
        }
        return (0 as i32);
    } // label: end
    if !(boot_disp).is_null() {
        (*(boot_disp)).disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(boot_disp)).node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    }
    if !(display).is_null() {
        devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((display) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 6838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_dev_remove(mut pdev: *mut platform_device) {
    let mut i: i32 = (0 as i32);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(pdev).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid device\n\0".as_ptr()) as *const u8));
        return;
    }
    display = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut dsi_display);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel_node).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid param, display %pK, display panel node %pK\n\0".as_ptr()) as *const u8), display, (if !(display).is_null() { (*(display)).panel_node } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node) }));
        return;
    }
    if (((*((*(display)).panel)).panel_mode) == ((((1 as i32)) as u32))) {
        device_init_wakeup((((&raw mut (*((*(display)).pdev)).dev)) as *mut device), ((0 as i32)) != 0);
    }
    of_node_put((*(display)).panel_node);
    if !((*(display)).post_cmd_tx_workq).is_null() {
        { let mut _wq: *mut workqueue_struct = (*(display)).post_cmd_tx_workq;
__flush_workqueue(_wq);
 };
        destroy_workqueue((*(display)).post_cmd_tx_workq);
        (*(display)).post_cmd_tx_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                (*((*(ctrl)).ctrl)).post_cmd_tx_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
            }
        }
    }
    _dsi_display_dev_deinit(display);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            ((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).disp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        }
    }
    platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((display) as *const core::ffi::c_void));
}

// source line 6888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_num_of_displays(mut dev: *mut drm_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            let mut display: *mut dsi_display = ((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((i) as isize))).disp) as *mut dsi_display);
            if (((!(!(display).is_null()))) || ((!(!((*(display)).drm_dev).is_null())))) {
                continue '__kf_loop_1;
            }
            if (((*(display)).drm_dev) != (dev)) {
                continue '__kf_loop_1;
            }
            if ((((!(display).is_null()) && (!((*(display)).panel_node).is_null()))) || (((!(display).is_null()) && (!((*(display)).fw).is_null())))) {
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
    }
    return count;
}

// source line 6909
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_active_displays(mut dev: *mut drm_device, mut display_array: *mut *mut core::ffi::c_void, mut max_display_count: u32) -> i32 {
    let mut index: i32 = (0 as i32);
    let mut count: i32 = (0 as i32);
    if (((!(!(display_array).is_null()))) || ((!((max_display_count) != 0)))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    {
        index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) < ((2 as i32)))) { break '__kf_loop_1; }
            let mut display: *mut dsi_display = ((((*((((&raw mut (boot_displays))) as *mut dsi_display_boot_param)).wrapping_offset((index) as isize))).disp) as *mut dsi_display);
            if (((!(!(display).is_null()))) || ((!(!((*(display)).drm_dev).is_null())))) {
                continue '__kf_loop_1;
            }
            if (((*(display)).drm_dev) != (dev)) {
                continue '__kf_loop_1;
            }
            if ((((!(display).is_null()) && (!((*(display)).panel_node).is_null()))) || (((!(display).is_null()) && (!((*(display)).fw).is_null())))) {
                (*(display_array).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize)) = ((display) as *mut core::ffi::c_void);
            }
        }
    }
    return count;
}

// source line 6936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_active_state(mut display: *mut dsi_display, mut is_active: bool) {
    if (!(!(display).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    (*(display)).is_active = is_active;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
}

// source line 6946
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_drm_bridge_init(mut display: *mut dsi_display, mut enc: *mut drm_encoder, mut cesta_client: *mut sde_cesta_client) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut bridge: *mut dsi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
        if (((((!(!(display).is_null()))) || ((!(!((*(display)).drm_dev).is_null()))))) || ((!(!(enc).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid param(s)\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        r#priv = (((*((*(display)).drm_dev)).dev_private) as *mut msm_drm_private);
        if (!(!(r#priv).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Private data is not present\n\0".as_ptr()) as *const u8));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if !((*(display)).bridge).is_null() {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: display is already initialize\n\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        bridge = dsi_drm_bridge_init(display, (*(display)).drm_dev, enc);
        if IS_ERR_OR_NULL(((bridge) as *const core::ffi::c_void)) {
            rc = ((__kforge_ptr_err(((bridge) as *const core::ffi::c_void))) as i32);
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] brige init failed, %d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        (*(display)).bridge = bridge;
        (*((((&raw mut (*(r#priv)).bridges)) as *mut *mut drm_bridge)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).num_bridges)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (((&raw mut (*(bridge)).base)) as *mut drm_bridge);
        if (((*(display)).tx_cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_gem_object))) {
            rc = dsi_host_alloc_cmd_tx_buffer(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate cmd tx buffer memory\n\0".as_ptr()) as *const u8));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                if (!(!((*(ctrl)).ctrl).is_null())) {
                    continue '__kf_loop_1;
                }
                (*((*(ctrl)).ctrl)).cesta_client = cesta_client;
            }
        }
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 7003
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_drm_bridge_deinit(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_drm_bridge_cleanup((*(display)).bridge);
    (*(display)).bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_bridge);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 7024
unsafe extern "C" fn dsi_display_drm_ext_detect(mut connector: *mut drm_connector, mut force: bool, mut disp: *mut core::ffi::c_void) -> u32 {
    let mut display: *mut dsi_display = ((disp) as *mut dsi_display);
    return (((*((*((*(display)).ext_conn)).funcs)).detect).unwrap_unchecked())((*(display)).ext_conn, force);
}

// source line 7034
unsafe extern "C" fn dsi_display_drm_ext_get_modes(mut connector: *mut drm_connector, mut disp: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut display: *mut dsi_display = ((disp) as *mut dsi_display);
    let mut pmode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut pt: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut count: i32 = 0 as i32;
    if ((*((*(display)).panel)).num_timing_nodes) != 0 {
        return dsi_connector_get_modes(connector, disp, avail_res);
    }
    count = (((*((*((*(display)).ext_conn)).helper_private)).get_modes).unwrap_unchecked())((*(display)).ext_conn);
    {
        { { let __v: *mut drm_display_mode = { {
}
((((((((*((((&raw mut (*((*(display)).ext_conn)).probed_modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; pmode = __v; __v }; { let __v: *mut drm_display_mode = { {
}
(((((((((*(pmode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; pt = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut drm_display_mode = pt; pmode = __v; __v }; { let __v: *mut drm_display_mode = { {
}
(((((((((*(pt)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; pt = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(pmode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*((*(display)).ext_conn)).probed_modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_move_tail((((&raw mut (*(pmode)).head)) as *mut list_head), (((&raw mut (*(connector)).probed_modes)) as *mut list_head));
        }
    }
    (*(connector)).display_info = (*((*(display)).ext_conn)).display_info;
    return count;
}

// source line 7059
unsafe extern "C" fn dsi_display_drm_ext_mode_valid(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode, mut disp: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut display: *mut dsi_display = ((disp) as *mut dsi_display);
    let mut status: i32 = dsi_conn_mode_valid(connector, mode, disp, avail_res);
    if ((status) != ((0 as i32))) {
        return status;
    }
    return (((*((*((*(display)).ext_conn)).helper_private)).mode_valid).unwrap_unchecked())((*(display)).ext_conn, ((mode) as *const drm_display_mode));
}

// source line 7076
unsafe extern "C" fn dsi_display_drm_ext_atomic_check(mut connector: *mut drm_connector, mut disp: *mut core::ffi::c_void, mut state: *mut drm_atomic_commit) -> i32 {
    let mut display: *mut dsi_display = ((disp) as *mut dsi_display);
    let mut c_state: *mut drm_connector_state = drm_atomic_get_new_connector_state(((state) as *const drm_atomic_commit), connector);
    return (((*((*((*(display)).ext_conn)).helper_private)).atomic_check).unwrap_unchecked())((*(display)).ext_conn, state);
}

// source line 7089
unsafe extern "C" fn dsi_display_ext_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut disp: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut i: i32 = 0 as i32;
    if (((!(!(info).is_null()))) || ((!(!(disp).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    display = ((disp) as *mut dsi_display);
    if (!(!((*(display)).panel).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display panel\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    memset(((info) as *mut core::ffi::c_void), (0 as i32), (152u64));
    (*(info)).intf_type = (16 as i32);
    (*(info)).num_of_h_tiles = (*(display)).ctrl_count;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(info)).num_of_h_tiles))) { break '__kf_loop_1; }
            (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset((i) as isize)) = (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).cell_index;
        }
    }
    (*(info)).is_connected = (((*(connector)).status) != ((((2 as i32)) as u32)));
    if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        (*(info)).display_type = (((1 as i32)) as u32);
    } else {
        if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
            (*(info)).display_type = (((2 as i32)) as u32);
        }
    }
    { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((13 as i32)) as u32))); *__lp = __nv; __nv };
    (*(info)).curr_panel_mode = (((1 as i32)) as u32);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 7130
unsafe extern "C" fn dsi_display_ext_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    if (((((((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((mode_info) as *mut core::ffi::c_void), (0 as i32), (928u64));
    (*(mode_info)).frame_rate = ((drm_mode_vrefresh(drm_mode)) as u32);
    (*(mode_info)).vtotal = (((*(drm_mode)).vtotal) as u32);
    topology = (((&raw mut (*(mode_info)).topology)) as *mut msm_display_topology);
    (*(topology)).num_lm = (((if (((*(avail_res)).max_mixer_width) <= ((((*(drm_mode)).hdisplay) as u32))) { (2 as i32) } else { (1 as i32) })) as u32);
    (*(topology)).num_enc = (0 as u32);
    (*(topology)).num_intf = (*(topology)).num_lm;
    ((*(mode_info)).comp_info).comp_type = (0 as u32);
    return (0 as i32);
}

// source line 7156
unsafe extern "C" fn dsi_display_ext_get_bridge(mut bridge: *mut drm_bridge) -> *mut dsi_display_ext_bridge {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut dsi_bridge: *mut dsi_display_ext_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    let mut i: i32 = 0 as i32;
    if (((!(!(bridge).is_null()))) || ((!(!((*(bridge)).encoder).is_null())))) {
        { {
}
_printk(((b"\x013[sde error]invalid argument\n\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    }
    r#priv = (((*((*(bridge)).dev)).dev_private) as *mut msm_drm_private);
    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    drm_connector_list_iter_begin((*(sde_kms)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((*(sde_conn)).encoder) == ((*(bridge)).encoder)) {
            display = (((*(sde_conn)).display) as *mut dsi_display);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))).bridge) == (bridge)) {
                        dsi_bridge = (((((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))) as *mut dsi_display_ext_bridge);
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return dsi_bridge;
}

// source line 7194
unsafe extern "C" fn dsi_display_drm_ext_adjust_timing(mut display: *const dsi_display, mut mode: *mut drm_display_mode) {
    { let __lp = ((&raw mut (*(mode)).hdisplay)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((*(display)).ctrl_count) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mode)).hsync_start)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((*(display)).ctrl_count) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mode)).hsync_end)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((*(display)).ctrl_count) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mode)).htotal)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((*(display)).ctrl_count) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mode)).hskew)) as *mut u16; let __old = *__lp; let __nv = { let __b: u16 = (((*(display)).ctrl_count) as u16); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(mode)).clock)) as *mut i32; let __old = *__lp; let __nv = { let __b: i32 = (((*(display)).ctrl_count) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
}

// source line 7206
unsafe extern "C" fn dsi_display_drm_ext_bridge_mode_valid(mut bridge: *mut drm_bridge, mut info: *const drm_display_info, mut mode: *const drm_display_mode) -> i32 {
    let mut ext_bridge: *mut dsi_display_ext_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    let mut tmp: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    ext_bridge = dsi_display_ext_get_bridge(bridge);
    if (!(!(ext_bridge).is_null())) {
        return ((-1i128) as i32);
    }
    tmp = (*(mode));
    dsi_display_drm_ext_adjust_timing((((*(ext_bridge)).display) as *const dsi_display), (((&raw mut (tmp))) as *mut drm_display_mode));
    return (((*((*(ext_bridge)).orig_funcs)).mode_valid).unwrap_unchecked())(bridge, info, (((((&raw mut (tmp))) as *mut drm_display_mode)) as *const drm_display_mode));
}

// source line 7223
unsafe extern "C" fn dsi_display_drm_ext_bridge_mode_fixup(mut bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut ext_bridge: *mut dsi_display_ext_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    let mut tmp: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    ext_bridge = dsi_display_ext_get_bridge(bridge);
    if (!(!(ext_bridge).is_null())) {
        return ((0 as i32)) != 0;
    }
    tmp = (*(mode));
    dsi_display_drm_ext_adjust_timing((((*(ext_bridge)).display) as *const dsi_display), (((&raw mut (tmp))) as *mut drm_display_mode));
    return (((*((*(ext_bridge)).orig_funcs)).mode_fixup).unwrap_unchecked())(bridge, (((((&raw mut (tmp))) as *mut drm_display_mode)) as *const drm_display_mode), (((&raw mut (tmp))) as *mut drm_display_mode));
}

// source line 7240
unsafe extern "C" fn dsi_display_drm_ext_bridge_mode_set(mut bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *const drm_display_mode) {
    let mut ext_bridge: *mut dsi_display_ext_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    let mut tmp: drm_display_mode = core::mem::zeroed::<drm_display_mode>();
    ext_bridge = dsi_display_ext_get_bridge(bridge);
    if (!(!(ext_bridge).is_null())) {
        return;
    }
    tmp = (*(mode));
    dsi_display_drm_ext_adjust_timing((((*(ext_bridge)).display) as *const dsi_display), (((&raw mut (tmp))) as *mut drm_display_mode));
    (((*((*(ext_bridge)).orig_funcs)).mode_set).unwrap_unchecked())(bridge, (((((&raw mut (tmp))) as *mut drm_display_mode)) as *const drm_display_mode), (((((&raw mut (tmp))) as *mut drm_display_mode)) as *const drm_display_mode));
}

// source line 7257
unsafe extern "C" fn dsi_host_ext_attach(mut host: *mut mipi_dsi_host, mut dsi: *mut mipi_dsi_device) -> i32 {
    let mut display: *mut dsi_display = { {
}
(((((((host) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1552 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    if (((((!(!(host).is_null()))) || ((!(!(dsi).is_null()))))) || ((!(!((*(display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid param\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI[%s]: channel=%d, lanes=%d, format=%d, mode_flags=%lx\n\0".as_ptr()) as *const u8), (((&raw mut (*(dsi)).name)) as *mut u8), (*(dsi)).channel, (*(dsi)).lanes, (*(dsi)).format, (*(dsi)).mode_flags);
    panel = (*(display)).panel;
    ((*(panel)).host_config).data_lanes = (0 as u32);
    if (((*(dsi)).lanes) > ((0 as u32))) {
        { let __lp = ((&raw mut ((*(panel)).host_config).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(dsi)).lanes) > ((((1 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(panel)).host_config).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(dsi)).lanes) > ((((2 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(panel)).host_config).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((*(dsi)).lanes) > ((((3 as i32)) as u32))) {
        { let __lp = ((&raw mut ((*(panel)).host_config).data_lanes)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    match (((*(dsi)).format) as i128) {
        0 => '__kf_sw_1: {
            ((*(panel)).host_config).dst_format = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(panel)).host_config).dst_format = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(panel)).host_config).dst_format = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(panel)).host_config).dst_format = (0 as u32);
            break '__kf_sw_1;
        },
    }
    if ((((*(dsi)).mode_flags) & ((1 as u64)))) != 0 {
        (*(panel)).panel_mode = (((1 as i32)) as u32);
        if ((((*(dsi)).mode_flags) & ((2 as u64)))) != 0 {
            ((*(panel)).video_config).traffic_mode = (((2 as i32)) as u32);
        } else {
            if ((((*(dsi)).mode_flags) & ((4 as u64)))) != 0 {
                ((*(panel)).video_config).traffic_mode = (0 as u32);
            } else {
                ((*(panel)).video_config).traffic_mode = (((1 as i32)) as u32);
            }
        }
        ((*(panel)).video_config).hsa_lp11_en = ((((*(dsi)).mode_flags) & ((128 as u64)))) != 0;
        ((*(panel)).video_config).hbp_lp11_en = ((((*(dsi)).mode_flags) & ((64 as u64)))) != 0;
        ((*(panel)).video_config).hfp_lp11_en = ((((*(dsi)).mode_flags) & ((32 as u64)))) != 0;
        ((*(panel)).video_config).pulse_mode_hsa_he = ((((*(dsi)).mode_flags) & ((16 as u64)))) != 0;
    } else {
        (*(panel)).panel_mode = (((2 as i32)) as u32);
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: command mode not supported by ext bridge\n\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    ((*(panel)).bl_config).r#type = (((4 as i32)) as u32);
    return (0 as i32);
}

// source line 7346
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_drm_panel(mut display: *mut dsi_display) -> *mut drm_panel {
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013invalid param(s)\n\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    }
    return (((&raw mut (*((*(display)).panel)).drm_panel)) as *mut drm_panel);
}

// source line 7356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_has_dsc_switch_support(mut display: *mut dsi_display) -> bool {
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013invalid param(s)\n\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    return (*((*(display)).panel)).dsc_switch_supported;
}

// source line 7366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_drm_ext_bridge_init(mut display: *mut dsi_display, mut encoder: *mut drm_encoder, mut connector: *mut drm_connector) -> i32 {
    let mut drm: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut ext_bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut ext_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut prev_bridge: *mut drm_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_bridge);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ext_bridge_info: *mut dsi_display_ext_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ext_bridge);
    let mut c_encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((!(!(display).is_null()))) || ((!(!(encoder).is_null()))))) || ((!(!(connector).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        drm = (*(encoder)).dev;
        bridge = drm_bridge_chain_get_first_bridge(encoder);
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        prev_bridge = bridge;
        if ((!((*(display)).panel).is_null()) && ((!(((*((*(display)).panel)).host_config).ext_bridge_mode)))) {
            return (0 as i32);
        }
        if (!(!(bridge).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(display)).ext_bridge_cnt))) { break '__kf_loop_1; }
                ext_bridge_info = (((((((&raw mut (*(display)).ext_bridge)) as *mut dsi_display_ext_bridge)).wrapping_offset((i) as isize))) as *mut dsi_display_ext_bridge);
                if !((*(ext_bridge_info)).bridge).is_null() {
                    return (0 as i32);
                }
                ext_bridge = of_drm_find_bridge((*(ext_bridge_info)).node_of);
                if IS_ERR_OR_NULL(((ext_bridge) as *const core::ffi::c_void)) {
                    rc = ((__kforge_ptr_err(((ext_bridge) as *const core::ffi::c_void))) as i32);
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to find ext bridge\n\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
                if (((*(display)).ext_bridge_cnt) > ((((1 as i32)) as u32))) {
                    (*(ext_bridge_info)).bridge_funcs = (*((*(ext_bridge)).funcs));
                    if ((*((*(ext_bridge)).funcs)).mode_fixup).is_some() {
                        ((*(ext_bridge_info)).bridge_funcs).mode_fixup = Some(dsi_display_drm_ext_bridge_mode_fixup);
                    }
                    if ((*((*(ext_bridge)).funcs)).mode_valid).is_some() {
                        ((*(ext_bridge_info)).bridge_funcs).mode_valid = Some(dsi_display_drm_ext_bridge_mode_valid);
                    }
                    if ((*((*(ext_bridge)).funcs)).mode_set).is_some() {
                        ((*(ext_bridge_info)).bridge_funcs).mode_set = Some(dsi_display_drm_ext_bridge_mode_set);
                    }
                    (*(ext_bridge_info)).orig_funcs = (*(ext_bridge)).funcs;
                    (*(ext_bridge)).funcs = (((((&raw mut (*(ext_bridge_info)).bridge_funcs)) as *mut drm_bridge_funcs)) as *const drm_bridge_funcs);
                }
                rc = drm_bridge_attach(encoder, ext_bridge, prev_bridge, (((1 as i32)) as u32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] ext brige attach failed, %d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
                (*(ext_bridge_info)).display = ((display) as *mut core::ffi::c_void);
                (*(ext_bridge_info)).bridge = ext_bridge;
                prev_bridge = ext_bridge;
                spin_lock_irq((((&raw mut ((*(drm)).mode_config).connector_list_lock)) as *mut spinlock));
                ext_conn = { {
}
((((((((*((((&raw mut ((*(drm)).mode_config).connector_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_connector) };
                if (!(!(ext_conn).is_null())) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get external connector\n\0".as_ptr()) as *const u8));
                    rc = ((__kforge_ptr_err(((ext_conn) as *const core::ffi::c_void))) as i32);
                    spin_unlock_irq((((&raw mut ((*(drm)).mode_config).connector_list_lock)) as *mut spinlock));
                    break '__lbl_error;
                }
                {
                    c_encoder = { {
}
((((((((*((((&raw mut ((*((*(ext_conn)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(c_encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; c_encoder = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(c_encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(ext_conn)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                        if (!(((((*(ext_conn)).possible_encoders) & (drm_encoder_mask(((c_encoder) as *const drm_encoder))))) != 0)) {
                        } else {
                            break '__kf_loop_2;
                        }
                    }
                }
                if (!(!(c_encoder).is_null())) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to get encoder\n\0".as_ptr()) as *const u8));
                    rc = ((__kforge_ptr_err(((c_encoder) as *const core::ffi::c_void))) as i32);
                    spin_unlock_irq((((&raw mut ((*(drm)).mode_config).connector_list_lock)) as *mut spinlock));
                    break '__lbl_error;
                }
                if ((((!(ext_conn).is_null()) && (((ext_conn) != (connector))))) && (((((*(c_encoder)).base).id) == (((*((*(bridge)).encoder)).base).id)))) {
                    list_del_init((((&raw mut (*(ext_conn)).head)) as *mut list_head));
                    (*(display)).ext_conn = ext_conn;
                }
                spin_unlock_irq((((&raw mut ((*(drm)).mode_config).connector_list_lock)) as *mut spinlock));
                if (((((((!(!((*(display)).ext_conn).is_null()))) || ((!(!((*((*(display)).ext_conn)).funcs).is_null()))))) || ((!(!((*((*(display)).ext_conn)).helper_private).is_null()))))) || ((((*(display)).ext_bridge_cnt) > ((((1 as i32)) as u32))))) {
                    (*(display)).ext_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
                    continue '__kf_loop_1;
                }
                if ((*((*((*(display)).ext_conn)).funcs)).detect).is_some() {
                    ((*(sde_conn)).ops).detect = Some(dsi_display_drm_ext_detect);
                }
                if ((*((*((*(display)).ext_conn)).helper_private)).get_modes).is_some() {
                    ((*(sde_conn)).ops).get_modes = Some(dsi_display_drm_ext_get_modes);
                }
                if ((*((*((*(display)).ext_conn)).helper_private)).mode_valid).is_some() {
                    ((*(sde_conn)).ops).mode_valid = Some(dsi_display_drm_ext_mode_valid);
                }
                if ((*((*((*(display)).ext_conn)).helper_private)).atomic_check).is_some() {
                    ((*(sde_conn)).ops).atomic_check = Some(dsi_display_drm_ext_atomic_check);
                }
                ((*(sde_conn)).ops).get_info = Some(dsi_display_ext_get_info);
                ((*(sde_conn)).ops).get_mode_info = Some(dsi_display_ext_get_mode_info);
                ((*(display)).host).ops = (((((&raw mut (dsi_host_ext_ops))) as *mut mipi_dsi_host_ops)) as *const mipi_dsi_host_ops);
            }
        }
        return (0 as i32);
    } // label: error
    return rc;
    0 as i32
}

// source line 7509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut disp: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut phy_props: dsi_panel_phy_props = core::mem::zeroed::<dsi_panel_phy_props>();
    let mut host: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        if (((!(!(info).is_null()))) || ((!(!(disp).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        display = ((disp) as *mut dsi_display);
        if (!(!((*(display)).panel).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display panel\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        rc = dsi_panel_get_phy_props((*(display)).panel, (((&raw mut (phy_props))) as *mut dsi_panel_phy_props));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get panel phy props, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        memset(((info) as *mut core::ffi::c_void), (0 as i32), (152u64));
        (*(info)).intf_type = (16 as i32);
        (*(info)).num_of_h_tiles = (*(display)).ctrl_count;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(info)).num_of_h_tiles))) { break '__kf_loop_1; }
                if (((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).cell_index) > ((((1 as i32)) as u32))) {
                    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset((i) as isize)) = (((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).cell_index).wrapping_sub((((2 as i32)) as u32)));
                } else {
                    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset((i) as isize)) = (*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl)).cell_index;
                }
            }
        }
        (*(info)).is_connected = (*(display)).is_active;
        if (!((strcmp((*(display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            (*(info)).display_type = (((1 as i32)) as u32);
        } else {
            if (!((strcmp((*(display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                (*(info)).display_type = (((2 as i32)) as u32);
            }
        }
        (*(info)).width_mm = (phy_props).panel_width_mm;
        (*(info)).height_mm = (phy_props).panel_height_mm;
        (*(info)).max_width = (((1920 as i32)) as u32);
        (*(info)).max_height = (((1080 as i32)) as u32);
        (*(info)).qsync_min_fps = ((*((*(display)).panel)).qsync_caps).qsync_min_fps;
        (*(info)).hwfence_sw_override_always = ((*((*(display)).panel)).qsync_caps).hwfence_sw_override_always;
        (*(info)).has_qsync_min_fps_list = ((((*((*(display)).panel)).qsync_caps).qsync_min_fps_list_len) > ((0 as i32)));
        (*(info)).avr_step_fps = ((*((*(display)).panel)).avr_caps).avr_step_fps;
        (*(info)).esync_enabled = ((*((*(display)).panel)).esync_caps).esync_support;
        (*(info)).esync_milli_skew = ((*((*(display)).panel)).esync_caps).milli_skew;
        (*(info)).esync_hsync_milli_pulse_width = ((*((*(display)).panel)).esync_caps).hsync_milli_pulse_width;
        (*(info)).esync_emsync_fps = ((*((*(display)).panel)).esync_caps).emsync_fps;
        (*(info)).esync_emsync_milli_pulse_width = ((*((*(display)).panel)).esync_caps).emsync_milli_pulse_width;
        ((*(info)).vrr_caps).vrr_support = ((*((*(display)).panel)).vrr_caps).vrr_support;
        ((*(info)).vrr_caps).video_psr_support = ((*((*(display)).panel)).vrr_caps).video_psr_support;
        ((*(info)).vrr_caps).video_mrr_support = ((*((*(display)).panel)).vrr_caps).video_mrr_support;
        ((*(info)).vrr_caps).arp_support = ((*((*(display)).panel)).vrr_caps).arp_support;
        (*(info)).poms_align_vsync = (*((*(display)).panel)).poms_align_vsync;
        (*(info)).is_te_using_watchdog_timer = is_sim_panel(display);
        (*(info)).event_notification_disabled = (*((*(display)).panel)).event_notification_disabled;
        (*(info)).disable_cesta_hw_sleep = (*((*(display)).panel)).disable_cesta_hw_sleep;
        match (((*((*(display)).panel)).panel_mode) as i128) {
            1 => '__kf_sw_2: {
                (*(info)).curr_panel_mode = (((1 as i32)) as u32);
                { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                if (*((*(display)).panel)).panel_mode_switch_enabled {
                    { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                }
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                (*(info)).curr_panel_mode = (((2 as i32)) as u32);
                { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                if (*((*(display)).panel)).panel_mode_switch_enabled {
                    { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                }
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unknwown dsi panel mode %d\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).panel_mode);
                break '__kf_sw_2;
            },
        }
        if (((((((*((*(display)).panel)).esd_config).esd_enabled) as i32)) != 0) && ((!(is_sim_panel(display))))) {
            { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        }
        (*(info)).te_source = (*(display)).te_source;
        host = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
        if ((*(host)).split_link).enabled {
            { let __lp = ((&raw mut (*(info)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
        }
        (*(info)).dsc_count = (*((*(display)).panel)).dsc_count;
        (*(info)).lm_count = (*((*(display)).panel)).lm_count;
        (*(info)).ctl_op_sync = (*((*(display)).panel)).ctl_op_sync;
        (*(info)).is_master = (*(display)).is_master;
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 7616
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_mode_count(mut display: *mut dsi_display, mut count: *mut u32) -> i32 {
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display:%d panel:%d\n\0".as_ptr()) as *const u8), ((((display) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display)))) as i32), (if !(display).is_null() { (((((*(display)).panel) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel)))) as i32) } else { (0 as i32) }));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    (*(count)) = (*((*(display)).panel)).num_display_modes;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 7632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_adjust_mode_timing(mut display: *mut dsi_display, mut dsi_mode: *mut dsi_display_mode, mut lanes: i32, mut bpp: i32) {
    let mut new_htotal: u64 = 0 as u64;
    let mut new_vtotal: u64 = 0 as u64;
    let mut htotal: u64 = 0 as u64;
    let mut vtotal: u64 = 0 as u64;
    let mut old_htotal: u64 = 0 as u64;
    let mut div: u64 = 0 as u64;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut bits_per_symbol: u32 = (((16 as i32)) as u32);
    let mut num_of_symbols: u32 = (((7 as i32)) as u32);
    let mut i: i32 = (0 as i32);
    dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    if (!(((((*(dsi_mode)).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0)) {
        return;
    }
    if (!((*(dyn_clk_caps)).maintain_const_fps)) {
        return;
    }
    match (((*(dyn_clk_caps)).r#type) as i128) {
        1 => '__kf_sw_1: {
            vtotal = (((((((((*((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info))).v_active).wrapping_add((*((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info))).v_back_porch))).wrapping_add((*((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info))).v_sync_width))).wrapping_add((*((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info))).v_front_porch))) as u64);
            old_htotal = dsi_h_total_dce((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info));
            { let mut __base: u32 = (*(display)).ctrl_count;
let mut __rem: u32 = (({ let __a: u64 = old_htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
old_htotal = { let __a: u64 = old_htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            new_htotal = ((((*(dsi_mode)).timing).clk_rate_hz).wrapping_mul(((lanes) as u64)));
            div = ((((((bpp) as u64)).wrapping_mul(vtotal))).wrapping_mul(((((*(dsi_mode)).timing).refresh_rate) as u64)));
            if dsi_is_type_cphy((((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg)) {
                new_htotal = ((new_htotal).wrapping_mul(((bits_per_symbol) as u64)));
                div = ((div).wrapping_mul(((num_of_symbols) as u64)));
            }
            { let mut __base: u32 = ((div) as u32);
let mut __rem: u32 = (({ let __a: u64 = new_htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
new_htotal = { let __a: u64 = new_htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            if ((old_htotal) > (new_htotal)) {
                { let __lp = ((&raw mut ((*(dsi_mode)).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(((((((old_htotal).wrapping_sub(new_htotal))).wrapping_mul((((*(display)).ctrl_count) as u64)))) as u32)); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut ((*(dsi_mode)).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((new_htotal).wrapping_sub(old_htotal))).wrapping_mul((((*(display)).ctrl_count) as u64)))) as u32)); *__lp = __nv; __nv };
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            htotal = dsi_h_total_dce((((&raw mut (*(dsi_mode)).timing)) as *mut dsi_mode_info));
            { let mut __base: u32 = (*(display)).ctrl_count;
let mut __rem: u32 = (({ let __a: u64 = htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
htotal = { let __a: u64 = htotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            new_vtotal = ((((*(dsi_mode)).timing).clk_rate_hz).wrapping_mul(((lanes) as u64)));
            div = ((((((bpp) as u64)).wrapping_mul(htotal))).wrapping_mul(((((*(dsi_mode)).timing).refresh_rate) as u64)));
            if dsi_is_type_cphy((((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg)) {
                new_vtotal = ((new_vtotal).wrapping_mul(((bits_per_symbol) as u64)));
                div = ((div).wrapping_mul(((num_of_symbols) as u64)));
            }
            { let mut __base: u32 = ((div) as u32);
let mut __rem: u32 = (({ let __a: u64 = new_vtotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
new_vtotal = { let __a: u64 = new_vtotal; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            ((*(dsi_mode)).timing).v_front_porch = ((((((((new_vtotal).wrapping_sub(((((*(dsi_mode)).timing).v_back_porch) as u64)))).wrapping_sub(((((*(dsi_mode)).timing).v_sync_width) as u64)))).wrapping_sub(((((*(dsi_mode)).timing).v_active) as u64)))) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((*((*(dsi_mode)).priv_info)).bit_clk_list).count))) { break '__kf_loop_2; }
                    if ((((*(dsi_mode)).timing).clk_rate_hz) == ((((*(((*((*(dsi_mode)).priv_info)).bit_clk_list).rates).wrapping_offset((i) as isize))) as u64))) {
                        ((*(dsi_mode)).timing).h_front_porch = (*(((*((*(dsi_mode)).priv_info)).bit_clk_list).front_porches).wrapping_offset((i) as isize));
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (((*((*(dsi_mode)).priv_info)).bit_clk_list).count))) { break '__kf_loop_3; }
                    if ((((*(dsi_mode)).timing).clk_rate_hz) == ((((*(((*((*(dsi_mode)).priv_info)).bit_clk_list).rates).wrapping_offset((i) as isize))) as u64))) {
                        ((*(dsi_mode)).timing).v_front_porch = (*(((*((*(dsi_mode)).priv_info)).bit_clk_list).front_porches).wrapping_offset((i) as isize));
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    (*(dsi_mode)).pixel_clk_khz = ((div_u64(((((*(dsi_mode)).timing).clk_rate_hz).wrapping_mul(((lanes) as u64))), ((bpp) as u32))) as u32);
    { let mut __base: u32 = (((1000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = (((*(dsi_mode)).pixel_clk_khz) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
(*(dsi_mode)).pixel_clk_khz = (({ let __a: u64 = (((*(dsi_mode)).pixel_clk_khz) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
    { let __lp = ((&raw mut (*(dsi_mode)).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
}

// source line 7718
unsafe extern "C" fn _dsi_display_populate_bit_clks(mut display: *mut dsi_display, mut start: i32, mut end: i32) {
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut src: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut dst: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut cfg: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut bpp: i32 = 0 as i32;
    let mut lanes: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        return;
    }
    dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    if (!((*(dyn_clk_caps)).dyn_clk_support)) {
        return;
    }
    cfg = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    bpp = dsi_pixel_format_to_bpp((*(cfg)).dst_format);
    if ((((*(cfg)).data_lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(cfg)).data_lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(cfg)).data_lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(cfg)).data_lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    {
        i = start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (end))) { break '__kf_loop_1; }
            src = (((((*(display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            if (!(!(src).is_null())) {
                return;
            }
            if (!((((*((*(src)).priv_info)).bit_clk_list).count) != 0)) {
                continue '__kf_loop_1;
            }
            ((*(src)).timing).clk_rate_hz = (((*(((*((*(src)).priv_info)).bit_clk_list).rates).wrapping_offset(((0 as i32)) as isize))) as u64);
            dsi_display_adjust_mode_timing(display, src, lanes, bpp);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < (((*((*(src)).priv_info)).bit_clk_list).count))) { break '__kf_loop_2; }
                    memcpy((((((&raw mut (dst))) as *mut dsi_display_mode)) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), (208u64));
                    memcpy((((((&raw mut (dst).timing)) as *mut dsi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(src)).timing)) as *mut dsi_mode_info)) as *const core::ffi::c_void), (152u64));
                    ((dst).timing).clk_rate_hz = (((*(((*((*(src)).priv_info)).bit_clk_list).rates).wrapping_offset((j) as isize))) as u64);
                    dsi_display_adjust_mode_timing(display, (((&raw mut (dst))) as *mut dsi_display_mode), lanes, bpp);
                    match (((*(dyn_clk_caps)).r#type) as i128) {
                        1 => '__kf_sw_3: {
                            (*(((*((*(src)).priv_info)).bit_clk_list).front_porches).wrapping_offset((j) as isize)) = ((dst).timing).h_front_porch;
                            break '__kf_sw_3;
                        },
                        2 => '__kf_sw_3: {
                            (*(((*((*(src)).priv_info)).bit_clk_list).front_porches).wrapping_offset((j) as isize)) = ((dst).timing).v_front_porch;
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                    (*(((*((*(src)).priv_info)).bit_clk_list).pixel_clks_khz).wrapping_offset((j) as isize)) = (dst).pixel_clk_khz;
                }
            }
        }
    }
}

// source line 7786
unsafe extern "C" fn dsi_display_mode_dyn_clk_cpy(mut display: *mut dsi_display, mut src: *mut dsi_display_mode, mut dst: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut count: u32 = 0 as u32;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut bit_clk_list: *mut msm_dyn_clk_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dyn_clk_list);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        count = (0 as u32);
        dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
        if (!((*(dyn_clk_caps)).dyn_clk_support)) {
            return rc;
        }
        count = ((*((*(dst)).priv_info)).bit_clk_list).count;
        bit_clk_list = (((&raw mut (*((*(dst)).priv_info)).bit_clk_list)) as *mut msm_dyn_clk_list);
        (*(bit_clk_list)).front_porches = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!((*(bit_clk_list)).front_porches).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for front porch list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(bit_clk_list)).rates = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
        if (!(!((*(bit_clk_list)).rates).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for rates list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        memcpy((((*(bit_clk_list)).rates) as *mut core::ffi::c_void), ((((*((*(src)).priv_info)).bit_clk_list).rates) as *const core::ffi::c_void), ((((count) as u64)).wrapping_mul((4u64))));
        memcpy((((*(bit_clk_list)).front_porches) as *mut core::ffi::c_void), ((((*((*(src)).priv_info)).bit_clk_list).front_porches) as *const core::ffi::c_void), ((((count) as u64)).wrapping_mul((4u64))));
        (*(bit_clk_list)).pixel_clks_khz = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_array_noprof(((count) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u32);
        if (!(!((*(bit_clk_list)).pixel_clks_khz).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to allocate space for pixel clocks list\n\0".as_ptr()) as *const u8));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        return rc;
    } // label: error
    kfree((((*(bit_clk_list)).rates) as *const core::ffi::c_void));
    kfree((((*(bit_clk_list)).front_porches) as *const core::ffi::c_void));
    kfree((((*(bit_clk_list)).pixel_clks_khz) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 7840
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_restore_bit_clk(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut clk_rate_hz: u32 = (0 as u32);
    let mut front_porch: u32 = (0 as u32);
    if (((((!(!(display).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!((*(mode)).priv_info).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*((*(display)).panel)).dyn_clk_caps).dyn_clk_support)) {
        return (0 as i32);
    }
    clk_rate_hz = (*(display)).cached_clk_rate;
    if (((*((*(mode)).priv_info)).bit_clk_list).count) != 0 {
        clk_rate_hz = (*(((*((*(mode)).priv_info)).bit_clk_list).rates).wrapping_offset(((0 as i32)) as isize));
        front_porch = (*(((*((*(mode)).priv_info)).bit_clk_list).front_porches).wrapping_offset(((0 as i32)) as isize));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((*((*(mode)).priv_info)).bit_clk_list).count))) { break '__kf_loop_1; }
                if (((*(display)).dyn_bit_clk) == ((*(((*((*(mode)).priv_info)).bit_clk_list).rates).wrapping_offset((i) as isize)))) {
                    clk_rate_hz = (*(display)).dyn_bit_clk;
                    front_porch = (*(((*((*(mode)).priv_info)).bit_clk_list).front_porches).wrapping_offset((i) as isize));
                }
            }
        }
        if (((!((*(display)).dyn_bit_clk_pending))) && (((*(display)).dyn_bit_clk) != 0)) {
            match ((((*((*(display)).panel)).dyn_clk_caps).r#type) as i128) {
                1 | 3 => '__kf_sw_2: {
                    ((*(mode)).timing).h_front_porch = front_porch;
                    break '__kf_sw_2;
                },
                2 | 4 => '__kf_sw_2: {
                    ((*(mode)).timing).v_front_porch = front_porch;
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    break '__kf_sw_2;
                },
            }
        }
    }
    ((*(mode)).timing).clk_rate_hz = ((clk_rate_hz) as u64);
    (*((*(mode)).priv_info)).clk_rate_hz = ((clk_rate_hz) as u64);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_restore_bit_clk\0".as_ptr()) as *const u8), (7889 as i32), ((-1i128) as i32), clk_rate_hz, (*(display)).cached_clk_rate, (*(display)).dyn_bit_clk, (3235823343 as u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: clk_rate_hz:%u, cached_clk_rate:%u, dyn_bit_clk:%u\n\0".as_ptr()) as *const u8), clk_rate_hz, (*(display)).cached_clk_rate, (*(display)).dyn_bit_clk);
    return (0 as i32);
}

// source line 7895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_put_mode(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode) {
    dsi_panel_put_mode(mode);
}

// source line 7901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_modes_helper(mut display: *mut dsi_display, mut ctrl: *mut dsi_display_ctrl, mut timing_mode_count: u32, mut dfps_caps: dsi_dfps_capabilities, mut qsync_caps: *mut dsi_qsync_capabilities, mut dyn_clk_caps: *mut dsi_dyn_clk_caps, mut avr_caps: *mut dsi_avr_capabilities) -> i32 {
    let mut dsc_modes: i32 = (0 as i32);
    let mut nondsc_modes: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    let mut num_dfps_rates: u32 = 0 as u32;
    let mut mode_idx: u32 = 0 as u32;
    let mut sublinks_count: u32 = 0 as u32;
    let mut array_idx: u32 = (0 as u32);
    let mut is_split_link: bool = false;
    let mut support_cmd_mode: bool = false;
    let mut support_video_mode: bool = false;
    let mut host: *mut dsi_host_common_cfg = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    let mut fps_type: *mut dsi_dfps_capabilities = (((&raw mut (*((*(display)).panel)).dfps_caps)) as *mut dsi_dfps_capabilities);
    {
        mode_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode_idx; let __nv = (__old).wrapping_add(1); mode_idx = __nv; __old }; }
            if !(((mode_idx) < (timing_mode_count))) { break '__kf_loop_1; }
            let mut display_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
            let mut topology_override: i32 = ((1 as i32)).wrapping_neg();
            let mut is_preferred: bool = ((0 as i32)) != 0;
            let mut frame_threshold_us: u32 = (*((*(ctrl)).ctrl)).frame_threshold_time_us;
            let mut bit_clk_list: *mut msm_dyn_clk_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dyn_clk_list);
            memset((((((&raw mut (display_mode))) as *mut dsi_display_mode)) as *mut core::ffi::c_void), (0 as i32), (208u64));
            (display_mode).priv_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((5016u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((5016u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_display_mode_priv_info);
            if (!(!((display_mode).priv_info).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                return rc;
            }
            (*((display_mode).priv_info)).widebus_support = ((*((*(ctrl)).ctrl)).hw).widebus_support;
            if (((((*(display)).cmdline_timing) as u32)) == ((display_mode).mode_idx)) {
                topology_override = (*(display)).cmdline_topology;
                is_preferred = ((1 as i32)) != 0;
            }
            rc = dsi_panel_get_mode((*(display)).panel, mode_idx, (((&raw mut (display_mode))) as *mut dsi_display_mode), topology_override);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get mode idx %d from panel\n\0".as_ptr()) as *const u8), (*(display)).name, mode_idx);
                kfree((((display_mode).priv_info) as *const core::ffi::c_void));
                (display_mode).priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            support_cmd_mode = ((((display_mode).panel_mode_caps) & ((((2 as i32)) as u32)))) != 0;
            support_video_mode = ((((display_mode).panel_mode_caps) & ((((1 as i32)) as u32)))) != 0;
            if (*((display_mode).priv_info)).dsc_enabled {
                { let __old = dsc_modes; let __nv = (__old).wrapping_add(1); dsc_modes = __nv; __old };
            } else {
                { let __old = nondsc_modes; let __nv = (__old).wrapping_add(1); nondsc_modes = __nv; __old };
            }
            if (((((((*(host)).dst_format) == ((((7 as i32)) as u32)))) && ((((((display_mode).timing).dsc_enabled) as i32)) != 0))) && ((!((*((display_mode).priv_info)).widebus_support)))) {
                (*(host)).dst_format = (((3 as i32)) as u32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: updated dst_format from %d to %d\n\0".as_ptr()) as *const u8), (7 as i32), (*(host)).dst_format);
            }
            num_dfps_rates = (if (((!((dfps_caps).dfps_support))) || ((!(support_video_mode)))) { (((1 as i32)) as u32) } else { (dfps_caps).dfps_list_len });
            if support_cmd_mode {
                dsi_panel_calc_dsi_transfer_time((((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg), (((&raw mut (display_mode))) as *mut dsi_display_mode), frame_threshold_us);
                (*((display_mode).priv_info)).dsi_transfer_time_us = ((display_mode).timing).dsi_transfer_time_us;
                (*((display_mode).priv_info)).min_dsi_clk_hz = ((display_mode).timing).min_dsi_clk_hz;
                (*((display_mode).priv_info)).mdp_transfer_time_us = ((display_mode).timing).mdp_transfer_time_us;
            }
            is_split_link = ((*(host)).split_link).enabled;
            sublinks_count = ((*(host)).split_link).num_sublinks;
            if (((((is_split_link) as i32)) != 0) && (((sublinks_count) > ((((1 as i32)) as u32))))) {
                { let __lp = ((&raw mut ((display_mode).timing).h_active)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_sync_width)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_skew)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (display_mode).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul(sublinks_count); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut ((display_mode).timing).h_active)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_front_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_sync_width)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_back_porch)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut ((display_mode).timing).h_skew)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (display_mode).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((*(display)).ctrl_count); *__lp = __nv; __nv };
            }
            start = ((array_idx) as i32);
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (num_dfps_rates))) { break '__kf_loop_2; }
                    let mut sub_mode: *mut dsi_display_mode = (((((*(display)).modes).wrapping_offset((array_idx) as isize))) as *mut dsi_display_mode);
                    let mut curr_refresh_rate: u32 = 0 as u32;
                    if (!(!(sub_mode).is_null())) {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid mode data\n\0".as_ptr()) as *const u8));
                        rc = ((14 as i32)).wrapping_neg();
                        return rc;
                    }
                    memcpy(((sub_mode) as *mut core::ffi::c_void), (((((&raw mut (display_mode))) as *mut dsi_display_mode)) as *const core::ffi::c_void), (208u64));
                    { let __old = array_idx; let __nv = (__old).wrapping_add(1); array_idx = __nv; __old };
                    if (((!((((*(sub_mode)).timing).qsync_min_fps) != 0))) && (((*(qsync_caps)).qsync_min_fps) != 0)) {
                        ((*(sub_mode)).timing).qsync_min_fps = (*(qsync_caps)).qsync_min_fps;
                    }
                    if (((!((((*(sub_mode)).timing).avr_step_fps) != 0))) && (((*(avr_caps)).avr_step_fps) != 0)) {
                        ((*(sub_mode)).timing).avr_step_fps = (*(avr_caps)).avr_step_fps;
                    }
                    (*((display_mode).priv_info)).qsync_min_fps = ((*(sub_mode)).timing).qsync_min_fps;
                    (*((display_mode).priv_info)).avr_step_fps = ((*(sub_mode)).timing).avr_step_fps;
                    if (((!((dfps_caps).dfps_support))) || ((!(support_video_mode)))) {
                        continue '__kf_loop_2;
                    }
                    (*(sub_mode)).priv_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((display_mode).priv_info) as *const core::ffi::c_void), (5016u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((display_mode).priv_info) as *const core::ffi::c_void), (5016u64), (3264 as u32));
}
_res } }) as *mut dsi_display_mode_priv_info);
                    if (!(!((*(sub_mode)).priv_info).is_null())) {
                        rc = ((12 as i32)).wrapping_neg();
                        return rc;
                    }
                    rc = dsi_display_mode_dyn_clk_cpy(display, (((&raw mut (display_mode))) as *mut dsi_display_mode), sub_mode);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unable to copy dyn clock list\n\0".as_ptr()) as *const u8));
                        return rc;
                    }
                    { let __lp = ((&raw mut (*(sub_mode)).mode_idx)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((array_idx).wrapping_sub((((1 as i32)) as u32)))); *__lp = __nv; __nv };
                    curr_refresh_rate = ((*(sub_mode)).timing).refresh_rate;
                    ((*(sub_mode)).timing).refresh_rate = (*((dfps_caps).dfps_list).wrapping_offset((i) as isize));
                    if ((((*(qsync_caps)).qsync_min_fps) != 0) && (((*(qsync_caps)).qsync_min_fps_list_len) != 0)) {
                        ((*(sub_mode)).timing).qsync_min_fps = (*((*(qsync_caps)).qsync_min_fps_list).wrapping_offset((i) as isize));
                        (*((*(sub_mode)).priv_info)).qsync_min_fps = ((*(sub_mode)).timing).qsync_min_fps;
                    }
                    if ((*(avr_caps)).avr_step_fps_list_len) != 0 {
                        ((*(sub_mode)).timing).avr_step_fps = (*((*(avr_caps)).avr_step_fps_list).wrapping_offset((i) as isize));
                        (*((*(sub_mode)).priv_info)).avr_step_fps = ((*(sub_mode)).timing).avr_step_fps;
                    }
                    ((*(sub_mode)).mi_timing).timing_refresh_rate = ((*(sub_mode)).timing).refresh_rate;
                    ((*(sub_mode)).mi_timing).ddic_mode = (0 as u32);
                    ((*(sub_mode)).mi_timing).sf_refresh_rate = ((*(sub_mode)).timing).refresh_rate;
                    ((*(sub_mode)).mi_timing).ddic_min_refresh_rate = ((*(sub_mode)).timing).refresh_rate;
                    if ((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((8 as i32)) as u32))))) {
                        if ((((*(sub_mode)).timing).refresh_rate) == ((((30 as i32)) as u32))) {
                            (*(fps_type)).r#type = (((3 as i32)) as u32);
                        } else {
                            (*(fps_type)).r#type = (((4 as i32)) as u32);
                        }
                    }
                    dsi_display_get_dfps_timing(display, sub_mode, curr_refresh_rate);
                    dsi_panel_get_fps_switch_cmd((*(display)).panel, sub_mode, ((*(sub_mode)).timing).refresh_rate);
                    if ((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((8 as i32)) as u32))))) {
                        if ((((*(sub_mode)).timing).refresh_rate) == ((((90 as i32)) as u32))) {
                            ((*(sub_mode)).timing).v_front_porch = (((988 as i32)) as u32);
                        }
                    }
                    (*(sub_mode)).panel_mode_caps = (((1 as i32)) as u32);
                }
            }
            end = ((array_idx) as i32);
            _dsi_display_populate_bit_clks(display, start, end);
            if is_preferred {
                ((*((*(display)).modes).wrapping_offset((start) as isize))).is_preferred = ((1 as i32)) != 0;
            }
            bit_clk_list = (((&raw mut (*((display_mode).priv_info)).bit_clk_list)) as *mut msm_dyn_clk_list);
            if (((((support_video_mode) as i32)) != 0) && (((((dfps_caps).dfps_support) as i32)) != 0)) {
                if (*(dyn_clk_caps)).dyn_clk_support {
                    kfree((((*(bit_clk_list)).rates) as *const core::ffi::c_void));
                    kfree((((*(bit_clk_list)).front_porches) as *const core::ffi::c_void));
                    kfree((((*(bit_clk_list)).pixel_clks_khz) as *const core::ffi::c_void));
                }
                kfree((((display_mode).priv_info) as *const core::ffi::c_void));
            }
        }
    }
    if (((dsc_modes) != 0) && ((nondsc_modes) != 0)) {
        (*((*(display)).panel)).dsc_switch_supported = ((1 as i32)) != 0;
    }
    return rc;
}

// source line 8131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_modes(mut display: *mut dsi_display, mut out_modes: *mut *mut dsi_display_mode) -> i32 {
    let mut dfps_caps: dsi_dfps_capabilities = core::mem::zeroed::<dsi_dfps_capabilities>();
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut timing_mode_count: u32 = 0 as u32;
    let mut display_mode_count: u32 = 0 as u32;
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut rc: i32 = 0 as i32;
    let mut qsync_caps: *mut dsi_qsync_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_qsync_capabilities);
    let mut avr_caps: *mut dsi_avr_capabilities = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_avr_capabilities);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_exit: {
            rc = ((22 as i32)).wrapping_neg();
            if (((!(!(display).is_null()))) || ((!(!(out_modes).is_null())))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            (*(out_modes)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))) as *mut dsi_display_ctrl);
            mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            if !((*(display)).modes).is_null() {
                break '__lbl_exit;
            }
            display_mode_count = (*((*(display)).panel)).num_display_modes;
            (*(display)).modes = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((display_mode_count) as u64), (208u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((display_mode_count) as u64), (208u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_display_mode);
            if (!(!((*(display)).modes).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = dsi_panel_get_dfps_caps((*(display)).panel, (((&raw mut (dfps_caps))) as *mut dsi_dfps_capabilities));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get dfps caps from panel\n\0".as_ptr()) as *const u8), (*(display)).name);
                break '__lbl_error;
            }
            qsync_caps = (((&raw mut (*((*(display)).panel)).qsync_caps)) as *mut dsi_qsync_capabilities);
            dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
            avr_caps = (((&raw mut (*((*(display)).panel)).avr_caps)) as *mut dsi_avr_capabilities);
            timing_mode_count = (*((*(display)).panel)).num_timing_nodes;
            if (((((*(display)).cmdline_timing) != (((1 as i32)).wrapping_neg()))) && ((((((*(display)).cmdline_timing) as u32)) >= (timing_mode_count)))) {
                (*(display)).cmdline_timing = ((1 as i32)).wrapping_neg();
            }
            rc = dsi_display_get_modes_helper(display, ctrl, timing_mode_count, dfps_caps, qsync_caps, dyn_clk_caps, avr_caps);
            if (rc) != 0 {
                break '__lbl_error;
            }
        } // label: exit
        (*(out_modes)) = (*(display)).modes;
        rc = (0 as i32);
    } // label: error
    if (rc) != 0 {
        kfree((((*(display)).modes) as *const core::ffi::c_void));
        (*(display)).modes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 8201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_panel_vfp(mut dsi_display: *mut core::ffi::c_void, mut h_active: i32, mut v_active: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut count: u32 = 0 as u32;
    let mut refresh_rate: u32 = (0 as u32);
    let mut dfps_caps: dsi_dfps_capabilities = core::mem::zeroed::<dsi_dfps_capabilities>();
    let mut display: *mut dsi_display = ((dsi_display) as *mut dsi_display);
    let mut host: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    count = (*((*(display)).panel)).num_display_modes;
    if !((*((*(display)).panel)).cur_mode).is_null() {
        refresh_rate = ((*((*((*(display)).panel)).cur_mode)).timing).refresh_rate;
    }
    dsi_panel_get_dfps_caps((*(display)).panel, (((&raw mut (dfps_caps))) as *mut dsi_dfps_capabilities));
    if (dfps_caps).dfps_support {
        refresh_rate = (dfps_caps).max_refresh_rate;
    }
    if (!((refresh_rate) != 0)) {
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Null Refresh Rate\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    host = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    if ((*(host)).split_link).enabled {
        { let __old = h_active; let __nv = __old.wrapping_mul(((((*(host)).split_link).num_sublinks) as i32)); h_active = __nv; __nv };
    } else {
        { let __old = h_active; let __nv = __old.wrapping_mul((((*(display)).ctrl_count) as i32)); h_active = __nv; __nv };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (count))) { break '__kf_loop_1; }
            let mut m: *mut dsi_display_mode = (((((*(display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            if ((((((!(m).is_null()) && (((((v_active) as u32)) == (((*(m)).timing).v_active))))) && (((((h_active) as u32)) == (((*(m)).timing).h_active))))) && (((refresh_rate) == (((*(m)).timing).refresh_rate)))) {
                rc = ((((*(m)).timing).v_front_porch) as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 8251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_default_lms(mut dsi_display: *mut core::ffi::c_void, mut num_lm: *mut u32) -> i32 {
    let mut display: *mut dsi_display = ((dsi_display) as *mut dsi_display);
    let mut count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    (*(num_lm)) = (0 as u32);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    count = (*((*(display)).panel)).num_display_modes;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    if (!(!((*(display)).modes).is_null())) {
        let mut m: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
        rc = dsi_display_get_modes(display, (((&raw mut (m))) as *mut *mut dsi_display_mode));
        if (rc) != 0 {
            return rc;
        }
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            let mut m: *mut dsi_display_mode = (((((*(display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            (*(num_lm)) = { let mut __UNIQUE_ID_x__777: u32 = ((*((*(m)).priv_info)).topology).num_lm;
let mut __UNIQUE_ID_y__778: u32 = (*(num_lm));
{
    {
    }
}
(if ((__UNIQUE_ID_x__777) > (__UNIQUE_ID_y__778)) { __UNIQUE_ID_x__777 } else { __UNIQUE_ID_y__778 }) };
        }
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 8282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_avoid_cmd_transfer(mut display: *mut core::ffi::c_void, mut avoid_transfer: bool) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    if ((((dsi_display) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display)))) || ((((*(dsi_display)).panel) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel))))) {
        return ((22 as i32)).wrapping_neg();
    }
    panel = (*(dsi_display)).panel;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_avoid_cmd_transfer\0".as_ptr()) as *const u8), (8291 as i32), ((-1i128) as i32), ((avoid_transfer) as i32), (3235823343 as u32));
    if avoid_transfer {
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    } else {
        mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 8301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_update_transfer_time(mut display: *mut core::ffi::c_void, mut transfer_time: u32) -> i32 {
    let mut disp: *mut dsi_display = ((display) as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut transfer_time_min: u32 = 0 as u32;
    let mut transfer_time_max: u32 = 0 as u32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (((((!(!((*(disp)).panel).is_null()))) || ((!(!((*((*(disp)).panel)).cur_mode).is_null()))))) || ((!(!((*((*((*(disp)).panel)).cur_mode)).priv_info).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    transfer_time_min = (*((*((*((*(disp)).panel)).cur_mode)).priv_info)).mdp_transfer_time_us_min;
    transfer_time_max = (*((*((*((*(disp)).panel)).cur_mode)).priv_info)).mdp_transfer_time_us_max;
    if (((!((transfer_time_min) != 0))) || ((!((transfer_time_max) != 0)))) {
        return (0 as i32);
    }
    if ((((transfer_time) < (transfer_time_min))) || (((transfer_time) > (transfer_time_max)))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid transfer time %u, min: %u, max: %u\n\0".as_ptr()) as *const u8), transfer_time, transfer_time_min, transfer_time_max);
        return ((22 as i32)).wrapping_neg();
    }
    (*((*((*((*(disp)).panel)).cur_mode)).priv_info)).mdp_transfer_time_us = transfer_time;
    (*((*((*((*(disp)).panel)).cur_mode)).priv_info)).dsi_transfer_time_us = transfer_time;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(disp)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(disp)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            rc = dsi_ctrl_update_host_config((*(ctrl)).ctrl, (((&raw mut (*(disp)).config)) as *mut dsi_host_config), (*((*(disp)).panel)).cur_mode, (0 as i32), (*(disp)).dsi_clk_handle);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to update ctrl config, rc=%d\n\0".as_ptr()) as *const u8), (*(disp)).name, rc);
                return rc;
            }
        }
    }
    atomic_set((((&raw mut (*(disp)).clkrate_change_pending)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 8341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_panel_scan_line(mut display: *mut core::ffi::c_void, mut scan_line: *mut u16, mut scan_line_ts: *mut i64) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut scan_line_tx_buffer: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut rx_buffer: [u8; 2] = core::mem::zeroed::<[u8; 2]>();
    let mut rx_len: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ts: i64 = 0 as i64;
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        scan_line_tx_buffer = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u8);
__init[1] = (((1 as i32)) as u8);
__init[2] = (0 as u8);
__init[3] = (((10 as i32)) as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (((1 as i32)) as u8);
__init[7] = (((69 as i32)) as u8);
__init };
        rc = (0 as i32);
        ts = (0 as i64);
        if (((((!(!(dsi_display).is_null()))) || ((!(!(scan_line).is_null()))))) || ((!(!(scan_line_ts).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_get_panel_scan_line\0".as_ptr()) as *const u8), (8352 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
        rx_len = dsi_display_cmd_receive(((dsi_display) as *mut core::ffi::c_void), (((((&raw mut (scan_line_tx_buffer))) as *mut u8)) as *const u8), (((8 as u64)) as u32), (((&raw mut (rx_buffer))) as *mut u8), (((2 as u64)) as u32), (((&raw mut (ts))) as *mut i64));
        if ((rx_len) <= ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(scan_line)) = (((((((((*((((&raw mut (rx_buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (rx_buffer))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u16);
        (*(scan_line_ts)) = ts;
    } // label: end
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_get_panel_scan_line\0".as_ptr()) as *const u8), (8365 as i32), ((-1i128) as i32), (8738 as i32), rx_len, (((*((((&raw mut (rx_buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (rx_buffer))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ktime_us_delta(ktime_get(), ts), (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 8369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_clk_state(mut display: *mut core::ffi::c_void, mut clk_type: u32, mut clk_state: u32) -> i32 {
    let mut disp: *mut dsi_display = ((display) as *mut dsi_display);
    if (((!(!(disp).is_null()))) || ((!(!((*(disp)).mdp_clk_handle).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_display_clk_ctrl((*(disp)).mdp_clk_handle, clk_type, clk_state);
}

// source line 8381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_get_clk_rate(mut display: *mut core::ffi::c_void, mut idx: u32, mut clk_type: u32, mut clk_rate: *mut u64) -> i32 {
    let mut disp: *mut dsi_display = ((display) as *mut dsi_display);
    if (((!(!(disp).is_null()))) || ((!(!((*(disp)).mdp_clk_handle).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_display_clk_mngr_get_clk_rate((*(disp)).mdp_clk_handle, idx, clk_type, clk_rate);
}

// source line 8393
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_idle_pc_state(mut display: *mut core::ffi::c_void, mut idle_pc: bool) {
    let mut disp: *mut dsi_display = ((display) as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    if (!(!(disp).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid arg\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(disp)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(disp)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            (*((*(ctrl)).ctrl)).idle_pc = idle_pc;
        }
    }
}

// source line 8414
unsafe extern "C" fn dsi_display_match_timings(mut mode1: *const dsi_display_mode, mut mode2: *mut dsi_display_mode, mut match_flags: u32) -> bool {
    let mut is_matching: bool = false;
    '__lbl_end: {
        is_matching = ((0 as i32)) != 0;
        if (((match_flags) & ((((1 as i32)) as u32)))) != 0 {
            is_matching = ((((((((*(mode1)).timing).h_active) == (((*(mode2)).timing).h_active))) && (((((*(mode1)).timing).v_active) == (((*(mode2)).timing).v_active))))) && (((((*(mode1)).timing).refresh_rate) == (((*(mode2)).timing).refresh_rate))));
            if (!(is_matching)) {
                break '__lbl_end;
            }
        }
        if (((match_flags) & ((((2 as i32)) as u32)))) != 0 {
            is_matching = ((((((((((((((((*(mode1)).timing).h_back_porch) == (((*(mode2)).timing).h_back_porch))) && (((((*(mode1)).timing).h_front_porch) == (((*(mode2)).timing).h_front_porch))))) && (((((*(mode1)).timing).h_sync_width) == (((*(mode2)).timing).h_sync_width))))) && (((((*(mode1)).timing).h_skew) == (((*(mode2)).timing).h_skew))))) && (((((*(mode1)).timing).v_back_porch) == (((*(mode2)).timing).v_back_porch))))) && (((((*(mode1)).timing).v_front_porch) == (((*(mode2)).timing).v_front_porch))))) && (((((*(mode1)).timing).v_sync_width) == (((*(mode2)).timing).v_sync_width))));
        }
    } // label: end
    return is_matching;
    false
}

// source line 8440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mode_match(mut mode1: *const dsi_display_mode, mut mode2: *mut dsi_display_mode, mut match_flags: u32) -> bool {
    if (((!(!(mode1).is_null()))) && ((!(!(mode2).is_null())))) {
        return ((1 as i32)) != 0;
    }
    if (((!(!(mode1).is_null()))) || ((!(!(mode2).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (((((match_flags) & ((((3 as i32)) as u32)))) != 0) && ((!(dsi_display_match_timings(mode1, mode2, match_flags))))) {
        return ((0 as i32)) != 0;
    }
    if (((((match_flags) & ((((4 as i32)) as u32)))) != 0) && ((((((*((*(mode1)).priv_info)).dsc_enabled) as i32)) != ((((*((*(mode2)).priv_info)).dsc_enabled) as i32))))) {
        return ((0 as i32)) != 0;
    }
    if (((((match_flags) & ((((8 as i32)) as u32)))) != 0) && ((((*(mode1)).pixel_format_caps) != ((*(mode2)).pixel_format_caps)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 8464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_find_mode(mut display: *mut dsi_display, mut cmp: *mut dsi_display_mode, mut sub_mode: *mut msm_sub_mode, mut out_mode: *mut *mut dsi_display_mode) -> i32 {
    let mut count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut m: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut match_flags: u32 = (((3 as i32)) as u32);
    let mut priv_info: *mut dsi_display_mode_priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    if (((!(!(display).is_null()))) || ((!(!(out_mode).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_mode)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    count = (*((*(display)).panel)).num_display_modes;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    if (!(!((*(display)).modes).is_null())) {
        rc = dsi_display_get_modes(display, (((&raw mut (m))) as *mut *mut dsi_display_mode));
        if (rc) != 0 {
            return rc;
        }
    }
    priv_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((5016u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((5016u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut dsi_display_mode_priv_info);
    if ((((priv_info) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            m = (((((*(display)).modes).wrapping_offset((i) as isize))) as *mut dsi_display_mode);
            if (*(dyn_clk_caps)).maintain_const_fps {
                match_flags = (((1 as i32)) as u32);
            }
            if ((!(sub_mode).is_null()) && (((*(sub_mode)).dsc_mode) != 0)) {
                { let __old = match_flags; let __nv = (__old | ((((4 as i32)) as u32))); match_flags = __nv; __nv };
                (*(cmp)).priv_info = priv_info;
                (*((*(cmp)).priv_info)).dsc_enabled = ((if (((*(sub_mode)).dsc_mode) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            }
            if !(sub_mode).is_null() {
                match (((*(sub_mode)).pixel_format_mode) as i128) {
                    1 => '__kf_sw_2: {
                        (*(cmp)).pixel_format_caps = (((3 as i32)) as u32);
                        { let __old = match_flags; let __nv = (__old | ((((8 as i32)) as u32))); match_flags = __nv; __nv };
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*(cmp)).pixel_format_caps = (((7 as i32)) as u32);
                        { let __old = match_flags; let __nv = (__old | ((((8 as i32)) as u32))); match_flags = __nv; __nv };
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
            }
            if dsi_display_mode_match(((cmp) as *const dsi_display_mode), m, match_flags) {
                (*(out_mode)) = m;
                rc = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    (*(cmp)).priv_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode_priv_info);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    kvfree(((priv_info) as *const core::ffi::c_void));
    if (!(!((*(out_mode))).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to find mode for v_active %u h_active %u fps %u pclk %u\n\0".as_ptr()) as *const u8), (*(display)).name, ((*(cmp)).timing).v_active, ((*(cmp)).timing).h_active, ((*(cmp)).timing).refresh_rate, (*(cmp)).pixel_clk_khz);
        rc = ((2 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 8555
#[inline(always)]
unsafe extern "C" fn dsi_display_mode_switch_dfps(mut cur: *mut dsi_display_mode, mut adj: *mut dsi_display_mode) -> bool {
    if ((((((*(cur)).timing).h_front_porch) != (((*(adj)).timing).h_front_porch))) || (((((*(cur)).timing).v_front_porch) != (((*(adj)).timing).v_front_porch)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 8581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_validate_mode_change(mut display: *mut dsi_display, mut cur_mode: *mut dsi_display_mode, mut adj_mode: *mut dsi_display_mode) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dfps_caps: dsi_dfps_capabilities = core::mem::zeroed::<dsi_dfps_capabilities>();
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((!(!(display).is_null()))) || ((!(!(adj_mode).is_null()))))) || ((!(!((*(display)).drm_conn).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(!((*(display)).panel).is_null()))) || ((!(!((*((*(display)).panel)).cur_mode).is_null())))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Current panel mode not set\n\0".as_ptr()) as *const u8));
            return rc;
        }
        if ((((((*(cur_mode)).timing).v_active) != (((*(adj_mode)).timing).v_active))) || (((((*(cur_mode)).timing).h_active) != (((*(adj_mode)).timing).h_active)))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Avoid VRR and POMS when resolution is changed\n\0".as_ptr()) as *const u8));
            return rc;
        }
        sde_conn = { {
}
((((((((*(display)).drm_conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        if (((((*(sde_conn)).expected_panel_mode) == ((((1 as i32)) as u32)))) && (((((*(display)).config).panel_mode) == ((((2 as i32)) as u32))))) {
            { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8614 as i32), ((-1i128) as i32), (13107 as i32), (*(sde_conn)).expected_panel_mode, ((*(display)).config).panel_mode, (3235823343 as u32));
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Panel operating mode change to video detected\n\0".as_ptr()) as *const u8));
        } else {
            if (((((*(sde_conn)).expected_panel_mode) == ((((2 as i32)) as u32)))) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
                { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8620 as i32), ((-1i128) as i32), (17476 as i32), (*(sde_conn)).expected_panel_mode, ((*(display)).config).panel_mode, (3235823343 as u32));
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Panel operating mode change to command detected\n\0".as_ptr()) as *const u8));
            } else {
                if ((((((*(cur_mode)).timing).dsc_enabled) as i32)) != (((((*(adj_mode)).timing).dsc_enabled) as i32))) {
                    { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8625 as i32), ((-1i128) as i32), (21845 as i32), ((((*(cur_mode)).timing).dsc_enabled) as i32), ((((*(adj_mode)).timing).dsc_enabled) as i32), (3235823343 as u32));
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSC mode change detected\n\0".as_ptr()) as *const u8));
                } else {
                    if (((*(cur_mode)).pixel_format_caps) != ((*(adj_mode)).pixel_format_caps)) {
                        { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
                        ((*((*(display)).panel)).host_config).dst_format = (*(adj_mode)).pixel_format_caps;
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8631 as i32), ((-1i128) as i32), (26214 as i32), (*(cur_mode)).pixel_format_caps, (*(adj_mode)).pixel_format_caps, (3235823343 as u32));
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: BPP mode change detected\n\0".as_ptr()) as *const u8));
                    } else {
                        dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
                        if dsi_display_mode_switch_dfps(cur_mode, adj_mode) {
                            dsi_panel_get_dfps_caps((*(display)).panel, (((&raw mut (dfps_caps))) as *mut dsi_dfps_capabilities));
                            if ((((((dfps_caps).dfps_support) as i32)) != 0) || (((((*(dyn_clk_caps)).maintain_const_fps) as i32)) != 0)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Mode switch is seamless variable refresh\n\0".as_ptr()) as *const u8));
                                { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8648 as i32), ((-1i128) as i32), (30583 as i32), ((*(cur_mode)).timing).refresh_rate, ((*(adj_mode)).timing).refresh_rate, ((*(cur_mode)).timing).h_front_porch, ((*(adj_mode)).timing).h_front_porch, ((*(cur_mode)).timing).v_front_porch, ((*(adj_mode)).timing).v_front_porch, (3235823343 as u32));
                            }
                        }
                        if (*(display)).dyn_bit_clk_pending {
                            if (*(dyn_clk_caps)).dyn_clk_support {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dynamic clk change detected\n\0".as_ptr()) as *const u8));
                                if ((((((*(adj_mode)).dsi_mode_flags) & ((((16 as i32)) as u32)))) != 0) && ((!((*(dyn_clk_caps)).maintain_const_fps)))) {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dfps and dyn clk not supported in same commit\n\0".as_ptr()) as *const u8));
                                    rc = ((524 as i32)).wrapping_neg();
                                    break '__lbl_error;
                                }
                                if ((((((*(display)).config).panel_mode) == ((((1 as i32)) as u32)))) && (((((*(dyn_clk_caps)).maintain_const_fps) as i32)) != 0)) {
                                    { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
                                }
                                { let __lp = ((&raw mut (*(adj_mode)).dsi_mode_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
                                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_validate_mode_change\0".as_ptr()) as *const u8), (8677 as i32), ((-1i128) as i32), (34952 as i32), (*(cur_mode)).pixel_clk_khz, (*(adj_mode)).pixel_clk_khz, (3235823343 as u32));
                            }
                            (*(display)).dyn_bit_clk_pending = ((0 as i32)) != 0;
                        }
                    }
                }
            }
        }
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 8688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_validate_mode(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode, mut flags: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut adj_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    '__lbl_error: {
        rc = (0 as i32);
        if (((!(!(display).is_null()))) || ((!(!(mode).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        adj_mode = (*(mode));
        adjust_timing_by_ctrl_count(((display) as *const dsi_display), (((&raw mut (adj_mode))) as *mut dsi_display_mode));
        rc = dsi_panel_validate_mode((*(display)).panel, (((&raw mut (adj_mode))) as *mut dsi_display_mode));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel mode validation failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            break '__lbl_error;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_validate_timing((*(ctrl)).ctrl, (((&raw mut (adj_mode).timing)) as *mut dsi_mode_info));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] ctrl mode validation failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
                rc = dsi_phy_validate_mode((*(ctrl)).phy, (((&raw mut (adj_mode).timing)) as *mut dsi_mode_info));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] phy mode validation failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            }
        }
        if (((((flags) & ((((1 as i32)) as u32)))) != 0) && (((((*(mode)).dsi_mode_flags) & ((((1 as i32)) as u32)))) != 0)) {
            rc = ((dsi_display_validate_mode_seamless(display, mode)) as i32);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] seamless not possible rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error;
            }
        }
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 8797
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_mode(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode, mut flags: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut adj_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut timing: dsi_mode_info = core::mem::zeroed::<dsi_mode_info>();
    let mut last_mode: dsi_display_mode = core::mem::zeroed::<dsi_display_mode>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((!(!(display).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!((*(display)).panel).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        adj_mode = (*(mode));
        timing = (adj_mode).timing;
        adjust_timing_by_ctrl_count(((display) as *const dsi_display), (((&raw mut (adj_mode))) as *mut dsi_display_mode));
        if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
            (*((*(display)).panel)).cur_mode = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((208u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dsi_display_mode);
            if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        rc = dsi_display_restore_bit_clk(display, (((&raw mut (adj_mode))) as *mut dsi_display_mode));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] bit clk rate cannot be restored\n\0".as_ptr()) as *const u8), (*(display)).name);
            break '__lbl_error;
        }
        rc = dsi_display_validate_mode_set(display, (((&raw mut (adj_mode))) as *mut dsi_display_mode), flags);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] mode cannot be set\n\0".as_ptr()) as *const u8), (*(display)).name);
            break '__lbl_error;
        }
        rc = dsi_display_set_mode_sub(display, (((&raw mut (adj_mode))) as *mut dsi_display_mode), flags);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set mode\n\0".as_ptr()) as *const u8), (*(display)).name);
            break '__lbl_error;
        }
        memcpy((((((&raw mut (last_mode))) as *mut dsi_display_mode)) as *mut core::ffi::c_void), (((*((*(display)).panel)).cur_mode) as *const core::ffi::c_void), (208u64));
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: mdp_transfer_time=%d, clk_rate=%llu, hactive=%d, vactive=%d, fps=%d,ddic_mode=%s, sf_fps=%d, ddic_min_fps=%d\n\0".as_ptr()) as *const u8), (*((adj_mode).priv_info)).mdp_transfer_time_us, (*((adj_mode).priv_info)).clk_rate_hz, (timing).h_active, (timing).v_active, (timing).refresh_rate, get_ddic_mode_name(((adj_mode).mi_timing).ddic_mode), ((adj_mode).mi_timing).sf_refresh_rate, ((adj_mode).mi_timing).ddic_min_refresh_rate);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_set_mode\0".as_ptr()) as *const u8), (8873 as i32), ((-1i128) as i32), (*((adj_mode).priv_info)).mdp_transfer_time_us, (timing).h_active, (timing).v_active, (timing).refresh_rate, (*((adj_mode).priv_info)).clk_rate_hz, (3235823343 as u32));
        memcpy((((*((*(display)).panel)).cur_mode) as *mut core::ffi::c_void), (((((&raw mut (adj_mode))) as *mut dsi_display_mode)) as *const core::ffi::c_void), (208u64));
        if ((((((last_mode).timing).refresh_rate) != ((timing).refresh_rate))) || (((((last_mode).mi_timing).ddic_mode) != (((adj_mode).mi_timing).ddic_mode)))) {
            mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(display)).display_type), (((4 as i32)) as u32), (((4u64)) as u32), ((((adj_mode).mi_timing).ddic_min_refresh_rate) as u64));
            mi_disp_feature_sysfs_notify(mi_get_disp_id((*(display)).display_type), (1 as i32));
        }
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 8900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_set_tpg_state(mut display: *mut dsi_display, mut enable: bool, mut r#type: u32, mut init_val: u32, mut pattern: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_set_tpg_state((*(ctrl)).ctrl, enable, r#type, init_val, pattern);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to set tpg state for host_%d\n\0".as_ptr()) as *const u8), (*(display)).name, i);
                    break '__lbl_error;
                }
                if (((((enable) as i32)) != 0) && (((((*((*(ctrl)).ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))))) {
                    rc = dsi_ctrl_trigger_test_pattern((*(ctrl)).ctrl);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to start tpg for host_%d\n\0".as_ptr()) as *const u8), (*(display)).name, i);
                        break '__lbl_error;
                    }
                }
            }
        }
        (*(display)).is_tpg_enabled = enable;
    } // label: error
    return rc;
    0 as i32
}

// source line 8935
unsafe extern "C" fn dsi_display_pre_switch(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_ctrl_clk_off_core: {
            '__lbl_error_ctrl_deinit: {
                '__lbl_error_ctrl_clk_off_link: {
                    rc = (0 as i32);
                    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (((1 as i32)) as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                        break '__lbl_error;
                    }
                    rc = dsi_display_ctrl_update(display);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to update DSI controller, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                        break '__lbl_error_ctrl_clk_off_core;
                    }
                    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((2 as i32)) as u32), (((1 as i32)) as u32));
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI link clock, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                        break '__lbl_error_ctrl_deinit;
                    }
                    if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
                        rc = dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (((1 as i32)) as u32));
                        if (rc) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI esync clock, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                            break '__lbl_error_ctrl_clk_off_link;
                        }
                    }
                    break '__lbl_error;
                } // label: error_ctrl_clk_off_link
                dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((2 as i32)) as u32), (0 as u32));
            } // label: error_ctrl_deinit
            dsi_display_ctrl_deinit(display);
        } // label: error_ctrl_clk_off_core
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
    } // label: error
    return rc;
    0 as i32
}

// source line 8987
unsafe extern "C" fn _dsi_display_validate_host_state(mut display: *mut dsi_display) -> bool {
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            if (!(dsi_ctrl_validate_host_state((*(ctrl)).ctrl))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 9003
unsafe extern "C" fn dsi_display_handle_fifo_underflow(mut work: *mut work_struct) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    display = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1656 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Invalid recovery use case\n\0".as_ptr()) as *const u8));
        return;
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    if (!(_dsi_display_validate_host_state(display))) {
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: handle DSI FIFO underflow error\n\0".as_ptr()) as *const u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_fifo_underflow\0".as_ptr()) as *const u8), (9022 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
    dsi_display_soft_reset(((display) as *mut core::ffi::c_void));
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_fifo_underflow\0".as_ptr()) as *const u8), (9029 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
}

// source line 9034
unsafe extern "C" fn dsi_display_handle_fifo_overflow(mut work: *mut work_struct) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mask: i32 = 0 as i32;
    let mut cb_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, u32, u32, u32) -> i32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, u32, u32, u32) -> i32>::None);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut version: u32 = 0 as u32;
    '__lbl_end: {
        display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        mask = (((1048576 as u64)) as i32);
        version = (0 as u32);
        display = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1688 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
        if (((((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((((*((*(display)).panel)).panel_mode) != ((((1 as i32)) as u32)))))) || ((atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Invalid recovery use case\n\0".as_ptr()) as *const u8));
            return;
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        if (!(_dsi_display_validate_host_state(display))) {
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            return;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: handle DSI FIFO overflow error\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_fifo_overflow\0".as_ptr()) as *const u8), (9063 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        version = ((dsi_ctrl_get_hw_version((*(ctrl)).ctrl)) as u32);
        if (((!((version) != 0))) || (((version) < ((((537001985 as i32)) as u32))))) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_reset((*(ctrl)).ctrl, mask);
                rc = dsi_phy_lane_reset((*(ctrl)).phy);
            }
        }
        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        if (((*((*(ctrl)).ctrl)).recovery_cb).event_cb).is_some() {
            cb_func = ((*((*(ctrl)).ctrl)).recovery_cb).event_cb;
            data = ((*((*(ctrl)).ctrl)).recovery_cb).event_usr_ptr;
            rc = ((cb_func).unwrap_unchecked())(data, (((2 as i32)) as u32), (*(display)).clk_master_idx, (0 as u32), (0 as u32), (0 as u32), (0 as u32));
            if ((rc) < ((0 as i32))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: sde callback failed\n\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                dsi_ctrl_vid_engine_en((*(ctrl)).ctrl, ((1 as i32)) != 0);
            }
        }
        udelay((((200 as i32)) as u64));
    } // label: end
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_fifo_overflow\0".as_ptr()) as *const u8), (9110 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
}

// source line 9115
unsafe extern "C" fn dsi_display_handle_lp_rx_timeout(mut work: *mut work_struct) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mask: i32 = 0 as i32;
    let mut cb_func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, u32, u32, u32) -> i32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, u32, u32, u32, u32) -> i32>::None);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut version: u32 = 0 as u32;
    '__lbl_end: {
        display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        mask = (((2031616 as u64)) as i32);
        version = (0 as u32);
        display = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1720 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
        if (((((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((((*((*(display)).panel)).panel_mode) != ((((1 as i32)) as u32)))))) || ((atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Invalid recovery use case\n\0".as_ptr()) as *const u8));
            return;
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        if (!(_dsi_display_validate_host_state(display))) {
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            return;
        }
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: handle DSI LP RX Timeout error\n\0".as_ptr()) as *const u8));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_lp_rx_timeout\0".as_ptr()) as *const u8), (9144 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        version = ((dsi_ctrl_get_hw_version((*(ctrl)).ctrl)) as u32);
        if (((!((version) != 0))) || (((version) < ((((537001985 as i32)) as u32))))) {
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                rc = dsi_ctrl_reset((*(ctrl)).ctrl, mask);
                rc = dsi_phy_lane_reset((*(ctrl)).phy);
            }
        }
        ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        if (((*((*(ctrl)).ctrl)).recovery_cb).event_cb).is_some() {
            cb_func = ((*((*(ctrl)).ctrl)).recovery_cb).event_cb;
            data = ((*((*(ctrl)).ctrl)).recovery_cb).event_usr_ptr;
            rc = ((cb_func).unwrap_unchecked())(data, (((2 as i32)) as u32), (*(display)).clk_master_idx, (0 as u32), (0 as u32), (0 as u32), (0 as u32));
            if ((rc) < ((0 as i32))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: Target is in suspend/shutdown\n\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                dsi_ctrl_vid_engine_en((*(ctrl)).ctrl, ((1 as i32)) != 0);
            }
        }
        udelay((((200 as i32)) as u64));
    } // label: end
    dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_handle_lp_rx_timeout\0".as_ptr()) as *const u8), (9191 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
}

// source line 9196
unsafe extern "C" fn dsi_display_cb_error_handler(mut data: *mut core::ffi::c_void, mut event_idx: u32, mut instance_idx: u32, mut data0: u32, mut data1: u32, mut data2: u32, mut data3: u32) -> i32 {
    let mut display: *mut dsi_display = ((data) as *mut dsi_display);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).err_workq).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((event_idx) as i128) {
        2 => '__kf_sw_1: {
            queue_work((*(display)).err_workq, (((&raw mut (*(display)).fifo_underflow_work)) as *mut work_struct));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            queue_work((*(display)).err_workq, (((&raw mut (*(display)).fifo_overflow_work)) as *mut work_struct));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            queue_work((*(display)).err_workq, (((&raw mut (*(display)).lp_rx_timeout_work)) as *mut work_struct));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-warn]: unhandled error interrupt: %d\n\0".as_ptr()) as *const u8), event_idx);
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 9224
unsafe extern "C" fn dsi_display_register_error_handler(mut display: *mut dsi_display) {
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut event_info: dsi_event_cb_info = core::mem::zeroed::<dsi_event_cb_info>();
    if (!(!(display).is_null())) {
        return;
    }
    (*(display)).err_workq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dsi_err_workq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"dsi_err_workq\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!((*(display)).err_workq).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to create dsi workq!\n\0".as_ptr()) as *const u8));
        return;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(display)).fifo_underflow_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(display)).fifo_underflow_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(display)).fifo_underflow_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(display)).fifo_underflow_work)) as *mut work_struct))).func = Some(dsi_display_handle_fifo_underflow);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(display)).fifo_overflow_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(display)).fifo_overflow_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(display)).fifo_overflow_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(display)).fifo_overflow_work)) as *mut work_struct))).func = Some(dsi_display_handle_fifo_overflow);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(display)).lp_rx_timeout_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(display)).lp_rx_timeout_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(display)).lp_rx_timeout_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(display)).lp_rx_timeout_work)) as *mut work_struct))).func = Some(dsi_display_handle_lp_rx_timeout);
        }
    }
    memset((((((&raw mut (event_info))) as *mut dsi_event_cb_info)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (event_info).event_cb = Some(dsi_display_cb_error_handler);
    (event_info).event_usr_ptr = ((display) as *mut core::ffi::c_void);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            ((*((*(ctrl)).ctrl)).irq_info).irq_err_cb = event_info;
        }
    }
}

// source line 9257
unsafe extern "C" fn dsi_display_unregister_error_handler(mut display: *mut dsi_display) {
    let mut i: i32 = (0 as i32);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    if (!(!(display).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            memset((((((&raw mut ((*((*(ctrl)).ctrl)).irq_info).irq_err_cb)) as *mut dsi_event_cb_info)) as *mut core::ffi::c_void), (0 as i32), (24u64));
        }
    }
    if !((*(display)).err_workq).is_null() {
        destroy_workqueue((*(display)).err_workq);
        (*(display)).err_workq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
}

// source line 9277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_prepare(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    '__lbl_error: {
        '__lbl_error_panel_post_unprep: {
            '__lbl_error_ctrl_clk_off: {
                '__lbl_error_phy_disable: {
                    '__lbl_error_ctrl_deinit: {
                        '__lbl_error_host_engine_off: {
                            '__lbl_error_ctrl_link_off: {
                                '__lbl_error_ctrl_esync_off: {
                                    rc = (0 as i32);
                                    if (!(!(display).is_null())) {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
                                        return ((22 as i32)).wrapping_neg();
                                    }
                                    if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no valid mode set for the display\n\0".as_ptr()) as *const u8));
                                        return ((22 as i32)).wrapping_neg();
                                    }
                                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_prepare\0".as_ptr()) as *const u8), (9292 as i32), ((-1i128) as i32), (4369 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
                                    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
                                    (*(display)).hw_ownership = ((1 as i32)) != 0;
                                    mode = (*((*(display)).panel)).cur_mode;
                                    dsi_display_init_ctrl(display);
                                    dsi_display_set_ctrl_esd_check_flag(display, ((0 as i32)) != 0);
                                    if (!((*(display)).trusted_vm_env)) {
                                        dsi_display_ctrl_isr_configure(display, ((1 as i32)) != 0);
                                    }
                                    if ((((*(mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0 {
                                        if ((((((*(display)).is_cont_splash_enabled) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
                                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DMS not supported on first frame\n\0".as_ptr()) as *const u8));
                                            rc = ((22 as i32)).wrapping_neg();
                                            break '__lbl_error;
                                        }
                                        if (!(is_skip_op_required(display))) {
                                            rc = dsi_display_pre_switch(display);
                                            if (rc) != 0 {
                                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel pre-switch failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                            }
                                            break '__lbl_error;
                                        }
                                    }
                                    if (((!((*(display)).poms_pending))) && ((!(is_skip_op_required(display))))) {
                                        rc = dsi_display_mgr_panel_pre_prepare(display);
                                        if (rc) != 0 {
                                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel pre-prepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                            break '__lbl_error;
                                        }
                                    }
                                    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (((1 as i32)) as u32));
                                    if (rc) != 0 {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI core clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                        break '__lbl_error_panel_post_unprep;
                                    }
                                    if (((!((*((*(display)).panel)).ulps_suspend_enabled))) || ((!((*(display)).ulps_enabled)))) {
                                        rc = dsi_display_mgr_phy_enable(display);
                                        if (rc) != 0 {
                                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI PHY, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                            break '__lbl_error_ctrl_clk_off;
                                        }
                                    }
                                    rc = dsi_display_ctrl_init(display);
                                    if (rc) != 0 {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to setup DSI controller, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                        break '__lbl_error_phy_disable;
                                    }
                                    dsi_display_register_error_handler(display);
                                    rc = dsi_display_ctrl_host_enable(display);
                                    if (rc) != 0 {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI host, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                        break '__lbl_error_ctrl_deinit;
                                    }
                                    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((2 as i32)) as u32), (((1 as i32)) as u32));
                                    if (rc) != 0 {
                                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                        break '__lbl_error_host_engine_off;
                                    }
                                    if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
                                        rc = dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (((1 as i32)) as u32));
                                        if (rc) != 0 {
                                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI esync clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                            break '__lbl_error_ctrl_link_off;
                                        }
                                    }
                                    if (!(is_skip_op_required(display))) {
                                        rc = dsi_display_soft_reset(((display) as *mut core::ffi::c_void));
                                        if (rc) != 0 {
                                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed soft reset, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                            break '__lbl_error_ctrl_esync_off;
                                        }
                                        if (!((*(display)).poms_pending)) {
                                            rc = dsi_panel_prepare((*(display)).panel);
                                            if (rc) != 0 {
                                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel prepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                                                break '__lbl_error_ctrl_esync_off;
                                            }
                                        }
                                    }
                                    break '__lbl_error;
                                } // label: error_ctrl_esync_off
                                if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
                                    dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (0 as u32));
                                }
                            } // label: error_ctrl_link_off
                            dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((2 as i32)) as u32), (0 as u32));
                        } // label: error_host_engine_off
                        dsi_display_ctrl_host_disable(display);
                    } // label: error_ctrl_deinit
                    dsi_display_ctrl_deinit(display);
                } // label: error_phy_disable
                dsi_display_mgr_phy_disable(display);
            } // label: error_ctrl_clk_off
            dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
        } // label: error_panel_post_unprep
        dsi_display_mgr_panel_post_unprepare(display);
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_prepare\0".as_ptr()) as *const u8), (9443 as i32), ((-1i128) as i32), (8738 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 9447
unsafe extern "C" fn dsi_display_calc_ctrl_roi(mut display: *const dsi_display, mut ctrl: *const dsi_display_ctrl, mut req_rois: *const msm_roi_list, mut out_roi: *mut dsi_rect) -> i32 {
    let mut bounds: *const dsi_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const dsi_rect);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut roi_caps: *mut msm_roi_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_caps);
    let mut req_roi: dsi_rect = core::mem::zeroed::<dsi_rect>();
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        bounds = (((((&raw mut (*((*(ctrl)).ctrl)).mode_bounds)) as *mut dsi_rect)) as *const dsi_rect);
        req_roi = { let mut __init: dsi_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
        rc = (0 as i32);
        cur_mode = (*((*(display)).panel)).cur_mode;
        if (!(!(cur_mode).is_null())) {
            return (0 as i32);
        }
        roi_caps = (((&raw mut (*((*(cur_mode)).priv_info)).roi_caps)) as *mut msm_roi_caps);
        if (((*(req_rois)).num_rects) > ((*(roi_caps)).num_roi)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: request for %d rois greater than max %d\n\0".as_ptr()) as *const u8), (*(req_rois)).num_rects, (*(roi_caps)).num_roi);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(((*(req_rois)).num_rects) != 0)) {
            (*(out_roi)) = (*(bounds));
            break '__lbl_exit;
        }
        (req_roi).x = ((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1;
        (req_roi).y = ((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1;
        (req_roi).w = ((((((((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x2) as i32)).wrapping_sub(((((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).x1) as i32)))) as u16);
        (req_roi).h = ((((((((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y2) as i32)).wrapping_sub(((((*((((&raw const (*(req_rois)).roi)) as *const drm_clip_rect)).wrapping_offset(((0 as i32)) as isize))).y1) as i32)))) as u16);
        dsi_rect_intersect((((((&raw mut (req_roi))) as *mut dsi_rect)) as *const dsi_rect), bounds, out_roi);
    } // label: exit
    (*(out_roi)).x = (((((((*(out_roi)).x) as i32)).wrapping_sub((((*(bounds)).x) as i32)))) as u16);
    if ((((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((3 as i32)) as u32)))) && (((((((*((*(display)).panel)).id_config).build_id) as i32)) >= ((18 as i32)))))) && ((!(((*((*(display)).panel)).mi_cfg).mafr_debug_switch)))) {
        (((*((*(display)).panel)).mi_cfg).last_surface_view_roi).x = (*(out_roi)).x;
        (((*((*(display)).panel)).mi_cfg).last_surface_view_roi).y = (*(out_roi)).y;
        (((*((*(display)).panel)).mi_cfg).last_surface_view_roi).w = (*(out_roi)).w;
        (((*((*(display)).panel)).mi_cfg).last_surface_view_roi).h = (*(out_roi)).h;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: ctrl%d:%d: req (%d,%d,%d,%d) bnd (%d,%d,%d,%d) out (%d,%d,%d,%d)\n\0".as_ptr()) as *const u8), (*(ctrl)).dsi_ctrl_idx, (*((*(ctrl)).ctrl)).cell_index, (((req_roi).x) as i32), (((req_roi).y) as i32), (((req_roi).w) as i32), (((req_roi).h) as i32), (((*(bounds)).x) as i32), (((*(bounds)).y) as i32), (((*(bounds)).w) as i32), (((*(bounds)).h) as i32), (((*(out_roi)).x) as i32), (((*(out_roi)).y) as i32), (((*(out_roi)).w) as i32), (((*(out_roi)).h) as i32));
    return rc;
    0 as i32
}

// source line 9510
unsafe extern "C" fn dsi_display_qsync(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        (*(display)).queue_cmd_waits = ((1 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                if enable {
                    rc = dsi_panel_send_qsync_on_dcs((*(display)).panel, i);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: fail qsync ON cmds rc:%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_exit;
                    }
                } else {
                    rc = dsi_panel_send_qsync_off_dcs((*(display)).panel, i);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: fail qsync OFF cmds rc:%d\n\0".as_ptr()) as *const u8), rc);
                        break '__lbl_exit;
                    }
                }
                dsi_ctrl_setup_avr(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, enable);
            }
        }
    } // label: exit
    (*(display)).queue_cmd_waits = ((0 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_qsync\0".as_ptr()) as *const u8), (9540 as i32), ((-1i128) as i32), ((enable) as i32), ((*((*(display)).panel)).qsync_caps).qsync_min_fps, rc, (3235823343 as u32));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_process_dcs_cmd_bitmask(mut display: *mut core::ffi::c_void, mut params: *mut msm_display_conn_params) -> i32 {
    let mut idx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut last_command: bool = false;
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    '__lbl_exit: {
        rc = (0 as i32);
        last_command = ((0 as i32)) != 0;
        dsi_display = ((display) as *mut dsi_display);
        if (((!(!(params).is_null()))) || ((!(!(dsi_display).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
        {
            idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((((idx) as u64)) < ((64 as u64)))) { break '__kf_loop_1; }
                if ((((*(params)).cmd_bit_mask) & ((((1 as u64)) << ((idx) as u32))))) != 0 {
                    if ((((((fls64((*(params)).cmd_bit_mask)).wrapping_sub((1 as i32)))) as u32)) == (idx)) {
                        last_command = ((1 as i32)) != 0;
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_process_dcs_cmd_bitmask\0".as_ptr()) as *const u8), (9565 as i32), ((-1i128) as i32), idx, ((last_command) as i32), (((*(params)).cmd_bit_mask) >> (((32 as i32)) as u32)), (*(params)).cmd_bit_mask, fls64((*(params)).cmd_bit_mask), (3235823343 as u32));
                    rc = dsi_panel_send_cmd((*(dsi_display)).panel, params, idx, last_command);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: fail cmd idx:%d rc:%d\n\0".as_ptr()) as *const u8), idx, rc);
                        break '__lbl_exit;
                    }
                }
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9585
unsafe extern "C" fn mipi_dsi_dcs_set_arp_on(mut dsi: *mut mipi_dsi_device, mut T2: u16) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut payload: [u8; 2] = { let mut __init: [u8; 2] = core::mem::zeroed();
__init[0] = ((((((T2) as i32)) >> (((8 as i32)) as u32))) as u8);
__init[1] = ((((((T2) as i32)) & ((255 as i32)))) as u8);
__init };
    rc = ((mipi_dsi_dcs_write(dsi, (((97 as i32)) as u8), (((((&raw mut (payload))) as *mut u8)) as *const core::ffi::c_void), (2u64))) as i32);
    if ((rc) < ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to send arp on command, rc =%d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 9603
unsafe extern "C" fn mipi_dsi_dcs_set_arp_off(mut dsi: *mut mipi_dsi_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = ((mipi_dsi_dcs_write(dsi, (((96 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (0 as u64))) as i32);
    if ((rc) < ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to send arp off command, rc =%d\n\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 9614
unsafe extern "C" fn dsi_display_arp(mut display: *mut dsi_display, mut enable: bool, mut arp_t2_in_us: u16) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut dsi: *mut mipi_dsi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
    '__lbl_exit: {
        rc = (0 as i32);
        panel = (*(display)).panel;
        dsi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        dsi = (((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device);
        (*(display)).queue_cmd_waits = ((1 as i32)) != 0;
        if enable {
            rc = mipi_dsi_dcs_set_arp_on(dsi, arp_t2_in_us);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable arp, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_exit;
            }
        } else {
            rc = mipi_dsi_dcs_set_arp_off(dsi);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable arp, rc=%d\n\0".as_ptr()) as *const u8), rc);
                break '__lbl_exit;
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                dsi_ctrl_setup_avr(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl, enable);
            }
        }
    } // label: exit
    (*(display)).queue_cmd_waits = ((0 as i32)) != 0;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_arp\0".as_ptr()) as *const u8), (9646 as i32), ((-1i128) as i32), ((enable) as i32), ((arp_t2_in_us) as i32), (3235823343 as u32));
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 9652
unsafe extern "C" fn dsi_display_set_roi(mut display: *mut dsi_display, mut rois: *mut msm_roi_list) -> i32 {
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut roi_caps: *mut msm_roi_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_roi_caps);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (((((!(!(display).is_null()))) || ((!(!(rois).is_null()))))) || ((!(!((*(display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    cur_mode = (*((*(display)).panel)).cur_mode;
    if (!(!(cur_mode).is_null())) {
        return (0 as i32);
    }
    roi_caps = (((&raw mut (*((*(cur_mode)).priv_info)).roi_caps)) as *mut msm_roi_caps);
    if (!((*(roi_caps)).enabled)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            let mut ctrl: *mut dsi_display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            let mut ctrl_roi: dsi_rect = core::mem::zeroed::<dsi_rect>();
            let mut changed: bool = ((0 as i32)) != 0;
            rc = dsi_display_calc_ctrl_roi(((display) as *const dsi_display), ((ctrl) as *const dsi_display_ctrl), ((rois) as *const msm_roi_list), (((&raw mut (ctrl_roi))) as *mut dsi_rect));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dsi_display_calc_ctrl_roi failed rc %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            if ((((((((!((*(display)).panel).is_null()) && ((((((*((*(display)).panel)).mi_cfg).mafr_enable_flag_) as i32)) != 0))) && (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((3 as i32)) as u32)))))) && (((((((*((*(display)).panel)).id_config).build_id) as i32)) >= ((18 as i32)))))) && (((((*((*(ctrl)).ctrl)).modeupdated) as i32)) != 0)) {
                mi_dsi_panel_update_mafr_status((*(display)).panel, (((&raw mut (ctrl_roi))) as *mut dsi_rect));
            }
            rc = dsi_ctrl_set_roi((*(ctrl)).ctrl, (((&raw mut (ctrl_roi))) as *mut dsi_rect), (((&raw mut (changed))) as *mut bool));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dsi_ctrl_set_roi failed rc %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            if (!(changed)) {
                continue '__kf_loop_1;
            }
            rc = dsi_ctrl_timing_setup((*(ctrl)).ctrl);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dsi_ctrl_setup failed rc %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
            rc = dsi_panel_send_roi_dcs((*(display)).panel, i, (((&raw mut (ctrl_roi))) as *mut dsi_rect));
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dsi_panel_set_roi failed rc %d\n\0".as_ptr()) as *const u8), rc);
                return rc;
            }
        }
    }
    return rc;
}

// source line 9718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_dcs_cmd_tx(mut display: *mut dsi_display, mut cmd: u32) -> i32 {
    let mut panel: *mut dsi_panel = (*(display)).panel;
    if (!(!(panel).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return dsi_panel_dcs_cmd_tx(panel, cmd);
}

// source line 9728
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_pre_kickoff(mut connector: *mut drm_connector, mut display: *mut dsi_display, mut params: *mut msm_display_kickoff_params) -> i32 {
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut rc: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut ctrl__1: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut commit_phy_timing: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                ret = (0 as i32);
                mode = (*((*(display)).panel)).cur_mode;
                if (*(display)).misr_enable {
                    _dsi_display_setup_misr(display);
                }
                if (!((atomic_read((((((&raw mut (*(display)).clkrate_change_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
                dsi_panel_acquire_panel_lock((*(display)).panel);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                        ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))).ctrl;
                        ret = dsi_ctrl_wait_for_cmd_mode_mdp_idle(ctrl);
                        if (ret) != 0 {
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                if ((*((*(mode)).priv_info)).phy_timing_len) != 0 {
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                            commit_phy_timing = ((0 as i32)) != 0;
                            if ((((*(mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0 {
                                commit_phy_timing = ((1 as i32)) != 0;
                            }
                            ctrl__1 = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                            ret = dsi_phy_set_timing_params((*(ctrl__1)).phy, (*((*(mode)).priv_info)).phy_timing_val, (*((*(mode)).priv_info)).phy_timing_len, commit_phy_timing);
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to add DSI PHY timing params\n\0".as_ptr()) as *const u8));
                            }
                        }
                    }
                }
                dsi_display_force_update_dsi_clk(display);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait_failure
            1 => {
                dsi_panel_release_panel_lock((*(display)).panel);
                mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                if (!((ret) != 0)) {
                    rc = dsi_display_set_roi(display, (*(params)).rois);
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 9800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_config_ctrl_for_cont_splash(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_error_out: {
        rc = (0 as i32);
        if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no valid mode set for the display\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))) {
            rc = dsi_display_vid_engine_enable(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to enable DSI video engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                break '__lbl_error_out;
            }
        } else {
            if ((((*(display)).config).panel_mode) == ((((2 as i32)) as u32))) {
                rc = dsi_display_cmd_engine_enable(display);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to enable DSI cmd engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error_out;
                }
            } else {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Invalid configuration\n\0".as_ptr()) as *const u8), (*(display)).name);
                rc = ((22 as i32)).wrapping_neg();
            }
        }
    } // label: error_out
    return rc;
    0 as i32
}

// source line 9837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_pre_commit(mut display: *mut core::ffi::c_void, mut params: *mut msm_display_conn_params) -> i32 {
    let mut enable: bool = false;
    let mut rc: i32 = 0 as i32;
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    '__lbl_error: {
        enable = ((0 as i32)) != 0;
        rc = (0 as i32);
        dsi_display = ((display) as *mut dsi_display);
        if (((!(!(display).is_null()))) || ((!(!(params).is_null())))) {
            { {
}
_printk(((b"\x013Invalid params\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(((*(params)).cmd_bit_mask) != 0))) && (((((*(params)).qsync_update) as i32)) != 0)) {
            enable = ((if (((*(params)).qsync_mode) > ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0;
            if ((!((*(dsi_display)).panel).is_null()) && ((((((*((*(dsi_display)).panel)).vrr_caps).arp_support) as i32)) != 0)) {
                rc = dsi_display_arp(((display) as *mut dsi_display), enable, (*(params)).arp_t2_in_us);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s failed to send arp commands\n\0".as_ptr()) as *const u8), ((b"dsi_display_pre_commit\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            } else {
                rc = dsi_display_qsync(((display) as *mut dsi_display), enable);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: %s failed to send qsync commands\n\0".as_ptr()) as *const u8), ((b"dsi_display_pre_commit\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 9874
unsafe extern "C" fn dsi_display_panel_id_notification(mut display: *mut dsi_display) {
    if (((((*(display)).panel_id) != ((((!((0 as i32)))) as u64)))) && ((((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl)).panel_id_cb).event_cb).is_some())) {
        ((((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl)).panel_id_cb).event_cb).unwrap_unchecked())(((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl)).panel_id_cb).event_usr_ptr, ((*(((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl)).panel_id_cb).event_idx, (0 as u32), (((((((*(display)).panel_id) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32), (((((*(display)).panel_id) & ((((4294967295 as u32)) as u64)))) as u32), (0 as u32), (0 as u32));
    }
}

// source line 9886
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_enable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut trace_buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    '__lbl_error: {
        '__lbl_error_disable_panel: {
            rc = (0 as i32);
            if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no valid mode set for the display\n\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_enable\0".as_ptr()) as *const u8), (9905 as i32), ((-1i128) as i32), (4369 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
            panel = (*(display)).panel;
            mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
            if is_skip_op_required(display) {
                dsi_display_config_ctrl_for_cont_splash(display);
                dsi_display_config_mgr_for_cont_splash(display);
                rc = dsi_display_splash_res_cleanup(display);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Continuous splash res cleanup failed, rc=%d\n\0".as_ptr()) as *const u8), rc);
                    return ((22 as i32)).wrapping_neg();
                }
                (*((*(display)).panel)).panel_initialized = ((1 as i32)) != 0;
                ((*((*(display)).panel)).mi_cfg).panel_state = (1 as i32);
                (*((*(display)).panel)).power_mode = (0 as i32);
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: cont splash enabled, display enable not required\n\0".as_ptr()) as *const u8));
                dsi_display_panel_id_notification(display);
                if (*(mi_cfg)).panel_build_id_read_needed {
                    if ((mi_dsi_display_read_panel_build_id(display)) <= ((0 as i32))) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: [%s] DSI display read panel build id failed\n\0".as_ptr()) as *const u8), (*(display)).name);
                    }
                }
                if ((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((4 as i32)) as u32))) {
                    (*((((&raw mut ((*((*(display)).panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
                    (*((((&raw mut ((*((*(display)).panel)).mi_cfg).o3_dbv_param)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((52 as i32)) as u8);
                    (*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize)) = (1 as i32);
                    mi_dsi_panel_set_dc_mode((*(display)).panel, ((1 as i32)) != 0);
                    (0 as i32);
                    mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(display)).display_type), (((8 as i32)) as u32), (((4u64)) as u32), (((*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) as u64));
                }
                if ((((((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((1 as i32)) as u32)))))) && (((((((*((*(display)).panel)).id_config).build_id) as i32)) < ((32 as i32))))) {
                    rc = mi_dsi_panel_csc_by_temper_comp((*(display)).panel, (0 as i32));
                }
                if ((((*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize))) != 0) && ((((*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize))) != (((*((*(display)).panel)).mi_cfg).real_dbi_state)))) {
                    if ((((((((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((6 as i32)) as u32)))))) || (((mi_get_panel_id_by_dsi_panel((*(display)).panel)) == ((((1 as i32)) as u32)))))) && (((((((*((*(display)).panel)).id_config).build_id) as i32)) >= ((32 as i32))))) {
                        rc = mi_dsi_panel_csc_by_temper_comp((*(display)).panel, (*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)));
                        (0 as i32);
                    }
                    if ((mi_get_panel_id_by_dsi_panel(panel)) == ((((7 as i32)) as u32))) {
                        rc = mi_dsi_panel_csc_by_temper_comp((*(display)).panel, (*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((20 as i32)) as isize)));
                        (0 as i32);
                    }
                }
                return (0 as i32);
            }
            mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            mode = (*((*(display)).panel)).cur_mode;
            if ((((*(mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0 {
                rc = dsi_panel_post_switch((*(display)).panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to switch DSI panel mode, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            } else {
                if (!((*(display)).poms_pending)) {
                    rc = dsi_panel_enable((*(display)).panel);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to enable DSI panel, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                        break '__lbl_error;
                    }
                }
            }
            dsi_display_panel_id_notification(display);
            if (*(mi_cfg)).panel_build_id_read_needed {
                if ((mi_dsi_display_read_panel_build_id(display)) <= ((0 as i32))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: [%s] DSI display read panel build id failed\n\0".as_ptr()) as *const u8), (*(display)).name);
                }
            }
            if ((((((((((*((*(mode)).priv_info)).dsc_enabled) as i32)) != 0) || (((((*((*(mode)).priv_info)).vdc_enabled) as i32)) != 0))) && ((!(((((*(mode)).dsi_mode_flags) & ((((64 as i32)) as u32)))) != 0))))) && ((!(((*((*(display)).panel)).host_config).skip_pps_update)))) {
                rc = dsi_panel_update_pps((*(display)).panel);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel pps cmd update failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error;
                }
            }
            if (((((*((((&raw mut ((*((*(display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((8 as i32)) as isize))) == ((1 as i32)))) && (((((*((*(display)).panel)).mi_cfg).real_dc_state) == ((0 as u32))))) {
                mi_dsi_panel_set_dc_mode((*(display)).panel, ((1 as i32)) != 0);
                (0 as i32);
            }
            if ((((*(mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0 {
                trace_tracing_mark_write((((67 as i32)) as u8), ((get_current()) as *const task_struct), ((b"ddic_mode\0".as_ptr()) as *const u8), ((((*(mode)).mi_timing).ddic_mode) as i32));
                snprintf((((&raw mut (trace_buf))) as *mut u8), (128u64), ((b"dsi_panel_switch:%dx%dx%d@%s@%d:%d\0".as_ptr()) as *const u8), ((*(mode)).timing).h_active, ((*(mode)).timing).v_active, ((*(mode)).timing).refresh_rate, get_ddic_mode_name(((*(mode)).mi_timing).ddic_mode), ((*(mode)).mi_timing).sf_refresh_rate, ((*(mode)).mi_timing).ddic_min_refresh_rate);
                trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
                rc = dsi_panel_switch((*(display)).panel);
                trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to switch DSI panel mode, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                }
                break '__lbl_error;
            }
            if ((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s:enable video timing eng\n\0".as_ptr()) as *const u8), ((b"dsi_display_enable\0".as_ptr()) as *const u8));
                rc = dsi_display_vid_engine_enable(display);
                if (rc) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to enable DSI video engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                    break '__lbl_error_disable_panel;
                }
            } else {
                if ((((*(display)).config).panel_mode) == ((((2 as i32)) as u32))) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s:enable command timing eng\n\0".as_ptr()) as *const u8), ((b"dsi_display_enable\0".as_ptr()) as *const u8));
                    rc = dsi_display_cmd_engine_enable(display);
                    if (rc) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to enable DSI cmd engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
                        break '__lbl_error_disable_panel;
                    }
                } else {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Invalid configuration\n\0".as_ptr()) as *const u8), (*(display)).name);
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_error_disable_panel;
                }
            }
            break '__lbl_error;
        } // label: error_disable_panel
        dsi_panel_disable((*(display)).panel);
    } // label: error
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_enable\0".as_ptr()) as *const u8), (10073 as i32), ((-1i128) as i32), (8738 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 10077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_post_enable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((!(!((*(display)).drm_conn).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((*(display)).panel)).cur_mode).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: no valid mode set for the display\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: %s\0".as_ptr()) as *const u8), ((b"dsi_display_post_enable\0".as_ptr()) as *const u8));
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    if ((((*((*((*(display)).panel)).cur_mode)).dsi_mode_flags) & ((((256 as i32)) as u32)))) != 0 {
        dsi_panel_switch_cmd_mode_in((*(display)).panel);
    } else {
        if ((((*((*((*(display)).panel)).cur_mode)).dsi_mode_flags) & ((((128 as i32)) as u32)))) != 0 {
            dsi_panel_switch_video_mode_in((*(display)).panel);
        } else {
            rc = dsi_panel_post_enable((*(display)).panel);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel post-enable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            }
        }
    }
    if ((((((*(display)).config).panel_mode) == ((((2 as i32)) as u32)))) || ((((((*(display)).config).esync_enabled) as i32)) != 0)) {
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (0 as u32));
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 10127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_pre_disable(mut display: *mut dsi_display) -> i32 {
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            (*((*(ctrl)).ctrl)).idle_pc = ((0 as i32)) != 0;
        }
    }
    if ((((((*(display)).config).panel_mode) == ((((2 as i32)) as u32)))) || ((((((*(display)).config).esync_enabled) as i32)) != 0)) {
        dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((3 as i32)) as u32), (((1 as i32)) as u32));
    }
    if (*(display)).poms_pending {
        if ((((*(display)).config).panel_mode) == ((((2 as i32)) as u32))) {
            dsi_panel_switch_cmd_mode_out((*(display)).panel);
        }
        if ((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))) {
            dsi_panel_switch_video_mode_out((*(display)).panel);
        }
    } else {
        rc = dsi_panel_pre_disable((*(display)).panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel pre-disable failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 10170
unsafe extern "C" fn dsi_display_handle_poms_te(mut work: *mut work_struct) {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut dw: *mut delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut delayed_work);
    let mut dsi: *mut mipi_dsi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut rc: i32 = 0 as i32;
    let mut dsi_ctx: mipi_dsi_multi_context = core::mem::zeroed::<mipi_dsi_multi_context>();
    '__lbl_error: {
        display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        dw = to_delayed_work(work);
        dsi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mipi_dsi_device);
        panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
        rc = (0 as i32);
        display = { {
}
(((((((dw) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1752 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
        if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
            return;
        }
        panel = (*(display)).panel;
        mutex_lock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
        if (!(dsi_panel_initialized(panel))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        dsi = (((&raw mut (*(panel)).mipi_device)) as *mut mipi_dsi_device);
        {
            dsi_ctx = { let mut __init: mipi_dsi_multi_context = core::mem::zeroed();
__init.dsi = dsi;
__init };
            mipi_dsi_dcs_set_tear_off_multi((((&raw mut (dsi_ctx))) as *mut mipi_dsi_multi_context));
            rc = (dsi_ctx).accum_err;
        }
    } // label: error
    mutex_unlock((((&raw mut (*(panel)).panel_lock)) as *mut mutex));
    if ((rc) < ((0 as i32))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to set tear off\n\0".as_ptr()) as *const u8));
    }
}

// source line 10205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_disable(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_disable\0".as_ptr()) as *const u8), (10214 as i32), ((-1i128) as i32), (4369 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    if ((((((*(display)).poms_pending) as i32)) != 0) && (((((*((*(display)).panel)).poms_align_vsync) as i32)) != 0)) {
        cancel_delayed_work_sync((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work));
    }
    rc = dsi_display_wake_up(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] display wake up failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    if ((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))) {
        rc = dsi_display_vid_engine_disable(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to disable DSI vid engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    } else {
        if ((((*(display)).config).panel_mode) == ((((2 as i32)) as u32))) {
            if ((((((*(display)).poms_pending) as i32)) != 0) && (((((*((*(display)).panel)).poms_align_vsync) as i32)) != 0)) {
                {
                    {
                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                        {
                            __init_work((((&raw mut (*((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                            (*((((&raw mut (*((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                            (*((((&raw mut (*((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(dsi_display_handle_poms_te);
                        }
                    }
                    timer_init_key((((&raw mut (*((((&raw mut (*(display)).poms_te_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                }
                queue_delayed_work(system_wq, (((&raw mut (*(display)).poms_te_work)) as *mut delayed_work), msecs_to_jiffies((((100 as i32)) as u32)));
            }
            rc = dsi_display_cmd_engine_disable(display);
            if (rc) != 0 {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s]failed to disable DSI cmd engine, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
            }
        } else {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] Invalid configuration\n\0".as_ptr()) as *const u8), (*(display)).name);
            rc = ((22 as i32)).wrapping_neg();
        }
    }
    if (((!((*(display)).poms_pending))) && ((!(is_skip_op_required(display))))) {
        rc = dsi_panel_disable((*(display)).panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI panel, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    if is_skip_op_required(display) {
        (*((*(display)).panel)).panel_initialized = ((0 as i32)) != 0;
        (*((*(display)).panel)).power_mode = (5 as i32);
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_disable\0".as_ptr()) as *const u8), (10267 as i32), ((-1i128) as i32), (8738 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    return rc;
}

// source line 10271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_update_pps(mut pps_cmd: *mut u8, mut disp: *mut core::ffi::c_void) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if ((((pps_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((disp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid parameter\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    display = ((disp) as *mut dsi_display);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    memcpy((((((&raw mut (*((*(display)).panel)).dce_pps_cmd)) as *mut u8)) as *mut core::ffi::c_void), ((pps_cmd) as *const core::ffi::c_void), (((135 as i32)) as u64));
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 10288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_update_dyn_bit_clk(mut display: *mut dsi_display, mut mode: *mut dsi_display_mode) -> i32 {
    let mut dyn_clk_caps: *mut dsi_dyn_clk_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_dyn_clk_caps);
    let mut host_cfg: *mut dsi_host_common_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_host_common_cfg);
    let mut bpp: i32 = 0 as i32;
    let mut lanes: i32 = (0 as i32);
    if (((!(!(display).is_null()))) || ((!(!(mode).is_null())))) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    dyn_clk_caps = (((&raw mut (*((*(display)).panel)).dyn_clk_caps)) as *mut dsi_dyn_clk_caps);
    if (!((*(dyn_clk_caps)).dyn_clk_support)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dynamic bit clock support not enabled\n\0".as_ptr()) as *const u8));
        return (0 as i32);
    } else {
        if (!((*(display)).dyn_bit_clk_pending)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dynamic bit clock rate not updated\n\0".as_ptr()) as *const u8));
            return (0 as i32);
        } else {
            if (!(((*(display)).dyn_bit_clk) != 0)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dynamic bit clock rate cleared\n\0".as_ptr()) as *const u8));
                return (0 as i32);
            } else {
                if (((((*(display)).dyn_bit_clk) as u64)) < ((*((*(mode)).priv_info)).min_dsi_clk_hz)) {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: dynamic bit clock rate %u smaller than minimum value:%llu\n\0".as_ptr()) as *const u8), (*(display)).dyn_bit_clk, (*((*(mode)).priv_info)).min_dsi_clk_hz);
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    ((*(mode)).timing).clk_rate_hz = (((*(display)).dyn_bit_clk) as u64);
    (*((*(mode)).priv_info)).clk_rate_hz = (((*(display)).dyn_bit_clk) as u64);
    host_cfg = (((&raw mut (*((*(display)).panel)).host_config)) as *mut dsi_host_common_cfg);
    bpp = dsi_pixel_format_to_bpp((*(host_cfg)).dst_format);
    if ((((*(host_cfg)).data_lanes) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(host_cfg)).data_lanes) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(host_cfg)).data_lanes) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    if ((((*(host_cfg)).data_lanes) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = lanes; let __nv = (__old).wrapping_add(1); lanes = __nv; __old };
    }
    dsi_display_adjust_mode_timing(display, mode, lanes, bpp);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_update_dyn_bit_clk\0".as_ptr()) as *const u8), (10334 as i32), ((-1i128) as i32), (*(display)).dyn_bit_clk, (*((*(mode)).priv_info)).min_dsi_clk_hz, (*(mode)).pixel_clk_khz, (3235823343 as u32));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: dynamic bit clk:%u, min dsi clk:%llu, lanes:%d, bpp:%d, pck:%d Khz\n\0".as_ptr()) as *const u8), (*(display)).dyn_bit_clk, (*((*(mode)).priv_info)).min_dsi_clk_hz, lanes, bpp, (*(mode)).pixel_clk_khz);
    return (0 as i32);
}

// source line 10342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_dump_clks_state(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid display argument\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(display)).clk_mngr).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid clk manager\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(!((*(display)).dsi_clk_handle).is_null()))) || ((!(!((*(display)).mdp_clk_handle).is_null())))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid clk handles\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        rc = dsi_display_dump_clk_handle_state((*(display)).dsi_clk_handle);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to dump dsi clock state\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        rc = dsi_display_dump_clk_handle_state((*(display)).mdp_clk_handle);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to dump mdp clock state\n\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 10380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_unprepare(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_unprepare\0".as_ptr()) as *const u8), (10389 as i32), ((-1i128) as i32), (4369 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    rc = dsi_display_wake_up(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] display wake up failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    if (((!((*(display)).poms_pending))) && ((!(is_skip_op_required(display))))) {
        rc = dsi_panel_unprepare((*(display)).panel);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    rc = dsi_display_ctrl_host_disable(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI host, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    if (((((((*((*(display)).panel)).esync_caps).esync_support) as i32)) != 0) && (((((*(display)).config).panel_mode) == ((((1 as i32)) as u32))))) {
        rc = dsi_display_clk_ctrl((*(display)).mdp_clk_handle, (((4 as i32)) as u32), (0 as u32));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable esync clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((2 as i32)) as u32), (0 as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable Link clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    rc = dsi_display_ctrl_deinit(display);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to deinit controller, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    if (!((*((*(display)).panel)).ulps_suspend_enabled)) {
        rc = dsi_display_mgr_phy_disable(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI PHY, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    rc = dsi_display_clk_ctrl((*(display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to disable DSI clocks, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
    }
    dsi_display_ctrl_isr_configure(display, ((0 as i32)) != 0);
    if (((!((*(display)).poms_pending))) && ((!(is_skip_op_required(display))))) {
        rc = dsi_display_mgr_panel_post_unprepare(display);
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] panel post-unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), (*(display)).name, rc);
        }
    }
    (*(display)).hw_ownership = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_display_unregister_error_handler(display);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_unprepare\0".as_ptr()) as *const u8), (10457 as i32), ((-1i128) as i32), (8738 as i32), (((*(display)).is_master) as i32), (3235823343 as u32));
    return rc;
}

// source line 10461
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn dsi_display_register() {
    mi_disp_feature_init();
    dsi_phy_drv_register();
    dsi_ctrl_drv_register();
    dsi_display_parse_boot_display_selection();
    __platform_driver_register((((&raw mut (dsi_display_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 10474
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn dsi_display_unregister() {
    platform_driver_unregister((((&raw mut (dsi_display_driver))) as *mut platform_driver));
    dsi_ctrl_drv_unregister();
    dsi_phy_drv_unregister();
    mi_disp_feature_deinit();
}

