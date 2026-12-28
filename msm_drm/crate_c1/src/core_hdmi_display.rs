// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_display
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_display.c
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
    pub static mut g_hdmi_display: [*mut hdmi_display; 8] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display); 8];
    pub static hdmi_display_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(hdmi_display_bind);
__init.unbind = Some(hdmi_display_unbind);
__init } };
    pub static hdmi_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 104u8;
__init[0].compatible[6] = 100u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 105u8;
__init[0].compatible[9] = 45u8;
__init[0].compatible[10] = 100u8;
__init[0].compatible[11] = 105u8;
__init[0].compatible[12] = 115u8;
__init[0].compatible[13] = 112u8;
__init[0].compatible[14] = 108u8;
__init[0].compatible[15] = 97u8;
__init[0].compatible[16] = 121u8;
__init } };
    pub static hdmi_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.prepare = Some(hdmi_pm_prepare);
__init.complete = Some(hdmi_pm_complete);
__init } };
    pub static mut hdmi_display_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(hdmi_display_probe);
__init.remove = Some(hdmi_display_remove);
__init.driver.name = ((b"msm-hdmi-display\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (hdmi_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.driver.pm = (((&raw const (hdmi_pm_ops))) as *const dev_pm_ops);
__init } };
}
use __globals::g_hdmi_display;
use __globals::hdmi_display_comp_ops;
use __globals::hdmi_dt_match;
use __globals::hdmi_pm_ops;
use __globals::hdmi_display_driver;

// source line 55
#[inline(always)]
unsafe extern "C" fn HDMI_HPD_CTRL_TIMEOUT(mut val: u32) -> u32 {
    return ((val) & ((((8191 as i32)) as u32)));
}

// source line 82
unsafe extern "C" fn hdmi_display_state_name(mut state: u32) -> *mut u8 {
    static mut buf: [u8; 1024] = [0 as u8; 1024];
    let mut len: u32 = (0 as u32);
    memset((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((1024 as i32)) as u64));
    if (((state) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONFIGURED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((2 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"INITIALIZED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((4 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"READY\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((8 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONNECTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((16 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"CONNECT_NOTIFIED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((32 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"DISCONNECT_NOTIFIED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((64 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"ENABLED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((128 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"SUSPENDED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((256 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"ABORTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((512 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"HDCP_ABORTED\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((1024 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"SRC_PWRDN\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (((state) & ((((2048 as i32)) as u32)))) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((1024u64)).wrapping_sub(((len) as u64))), ((b"|%s|\0".as_ptr()) as *const u8), ((b"TUI_ACTIVE\0".as_ptr()) as *mut u8))) as u32)); len = __nv; __nv };
    }
    if (!((strlen((((((&raw mut (buf))) as *mut u8)) as *const u8))) != 0)) {
        return ((b"DISCONNECTED\0".as_ptr()) as *mut u8);
    }
    return (((&raw mut (buf))) as *mut u8);
}

// source line 213
unsafe extern "C" fn hdmi_phy_reset(mut hdmi: *mut hdmi_display_private) {
    let mut val: u32 = readl_relaxed((((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((val) & ((((8 as i32)) as u32)))) != 0 {
        writel_relaxed(((val) & ((((!((4 as i32)))) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((val) | ((((4 as i32)) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((val) & ((((2 as i32)) as u32)))) != 0 {
        writel_relaxed(((val) & ((((!((1 as i32)))) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((val) | ((((1 as i32)) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    msleep((((100 as i32)) as u32));
    if (((val) & ((((8 as i32)) as u32)))) != 0 {
        writel_relaxed(((val) | ((((4 as i32)) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((val) & ((((!((4 as i32)))) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
    if (((val) & ((((2 as i32)) as u32)))) != 0 {
        writel_relaxed(((val) | ((((1 as i32)) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    } else {
        writel_relaxed(((val) & ((((!((1 as i32)))) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((724 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    }
}

// source line 262
unsafe extern "C" fn hdmi_set_mode(mut hdmi: *mut hdmi_display_private, mut power_on: bool) {
    let mut ctrl: u32 = (0 as u32);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if power_on {
        { let __old = ctrl; let __nv = (__old | ((((1 as i32)) as u32))); ctrl = __nv; __nv };
        if (!((*(hdmi)).hdmi_mode)) {
            { let __old = ctrl; let __nv = (__old | ((((2 as i32)) as u32))); ctrl = __nv; __nv };
            writel_relaxed(ctrl, (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
            { let __old = ctrl; let __nv = (__old & ((((!((2 as i32)))) as u32))); ctrl = __nv; __nv };
        } else {
            { let __old = ctrl; let __nv = (__old | ((((2 as i32)) as u32))); ctrl = __nv; __nv };
        }
    } else {
        ctrl = (((2 as i32)) as u32);
    }
    writel_relaxed(ctrl, (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock), flags);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]HDMI Core: %s, HDMI_CTRL=0x%08x\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (((power_on) as i32)) != 0 { ((b"Enable\0".as_ptr()) as *mut u8) } else { ((b"Disable\0".as_ptr()) as *mut u8) }), ctrl);
        } else {
            (0 as i32);
        }
    }
}

// source line 287
unsafe extern "C" fn hdmi_hpd_enable(mut hdmi: *mut hdmi_display_private) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut hpd_ctrl: u32 = 0 as u32;
    (((*((*(hdmi)).power)).init).unwrap_unchecked())((*(hdmi)).power);
    hdmi_set_mode(hdmi, ((0 as i32)) != 0);
    hdmi_phy_reset(hdmi);
    hdmi_set_mode(hdmi, ((1 as i32)) != 0);
    writel_relaxed((((65555 as i32)) as u32), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((520 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((6 as i32)) as u32), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    hpd_ctrl = readl_relaxed((((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((600 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    { let __old = hpd_ctrl; let __nv = (__old | (HDMI_HPD_CTRL_TIMEOUT((((2500 as i32)) as u32)))); hpd_ctrl = __nv; __nv };
    writel_relaxed((((((!((268435456 as i32)))) as u32)) & (hpd_ctrl)), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((600 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed((((((268435456 as i32)) as u32)) | (hpd_ctrl)), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((600 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock), flags);
    {
        { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add HDMI_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_hpd_enable\0".as_ptr()) as *const u8), (319 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 324
unsafe extern "C" fn hdmi_hpd_disable(mut hdmi: *mut hdmi_display_private) {
    {
        { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_CONFIGURED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_hpd_disable\0".as_ptr()) as *const u8), (327 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
    }
    writel_relaxed((0 as u32), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    hdmi_set_mode(hdmi, ((0 as i32)) != 0);
    (((*((*(hdmi)).power)).deinit).unwrap_unchecked())((*(hdmi)).power);
}

// source line 337
unsafe extern "C" fn hdmi_display_isr(mut hdmi: *mut hdmi_display_private) {
    let mut hpd_int_status: u32 = 0 as u32;
    let mut hpd_int_ctrl: u32 = 0 as u32;
    hpd_int_status = readl_relaxed((((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((592 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    hpd_int_ctrl = readl_relaxed((((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    if (((((hpd_int_ctrl) & ((((4 as i32)) as u32)))) != 0) && ((((hpd_int_status) & ((((1 as i32)) as u32)))) != 0)) {
        ((*(hdmi)).hdmi_display).connected = (!((!((((hpd_int_status) & ((((2 as i32)) as u32)))) != 0))));
        writel_relaxed((((1 as i32)) as u32), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]status=%04x, ctrl=%04x\0".as_ptr()) as *const u8), (*(get_current())).pid, hpd_int_status, hpd_int_ctrl);
            } else {
                (0 as i32);
            }
        }
        hpd_int_ctrl = (((4 as i32)) as u32);
        if (!(((*(hdmi)).hdmi_display).connected)) {
            { let __old = hpd_int_ctrl; let __nv = (__old | ((((2 as i32)) as u32))); hpd_int_ctrl = __nv; __nv };
        }
        writel_relaxed(hpd_int_ctrl, (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((596 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        queue_work((*(hdmi)).wq, (((&raw mut (*(hdmi)).hpd_work)) as *mut work_struct));
    }
}

// source line 366
unsafe extern "C" fn hdmi_init_sub_modules(mut hdmi: *mut hdmi_display_private) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut parser: *mut hdmi_parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_parser);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut debug_in: hdmi_debug_in = core::mem::zeroed::<hdmi_debug_in>();
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        '__lbl_error_parser: {
            '__lbl_error_ddc: {
                '__lbl_error_power: {
                    '__lbl_error_panel: {
                        '__lbl_error_edid: {
                            '__lbl_error_phy: {
                                '__lbl_error_debug: {
                                    '__lbl_error_audio: {
                                        rc = (0 as i32);
                                        dev = (((&raw mut (*((*(hdmi)).pdev)).dev)) as *mut device);
                                        debug_in = { let mut __init: hdmi_debug_in = core::mem::zeroed();
__init.dev = dev;
__init };
                                        {
                                            __mutex_init((((&raw mut (*(hdmi)).session_lock)) as *mut mutex), ((b"&hdmi->session_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(hdmi)).accounting_lock)) as *mut mutex), ((b"&hdmi->accounting_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                        }
                                        connector = ((*(hdmi)).hdmi_display).base_connector;
                                        dev = (((&raw mut (*((*(hdmi)).pdev)).dev)) as *mut device);
                                        (*(hdmi)).parser = hdmi_parser_get((*(hdmi)).pdev);
                                        if __kforge_is_err((((*(hdmi)).parser) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).parser) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to initialize parser, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            (*(hdmi)).parser = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_parser);
                                            break '__lbl_error;
                                        }
                                        parser = (*(hdmi)).parser;
                                        rc = (((*(parser)).parse).unwrap_unchecked())(parser);
                                        if (rc) != 0 {
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]device tree parsing failed\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                            break '__lbl_error_parser;
                                        }
                                        (*(hdmi)).io_data = (((*(parser)).get_io).unwrap_unchecked())(parser, ((b"hdmi_ctrl\0".as_ptr()) as *mut u8));
                                        if (!(!((*(hdmi)).io_data).is_null())) {
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]get io for hdmi_ctrl init failed\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                            rc = ((22 as i32)).wrapping_neg();
                                            break '__lbl_error_parser;
                                        }
                                        (*(hdmi)).ddc = hdmi_ddc_get(dev, parser);
                                        if __kforge_is_err((((*(hdmi)).ddc) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).ddc) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]ddc get failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            break '__lbl_error_ddc;
                                        }
                                        (*(hdmi)).pll = hdmi_pll_get((*(hdmi)).pdev, parser);
                                        if __kforge_is_err((((*(hdmi)).pll) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).pll) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll get failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            break '__lbl_error_ddc;
                                        }
                                        (*(hdmi)).power = hdmi_power_get(parser, (*(hdmi)).pll);
                                        if __kforge_is_err((((*(hdmi)).power) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).power) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]power get failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            break '__lbl_error_power;
                                        }
                                        rc = (((*((*(hdmi)).power)).power_client_init).unwrap_unchecked())((*(hdmi)).power, (((&raw mut (*((*(hdmi)).r#priv)).phandle)) as *mut sde_power_handle), ((*(hdmi)).hdmi_display).drm_dev);
                                        if (rc) != 0 {
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Power client create failed\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                            break '__lbl_error_power;
                                        }
                                        (*(hdmi)).panel = hdmi_panel_get(dev, connector, (*(hdmi)).parser);
                                        if __kforge_is_err((((*(hdmi)).panel) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).panel) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to initialize panel, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            (*(hdmi)).panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
                                            break '__lbl_error_panel;
                                        }
                                        (*((*(hdmi)).panel)).edid_ctrl = sde_edid_init();
                                        if (!(!((*((*(hdmi)).panel)).edid_ctrl).is_null())) {
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]sde edid init failed\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                                            rc = ((12 as i32)).wrapping_neg();
                                            break '__lbl_error_edid;
                                        }
                                        (*(hdmi)).phy = hdmi_phy_get((*(hdmi)).pdev, (*(hdmi)).parser);
                                        if __kforge_is_err((((*(hdmi)).phy) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).phy) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to initialize phy, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            (*(hdmi)).phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_phy);
                                            break '__lbl_error_phy;
                                        }
                                        (debug_in).panel = (*(hdmi)).panel;
                                        (debug_in).connector = connector;
                                        (debug_in).parser = (*(hdmi)).parser;
                                        (debug_in).pll = (*(hdmi)).pll;
                                        (debug_in).display = (((&raw mut (*(hdmi)).hdmi_display)) as *mut hdmi_display);
                                        (*(hdmi)).debug = hdmi_debug_get((((&raw mut (debug_in))) as *mut hdmi_debug_in));
                                        if __kforge_is_err((((*(hdmi)).debug) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).debug) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to initialize debug, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            (*(hdmi)).debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug);
                                            break '__lbl_error_debug;
                                        }
                                        hdmi_hpd_enable(hdmi);
                                        enable_irq((((*(hdmi)).irq) as u32));
                                        (*(hdmi)).audio = hdmi_audio_get((*(hdmi)).pdev, (*(hdmi)).panel, (*(hdmi)).parser);
                                        if __kforge_is_err((((*(hdmi)).audio) as *const core::ffi::c_void)) {
                                            rc = ((__kforge_ptr_err((((*(hdmi)).audio) as *const core::ffi::c_void))) as i32);
                                            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to initialize audio, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_init_sub_modules\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                                            (*(hdmi)).audio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_audio);
                                            break '__lbl_error_audio;
                                        }
                                        (*((*(hdmi)).audio)).display = (((&raw mut (*(hdmi)).hdmi_display)) as *mut hdmi_display);
                                        return (0 as i32);
                                    } // label: error_audio
                                    hdmi_audio_put((*(hdmi)).audio);
                                } // label: error_debug
                                hdmi_debug_put((*(hdmi)).debug);
                            } // label: error_phy
                            hdmi_phy_put((*(hdmi)).phy);
                        } // label: error_edid
                        sde_edid_deinit((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
                    } // label: error_panel
                    hdmi_panel_put((*(hdmi)).panel);
                } // label: error_power
                hdmi_power_put((*(hdmi)).power);
            } // label: error_ddc
            hdmi_ddc_put((*(hdmi)).ddc);
        } // label: error_parser
        hdmi_parser_put(parser);
    } // label: error
    return rc;
    0 as i32
}

// source line 514
unsafe extern "C" fn hdmi_display_deinit_sub_modules(mut hdmi: *mut hdmi_display_private) {
    disable_irq((((*(hdmi)).irq) as u32));
    hdmi_hpd_disable(hdmi);
    hdmi_audio_put((*(hdmi)).audio);
    hdmi_debug_put((*(hdmi)).debug);
    hdmi_phy_put((*(hdmi)).phy);
    sde_edid_deinit((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
    hdmi_panel_put((*(hdmi)).panel);
    hdmi_power_put((*(hdmi)).power);
    hdmi_ddc_put((*(hdmi)).ddc);
    hdmi_parser_put((*(hdmi)).parser);
    mutex_destroy((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
}

// source line 530
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_display_get_num_of_displays(mut dev: *mut drm_device) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            if (((!(!(dev).is_null()))) || ((((*((*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((i) as isize)))).drm_dev) == (dev)))) {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return j;
}

// source line 545
unsafe extern "C" fn hdmi_display_post_init(mut hdmi_display: *mut hdmi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(hdmi_display).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_post_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        if IS_ERR_OR_NULL(((hdmi) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_display_post_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = hdmi_init_sub_modules(hdmi);
        if (rc) != 0 {
            break '__lbl_end;
        }
        (*(hdmi_display)).post_init = (Option::<unsafe extern "C" fn(*mut hdmi_display) -> i32>::None);
    } // label: end
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (if (rc) != 0 { ((b"failed\0".as_ptr()) as *mut u8) } else { ((b"success\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return rc;
    0 as i32
}

// source line 574
unsafe extern "C" fn hdmi_read_edid_retry(mut hdmi: *mut hdmi_display_private, mut connector: *mut drm_connector) -> i32 {
    let mut edid_read_retry: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if ((!((*((*(hdmi)).panel)).edid_ctrl).is_null()) && ((!(!((*((*((*(hdmi)).panel)).edid_ctrl)).edid).is_null())))) {
        sde_free_edid((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((!((*((*(hdmi)).panel)).edid_ctrl).is_null()) && ((!(!((*((*((*(hdmi)).panel)).edid_ctrl)).edid).is_null())))) {
                sde_free_edid((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
            }
            sde_get_edid(connector, (*((*(hdmi)).ddc)).i2c, (((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
            if (((!(!((*((*(hdmi)).panel)).edid_ctrl).is_null()))) || ((!(!((*((*((*(hdmi)).panel)).edid_ctrl)).edid).is_null())))) {
                { let __old = edid_read_retry; let __nv = (__old).wrapping_add(1); edid_read_retry = __nv; __old };
                if ((edid_read_retry) < ((5 as i32))) {
                    usleep_range((((15000 as i32)) as u64), (((20000 as i32)) as u64));
                }
            }
        }
        if !(((((!((*((*(hdmi)).panel)).edid_ctrl).is_null()) && ((!(!((*((*((*(hdmi)).panel)).edid_ctrl)).edid).is_null()))))) && (((edid_read_retry) < ((5 as i32)))))) { break '__kf_loop_1; }
    }
    if (((!(!((*((*(hdmi)).panel)).edid_ctrl).is_null()))) || ((!(!((*((*((*(hdmi)).panel)).edid_ctrl)).edid).is_null())))) {
        { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]EDID read failed, Continuing without EDID.\0".as_ptr()) as *const u8), ((b"hdmi_read_edid_retry\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        if !((*((*(hdmi)).panel)).edid_ctrl).is_null() {
            sde_free_edid((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
        }
        return ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 619
unsafe extern "C" fn hdmi_display_hotplug_work(mut work: *mut work_struct) {
    let mut hdmi: *mut hdmi_display_private = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((440 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut hdmi_ctrl: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((!(!(hdmi).is_null()))) || ((!(!((*(hdmi)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid param\n\0".as_ptr()) as *const u8), ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    connector = ((*(hdmi)).hdmi_display).base_connector;
    if ((*(hdmi)).hdmi_display).connected {
        hdmi_ctrl = readl_relaxed((((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        writel_relaxed(((hdmi_ctrl) | ((((1 as i32)) as u32))), (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        rc = hdmi_read_edid_retry(hdmi, connector);
        writel_relaxed(hdmi_ctrl, (((((((*((*(hdmi)).io_data)).io).base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        if (!((rc) != 0)) {
            (*(hdmi)).hdmi_mode = sde_detect_hdmi_monitor((((*((*(hdmi)).panel)).edid_ctrl) as *mut core::ffi::c_void));
        } else {
            (*(hdmi)).hdmi_mode = ((0 as i32)) != 0;
        }
        rc = (((*((*(hdmi)).audio)).on).unwrap_unchecked())((*(hdmi)).audio);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI audio On failed status %d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add HDMI_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (656 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((0 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_DISCONNECTED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (657 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
    } else {
        sde_free_edid((((((&raw mut (*((*(hdmi)).panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
        rc = (((*((*(hdmi)).audio)).off).unwrap_unchecked())((*(hdmi)).audio, ((0 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI audio Off failed status %d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((0 as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add HDMI_STATE_DISCONNECTED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (667 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((8 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_CONNECTED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_hotplug_work\0".as_ptr()) as *const u8), (668 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
    }
    drm_helper_hpd_irq_event((*(connector)).dev);
}

// source line 675
unsafe extern "C" fn hdmi_display_create_workqueue(mut hdmi: *mut hdmi_display_private) -> i32 {
    (*(hdmi)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"drm_hdmi\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"drm_hdmi\0".as_ptr()) as *mut u8));
}
_res } };
    if IS_ERR_OR_NULL((((*(hdmi)).wq) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Error creating wq\n\0".as_ptr()) as *const u8), ((b"hdmi_display_create_workqueue\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((1 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(hdmi)).hpd_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(hdmi)).hpd_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(hdmi)).hpd_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(hdmi)).hpd_work)) as *mut work_struct))).func = Some(hdmi_display_hotplug_work);
        }
    }
    return (0 as i32);
}

// source line 687
unsafe extern "C" fn hdmi_display_irq(mut irq: i32, mut dev_id: *mut core::ffi::c_void) -> u32 {
    let mut hdmi: *mut hdmi_display_private = ((dev_id) as *mut hdmi_display_private);
    if (!(!(hdmi).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"hdmi_display_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as u32);
    }
    hdmi_display_isr(hdmi);
    (((*((*(hdmi)).ddc)).scrambling_isr).unwrap_unchecked())((((*(hdmi)).ddc) as *mut core::ffi::c_void));
    (((*((*(hdmi)).ddc)).isr).unwrap_unchecked())((*((*(hdmi)).ddc)).i2c);
    return (((1 as i32)) as u32);
}

// source line 712
unsafe extern "C" fn hdmi_display_enable(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut r#type: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        r#type = (((5 as i32)) as u32);
        if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        hdmi_panel = ((panel) as *mut hdmi_panel);
        if (!(!((*(hdmi_panel)).connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (733 as i32), (8 as i32), (4369 as i32), (*(hdmi)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
        if (!(((((*(hdmi)).state) & ((((4 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[host not ready]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (741 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if ((((*(hdmi)).state) & ((((256 as i32)) as u32)))) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted, but continue on]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (754 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
        if ((*((*(hdmi)).pll)).prepare).is_some() {
            rc = (((*((*(hdmi)).pll)).prepare).unwrap_unchecked())((*(hdmi)).pll);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI pll prepare failed\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_end;
            }
        }
        rc = (((*((*(hdmi)).power)).clk_enable).unwrap_unchecked())((*(hdmi)).power, r#type, ((1 as i32)) != 0);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Unabled to start link clocks, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_end;
        }
        rc = (((*((*(hdmi)).phy)).enable).unwrap_unchecked())((*(hdmi)).phy);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]phy enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_end;
        }
        rc = (((*(hdmi_panel)).enable).unwrap_unchecked())(hdmi_panel);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]panel enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add HDMI_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (781 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_enable\0".as_ptr()) as *const u8), (784 as i32), (8 as i32), (8738 as i32), (*(hdmi)).state, rc, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 788
unsafe extern "C" fn hdmi_display_post_enable(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    '__lbl_end: {
        if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        hdmi_panel = ((panel) as *mut hdmi_panel);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (803 as i32), (8 as i32), (4369 as i32), (*(hdmi)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
        if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (811 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if ((((*(hdmi)).state) & ((((256 as i32)) as u32)))) != 0 {
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[aborted]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (821 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]display post enable complete. state: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(hdmi)).state);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_post_enable\0".as_ptr()) as *const u8), (828 as i32), (8 as i32), (8738 as i32), (*(hdmi)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 833
unsafe extern "C" fn hdmi_display_pre_disable(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        hdmi_panel = ((panel) as *mut hdmi_panel);
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (850 as i32), (8 as i32), (4369 as i32), (*(hdmi)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
        if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (854 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        rc = (((*((*(hdmi)).phy)).pre_disable).unwrap_unchecked())((*(hdmi)).phy);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]phy pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_end;
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_pre_disable\0".as_ptr()) as *const u8), (866 as i32), (8 as i32), (8738 as i32), (*(hdmi)).state, (3235823343 as u32));
    return rc;
    0 as i32
}

// source line 871
unsafe extern "C" fn hdmi_display_disable(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    '__lbl_end: {
        hdmi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
        hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
        if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((22 as i32)).wrapping_neg();
        }
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        hdmi_panel = ((panel) as *mut hdmi_panel);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (885 as i32), (8 as i32), (4369 as i32), (*(hdmi)).state, (3235823343 as u32));
        mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
        if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (889 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        if (!(((((*(hdmi)).state) & ((((4 as i32)) as u32)))) != 0)) {
            {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not ready]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (894 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
            break '__lbl_end;
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((512 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_HDCP_ABORTED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (898 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (899 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_disable\0".as_ptr()) as *const u8), (903 as i32), (8 as i32), (8738 as i32), (*(hdmi)).state, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 907
unsafe extern "C" fn hdmi_display_get_display_type(mut hdmi_display: *mut hdmi_display, mut display_type: *mut *const u8) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    if (((!(!(hdmi_display).is_null()))) || ((!(!(display_type).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_get_display_type\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    if !((*(hdmi)).parser).is_null() {
        (*(display_type)) = (*((*(hdmi)).parser)).display_type;
    }
    return (0 as i32);
}

// source line 926
unsafe extern "C" fn hdmi_display_get_modes(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut ret: i32 = (0 as i32);
    if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_display_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as i32);
    }
    hdmi_panel = ((panel) as *mut hdmi_panel);
    if (!(!((*(hdmi_panel)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_display_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as i32);
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    ret = (((*(hdmi_panel)).get_modes).unwrap_unchecked())(hdmi_panel, (*(hdmi_panel)).connector);
    (*(hdmi_display)).max_pclk_khz = (*((*(hdmi)).parser)).max_pclk_khz;
    return ret;
}

// source line 955
unsafe extern "C" fn hdmi_set_clock_rate(mut hdmi: *mut hdmi_display_private, mut name: *mut u8, mut clk_type: u32, mut rate: u32) {
    let mut num: u32 = ((*((((&raw mut (*((*(hdmi)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((clk_type) as isize))).num_clk;
    let mut cfg: *mut dss_clk = ((*((((&raw mut (*((*(hdmi)).parser)).mp)) as *mut dss_module_power)).wrapping_offset((clk_type) as isize))).clk_config;
    { let __old = rate; let __nv = __old.wrapping_mul((((*((*(hdmi)).pll)).clk_factor) as u32)); rate = __nv; __nv };
    '__kf_loop_1: while (((num) != 0) && ((strcmp((((((&raw mut (*(cfg)).clk_name)) as *mut u8)) as *const u8), ((name) as *const u8))) != 0)) {
        { let __old = num; let __nv = (__old).wrapping_sub(1); num = __nv; __old };
        { let __old = cfg; let __nv = (__old).wrapping_offset(1); cfg = __nv; __old };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]setting rate=%d on clk=%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate, name);
        } else {
            (0 as i32);
        }
    }
    if (num) != 0 {
        (*(cfg)).rate = ((rate) as u64);
    } else {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s clk couldn't be set with rate %d\n\0".as_ptr()) as *const u8), ((b"hdmi_set_clock_rate\0".as_ptr()) as *const u8), (*(get_current())).pid, name, rate) };
    }
}

// source line 977
unsafe extern "C" fn hdmi_display_config_pclk(mut hdmi: *mut hdmi_display_private, mut rate: u32, mut bpp: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut r#type: u32 = (((5 as i32)) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]rate=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rate);
        } else {
            (0 as i32);
        }
    }
    rc = (((*((*(hdmi)).power)).set_pixel_clk_parent).unwrap_unchecked())((*(hdmi)).power);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]set parent failed for pixel clk, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_config_pclk\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    hdmi_set_clock_rate(hdmi, ((b"pixel_clk_rcg\0".as_ptr()) as *mut u8), r#type, rate);
    hdmi_set_clock_rate(hdmi, ((b"pixel_clk\0".as_ptr()) as *mut u8), r#type, rate);
    hdmi_set_clock_rate(hdmi, ((b"pixel_iface_clk\0".as_ptr()) as *mut u8), r#type, { let __a: u32 = rate; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    hdmi_set_clock_rate(hdmi, ((b"pixel_iface_clk_rcg\0".as_ptr()) as *mut u8), r#type, { let __a: u32 = rate; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
    if ((*((*(hdmi)).pll)).config).is_some() {
        rc = (((*((*(hdmi)).pll)).config).unwrap_unchecked())((*(hdmi)).pll, rate, bpp);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]HDMI pll cfg failed\n\0".as_ptr()) as *const u8), ((b"hdmi_display_config_pclk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return rc;
        }
    }
    return rc;
}

// source line 1010
unsafe extern "C" fn hdmi_display_disable_pclk(mut hdmi: *mut hdmi_display_private) {
    let mut rc: i32 = (0 as i32);
    (((*((*(hdmi)).power)).clk_enable).unwrap_unchecked())((*(hdmi)).power, (((5 as i32)) as u32), ((0 as i32)) != 0);
    if ((*((*(hdmi)).pll)).unprepare).is_some() {
        rc = (((*((*(hdmi)).pll)).unprepare).unwrap_unchecked())((*(hdmi)).pll);
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pll unprepare failed\n\0".as_ptr()) as *const u8), ((b"hdmi_display_disable_pclk\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    }
}

// source line 1022
unsafe extern "C" fn hdmi_display_prepare(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut rc: i32 = 0 as i32;
    let mut rate: u32 = 0 as u32;
    let mut bpp: u32 = 0 as u32;
    if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi_panel = ((panel) as *mut hdmi_panel);
    if (!(!((*(hdmi_panel)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    rate = ((*(hdmi_panel)).pinfo).pixel_clk_khz;
    bpp = ((*(hdmi_panel)).pinfo).bpp;
    rc = (((*((*(hdmi)).phy)).config).unwrap_unchecked())((*(hdmi)).phy, rate);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]phy pre enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    rc = hdmi_display_config_pclk(hdmi, rate, bpp);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pclk enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    (*(hdmi_display)).pixclk = ((rate).wrapping_mul((((*((*(hdmi)).pll)).clk_factor) as u32)));
    rc = (((*((*(hdmi)).phy)).pre_enable).unwrap_unchecked())((*(hdmi)).phy);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]phy enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    {
        { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
        {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"add HDMI_STATE_READY\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_prepare\0".as_ptr()) as *const u8), (1067 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 1072
unsafe extern "C" fn hdmi_display_unprepare(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
        hdmi_display_disable_pclk(hdmi);
        rc = (((*((*(hdmi)).phy)).disable).unwrap_unchecked())((*(hdmi)).phy);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]panel disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_unprepare\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            break '__lbl_end;
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_READY\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_unprepare\0".as_ptr()) as *const u8), (1089 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
        {
            { let __lp = ((&raw mut (*(hdmi)).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((64 as i32)))) as u32))); *__lp = __nv; __nv };
            {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"remove HDMI_STATE_ENABLED\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_unprepare\0".as_ptr()) as *const u8), (1090 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1096
unsafe extern "C" fn hdmi_display_set_mode(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void, mut mode: *const drm_display_mode) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut rc: i32 = 0 as i32;
    if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi_panel = ((panel) as *mut hdmi_panel);
    if (!(!((*(hdmi_panel)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid connector input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_set_mode\0".as_ptr()) as *const u8), (1118 as i32), (8 as i32), (4369 as i32), (*(hdmi)).state, (((*(mode)).hdisplay) as i32), (((*(mode)).vdisplay) as i32), drm_mode_vrefresh(mode), (3235823343 as u32));
    mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    rc = (((*(hdmi_panel)).set_mode).unwrap_unchecked())(hdmi_panel, mode);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]panel set mode failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_set_mode\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
    }
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_set_mode\0".as_ptr()) as *const u8), (1130 as i32), (8 as i32), (8738 as i32), (*(hdmi)).state, (3235823343 as u32));
    return rc;
}

// source line 1134
unsafe extern "C" fn hdmi_get_debug(mut hdmi_display: *mut hdmi_display) -> *mut hdmi_debug {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    if (!(!(hdmi_display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_get_debug\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut hdmi_debug);
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    return (*(hdmi)).debug;
}

// source line 1149
unsafe extern "C" fn hdmi_display_get_available_hdmi_resources(mut hdmi_display: *mut hdmi_display, mut avail_res: *const msm_resource_caps_info, mut max_hdmi_avail_res: *mut msm_resource_caps_info) -> i32 {
    if (((((!(!(hdmi_display).is_null()))) || ((!(!(avail_res).is_null()))))) || ((!(!(max_hdmi_avail_res).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid arguments\n\0".as_ptr()) as *const u8), ((b"hdmi_display_get_available_hdmi_resources\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((max_hdmi_avail_res) as *mut core::ffi::c_void), ((avail_res) as *const core::ffi::c_void), (40u64));
    (*(max_hdmi_avail_res)).num_lm = { let mut __UNIQUE_ID_x__719: u32 = (*(avail_res)).num_lm;
let mut __UNIQUE_ID_y__720: u32 = (*(hdmi_display)).max_mixer_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
    (*(max_hdmi_avail_res)).num_dsc = { let mut __UNIQUE_ID_x__722: u32 = (*(avail_res)).num_dsc;
let mut __UNIQUE_ID_y__723: u32 = (*(hdmi_display)).max_dsc_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) < (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]max_lm:%d, avail_lm:%d, hdmi_avail_lm:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(hdmi_display)).max_mixer_count, (*(avail_res)).num_lm, (*(max_hdmi_avail_res)).num_lm);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]max_dsc:%d, avail_dsc:%d, hdmi_avail_dsc:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(hdmi_display)).max_dsc_count, (*(avail_res)).num_dsc, (*(max_hdmi_avail_res)).num_dsc);
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 1179
unsafe extern "C" fn hdmi_display_validate_pixel_clock(mut mode: *mut drm_display_mode, mut max_pclk_khz: u32, mut pclk_factor: u32) -> i32 {
    let mut pclk_khz: u32 = (((*(mode)).clock) as u32);
    pclk_khz = { let __a: u32 = pclk_khz; let __b: u32 = pclk_factor; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((pclk_khz) > (max_pclk_khz)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]clk: %d kHz, max: %d kHz\n\0".as_ptr()) as *const u8), (*(get_current())).pid, pclk_khz, max_pclk_khz);
            } else {
                (0 as i32);
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1194
unsafe extern "C" fn hdmi_display_validate_mode(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void, mut mode: *mut drm_display_mode, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut debug: *mut hdmi_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug);
    let mut mode_status: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_skip_validation: {
            mode_status = ((-2i128) as i32);
            rc = (0 as i32);
            if (((((((((!(!(hdmi_display).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(panel).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_display_validate_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                return mode_status;
            }
            hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
            mutex_lock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
            hdmi_panel = ((panel) as *mut hdmi_panel);
            if (!(!((*(hdmi_panel)).connector).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_display_validate_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_end;
            }
            debug = (*(hdmi)).debug;
            if (!(!(debug).is_null())) {
                break '__lbl_end;
            }
            if (((((((((*(mode)).hdisplay) as i32)) == ((640 as i32)))) && ((((((*(mode)).vdisplay) as i32)) == ((480 as i32)))))) && ((((*(mode)).clock) == ((25175 as i32))))) {
                break '__lbl_skip_validation;
            }
            rc = hdmi_display_validate_pixel_clock(mode, (*(hdmi_display)).max_pclk_khz, (*(hdmi_panel)).pclk_factor);
            if (rc) != 0 {
                break '__lbl_end;
            }
            rc = (((*(hdmi_panel)).validate_mode).unwrap_unchecked())(hdmi_panel, ((mode) as *const drm_display_mode));
            if (rc) != 0 {
                break '__lbl_end;
            }
        } // label: skip_validation
        mode_status = (0 as i32);
        if (!(((*(avail_res)).num_lm_in_use) != 0)) {
            mutex_lock((((&raw mut (*(hdmi)).accounting_lock)) as *mut mutex));
            { let __lp = ((&raw mut (*(hdmi)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(hdmi_panel)).max_lm); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(hdmi)).tot_lm_blks_in_use)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(hdmi_panel)).max_lm); *__lp = __nv; __nv };
            mutex_unlock((((&raw mut (*(hdmi)).accounting_lock)) as *mut mutex));
        }
    } // label: end
    mutex_unlock((((&raw mut (*(hdmi)).session_lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d][%s clk:%d] mode is %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((&raw mut (*(mode)).name)) as *mut u8), (*(mode)).clock, (if ((mode_status) == ((0 as i32))) { ((b"valid\0".as_ptr()) as *mut u8) } else { ((b"invalid\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return mode_status;
    0 as i32
}

// source line 1262
unsafe extern "C" fn hdmi_display_setup_colospace(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void, mut colorspace: u32) -> i32 {
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_setup_colospace\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_setup_colospace\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_setup_colospace\0".as_ptr()) as *const u8), (1278 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    hdmi_panel = ((panel) as *mut hdmi_panel);
    return (((*(hdmi_panel)).set_colorspace).unwrap_unchecked())(hdmi_panel, colorspace);
}

// source line 1287
unsafe extern "C" fn hdmi_display_config_hdr(mut hdmi_display: *mut hdmi_display, mut panel: *mut core::ffi::c_void, mut hdr: *mut drm_msm_ext_hdr_metadata, mut dhdr_update: bool) -> i32 {
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut core_clk_rate: u64 = 0 as u64;
    let mut flush_hdr: bool = false;
    if (((!(!(hdmi_display).is_null()))) || ((!(!(panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi_panel = ((panel) as *mut hdmi_panel);
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    sde_conn = { {
}
((((((((*(hdmi_panel)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if sde_cesta_is_enabled((((*((*((*(hdmi_display)).drm_dev)).primary)).index) as u32)) {
        core_clk_rate = sde_cesta_get_core_clk_rate((((*((*((*(hdmi_display)).drm_dev)).primary)).index) as u32));
    } else {
        core_clk_rate = (((*((*(hdmi)).power)).clk_get_rate).unwrap_unchecked())((*(hdmi)).power, ((b"core_clk\0".as_ptr()) as *mut u8));
    }
    if (!((core_clk_rate) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid rate for core_clk\n\0".as_ptr()) as *const u8), ((b"hdmi_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_config_hdr\0".as_ptr()) as *const u8), (1318 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    flush_hdr = (!((*(sde_conn)).colorspace_updated));
    if flush_hdr {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]flushing the HDR metadata\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    } else {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]piggy-backing with colorspace\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        } else {
            (0 as i32);
        }
    }
    return (((*(hdmi_panel)).setup_hdr).unwrap_unchecked())(hdmi_panel, hdr, dhdr_update, core_clk_rate, flush_hdr);
}

// source line 1338
unsafe extern "C" fn hdmi_display_update_pps(mut hdmi_display: *mut hdmi_display, mut connector: *mut drm_connector, mut pps_cmd: *mut u8) -> i32 {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid panel for connector:%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(connector)).base).id) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((((*(hdmi)).state) & ((((64 as i32)) as u32)))) != 0)) {
        {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]%s: state (0x%x): %s\n\0".as_ptr()) as *const u8), ((b"hdmi_display_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"[not enabled]\0".as_ptr()) as *mut u8), (*(hdmi)).state, hdmi_display_state_name((*(hdmi)).state)) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"hdmi_display_update_pps\0".as_ptr()) as *const u8), (1356 as i32), (8 as i32), (*(hdmi)).state, (3235823343 as u32));
        }
        return (0 as i32);
    }
    hdmi_panel = (((*(sde_conn)).drv_panel) as *mut hdmi_panel);
    (((*(hdmi_panel)).update_pps).unwrap_unchecked())(hdmi_panel, pps_cmd);
    return (0 as i32);
}

// source line 1366
unsafe extern "C" fn hdmi_request_irq(mut hdmi_display: *mut hdmi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    if (!(!(hdmi_display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    hdmi = { {
}
(((((((hdmi_display) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((224 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_display_private) };
    (*(hdmi)).irq = ((irq_of_parse_and_map(((*((*(hdmi)).pdev)).dev).of_node, (0 as i32))) as i32);
    if (((*(hdmi)).irq) < ((0 as i32))) {
        rc = (*(hdmi)).irq;
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to get irq: %d\n\0".as_ptr()) as *const u8), ((b"hdmi_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    rc = devm_request_irq((((&raw mut (*((*(hdmi)).pdev)).dev)) as *mut device), (((*(hdmi)).irq) as u32), Some(hdmi_display_irq), (((4 as i32)) as u64), ((b"hdmi_display_isr\0".as_ptr()) as *const u8), ((hdmi) as *mut core::ffi::c_void));
    if ((rc) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to request IRQ%u: %d\n\0".as_ptr()) as *const u8), ((b"hdmi_request_irq\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(hdmi)).irq, rc) };
        return rc;
    }
    disable_irq((((*(hdmi)).irq) as u32));
    return (0 as i32);
}

// source line 1401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_display_get_displays(mut dev: *mut drm_device, mut displays: *mut *mut core::ffi::c_void, mut count: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    if (!(!(displays).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"hdmi_display_get_displays\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((8 as i32)))) && (((j) < (count))))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((i) as isize))).is_null())) {
                break '__kf_loop_1;
            }
            if (((*((*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((i) as isize)))).drm_dev) == (dev)) {
                (*(displays).wrapping_offset((j) as isize)) = (((*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void);
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return j;
}

// source line 1424
unsafe extern "C" fn hdmi_display_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut drm: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_end: {
        rc = (0 as i32);
        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
        if (((((!(!(dev).is_null()))) || ((!(!(pdev).is_null()))))) || ((!(!(master).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid param(s), dev %pK, pdev %pK, master %pK\n\0".as_ptr()) as *const u8), ((b"hdmi_display_bind\0".as_ptr()) as *const u8), (*(get_current())).pid, dev, pdev, master) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        drm = ((dev_get_drvdata(((master) as *const device))) as *mut drm_device);
        hdmi = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut hdmi_display_private);
        if (((!(!(drm).is_null()))) || ((!(!(hdmi).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid param(s), drm %pK, hdmi %pK\n\0".as_ptr()) as *const u8), ((b"hdmi_display_bind\0".as_ptr()) as *const u8), (*(get_current())).pid, drm, hdmi) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((*(hdmi)).hdmi_display).drm_dev = drm;
        (*(hdmi)).r#priv = (((*(drm)).dev_private) as *mut msm_drm_private);
    } // label: end
    return rc;
    0 as i32
}

// source line 1454
unsafe extern "C" fn hdmi_display_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    if (((!(!(dev).is_null()))) || ((!(!(pdev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid param(s)\n\0".as_ptr()) as *const u8), ((b"hdmi_display_unbind\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut hdmi_display_private);
    if (!(!(hdmi).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_display_unbind\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if !((*(hdmi)).power).is_null() {
        (((*((*(hdmi)).power)).power_client_deinit).unwrap_unchecked())((*(hdmi)).power);
    }
}

// source line 1486
unsafe extern "C" fn hdmi_display_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    let mut hdmi_display: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut id: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut index: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        '__lbl_error: {
            rc = (0 as i32);
            if (((!(!(pdev).is_null()))) || ((!(!(((*(pdev)).dev).of_node).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]pdev not found\n\0".as_ptr()) as *const u8), ((b"hdmi_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                rc = ((19 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            id = of_match_node((((&raw const (hdmi_dt_match))) as *const of_device_id), ((((*(pdev)).dev).of_node) as *const device_node));
            if (!(!(id).is_null())) {
                return ((19 as i32)).wrapping_neg();
            }
            index = hdmi_display_get_num_of_displays((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device));
            if ((index) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]exceeds max hdmi count\n\0".as_ptr()) as *const u8), ((b"hdmi_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            hdmi = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((2856u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((2856u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hdmi_display_private);
            if (!(!(hdmi).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            (*(hdmi)).pdev = pdev;
            (*(hdmi)).name = ((b"drm_hdmi\0".as_ptr()) as *mut u8);
            rc = hdmi_display_create_workqueue(hdmi);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Failed to create workqueue\n\0".as_ptr()) as *const u8), ((b"hdmi_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_error;
            }
            platform_set_drvdata(pdev, ((hdmi) as *mut core::ffi::c_void));
            hdmi_display = (((&raw mut (*(hdmi)).hdmi_display)) as *mut hdmi_display);
            (*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((index) as isize)) = hdmi_display;
            (*(hdmi_display)).enable = Some(hdmi_display_enable);
            (*(hdmi_display)).post_enable = Some(hdmi_display_post_enable);
            (*(hdmi_display)).pre_disable = Some(hdmi_display_pre_disable);
            (*(hdmi_display)).disable = Some(hdmi_display_disable);
            (*(hdmi_display)).set_mode = Some(hdmi_display_set_mode);
            (*(hdmi_display)).validate_mode = Some(hdmi_display_validate_mode);
            (*(hdmi_display)).get_modes = Some(hdmi_display_get_modes);
            (*(hdmi_display)).prepare = Some(hdmi_display_prepare);
            (*(hdmi_display)).unprepare = Some(hdmi_display_unprepare);
            (*(hdmi_display)).request_irq = Some(hdmi_request_irq);
            (*(hdmi_display)).get_debug = Some(hdmi_get_debug);
            (*(hdmi_display)).post_open = (Option::<unsafe extern "C" fn(*mut hdmi_display)>::None);
            (*(hdmi_display)).post_init = Some(hdmi_display_post_init);
            (*(hdmi_display)).config_hdr = Some(hdmi_display_config_hdr);
            (*(hdmi_display)).update_pps = Some(hdmi_display_update_pps);
            (*(hdmi_display)).set_colorspace = Some(hdmi_display_setup_colospace);
            (*(hdmi_display)).get_available_hdmi_resources = Some(hdmi_display_get_available_hdmi_resources);
            (*(hdmi_display)).get_display_type = Some(hdmi_display_get_display_type);
            {
                spinlock_check((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock));
                (*((((&raw mut (*(hdmi)).reg_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (hdmi_display_comp_ops))) as *const component_ops));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]component add failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_display_probe\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                break '__lbl_error;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]success\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
            return (0 as i32);
        } // label: error
        (*((((&raw mut (g_hdmi_display))) as *mut *mut hdmi_display)).wrapping_offset((index) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    } // label: bail
    return rc;
    0 as i32
}

// source line 1570
unsafe extern "C" fn hdmi_display_remove(mut pdev: *mut platform_device) {
    let mut rc: i32 = 0 as i32;
    let mut hdmi: *mut hdmi_display_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display_private);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(pdev).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid param\n\0".as_ptr()) as *const u8), ((b"hdmi_display_remove\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            break '__lbl_end;
        }
        hdmi = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut hdmi_display_private);
        hdmi_display_deinit_sub_modules(hdmi);
        if !((*(hdmi)).wq).is_null() {
            destroy_workqueue((*(hdmi)).wq);
        }
        platform_set_drvdata(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        kfree(((hdmi) as *const core::ffi::c_void));
    } // label: end
    return;
}

// source line 1602
unsafe extern "C" fn hdmi_pm_prepare(mut dev: *mut device) -> i32 {
    return (0 as i32);
}

// source line 1607
unsafe extern "C" fn hdmi_pm_complete(mut dev: *mut device) {
}

// source line 1627
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn hdmi_display_register() {
    hdmi_pll_drv_register();
    __platform_driver_register((((&raw mut (hdmi_display_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
}

// source line 1632
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn hdmi_display_unregister() {
    platform_driver_unregister((((&raw mut (hdmi_display_driver))) as *mut platform_driver));
    hdmi_pll_drv_unregister();
}

