// ===========================================================================
// LAYER 1: Module Core Logic — mi_dsi_display
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_dsi_display.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c1_t35_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut oled_wp_info_str: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut sec_oled_wp_info_str: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut cell_id_info_str: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut sec_cell_id_info_str: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut build_id_info_str: [u8; 32] = unsafe { { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut display_debug_policy: [u8; 64] = unsafe { { let mut __init: [u8; 64] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut g_dsi_read_info: dsi_read_info = unsafe { core::mem::zeroed() };
    pub static __param_string_oled_wp: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (oled_wp_info_str))) as *mut u8);
__init } };
    pub static __param_str_oled_wp: [u8; 8] = [111u8, 108u8, 101u8, 100u8, 95u8, 119u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_oled_wp: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_oled_wp))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_oled_wp))) as *const kparam_string));
__init } };
    pub static __param_string_sec_oled_wp: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (sec_oled_wp_info_str))) as *mut u8);
__init } };
    pub static __param_str_sec_oled_wp: [u8; 12] = [115u8, 101u8, 99u8, 95u8, 111u8, 108u8, 101u8, 100u8, 95u8, 119u8, 112u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_sec_oled_wp: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_sec_oled_wp))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_sec_oled_wp))) as *const kparam_string));
__init } };
    pub static __param_string_panel_build_id: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (build_id_info_str))) as *mut u8);
__init } };
    pub static __param_str_panel_build_id: [u8; 15] = [112u8, 97u8, 110u8, 101u8, 108u8, 95u8, 98u8, 117u8, 105u8, 108u8, 100u8, 95u8, 105u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_panel_build_id: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_panel_build_id))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_panel_build_id))) as *const kparam_string));
__init } };
    pub static __param_string_panel_cell_id: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (cell_id_info_str))) as *mut u8);
__init } };
    pub static __param_str_panel_cell_id: [u8; 14] = [112u8, 97u8, 110u8, 101u8, 108u8, 95u8, 99u8, 101u8, 108u8, 108u8, 95u8, 105u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_panel_cell_id: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_panel_cell_id))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_panel_cell_id))) as *const kparam_string));
__init } };
    pub static __param_string_sec_cell_id: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((512 as i32)) as u32);
__init.string = (((&raw mut (sec_cell_id_info_str))) as *mut u8);
__init } };
    pub static __param_str_sec_cell_id: [u8; 12] = [115u8, 101u8, 99u8, 95u8, 99u8, 101u8, 108u8, 108u8, 95u8, 105u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_sec_cell_id: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_sec_cell_id))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_sec_cell_id))) as *const kparam_string));
__init } };
    pub static __param_string_debugpolicy: kparam_string = unsafe { { let mut __init: kparam_string = core::mem::zeroed();
__init.maxlen = (((64 as i32)) as u32);
__init.string = (((&raw mut (display_debug_policy))) as *mut u8);
__init } };
    pub static __param_str_debugpolicy: [u8; 12] = [100u8, 101u8, 98u8, 117u8, 103u8, 112u8, 111u8, 108u8, 105u8, 99u8, 121u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_debugpolicy: core::mem::MaybeUninit<kernel_param> = unsafe { { let mut __init = core::mem::MaybeUninit::<kernel_param>::zeroed(); let __p = __init.as_mut_ptr();
(*__p).name = (((&raw const (__param_str_debugpolicy))) as *const u8);
(*__p).r#mod = (((&raw mut (__this_module))) as *mut module);
(*__p).ops = (((&raw const (param_ops_string))) as *const kernel_param_ops);
(*__p).perm = (((384 as i32)) as u16);
(*__p).level = ((((1 as i32)).wrapping_neg()) as i8);
(*__p).flags = (0 as u8);
kernel_param::__fld_set_str(&raw mut (*__p), (((&raw const (__param_string_debugpolicy))) as *const kparam_string));
__init } };
}
use __globals::oled_wp_info_str;
use __globals::sec_oled_wp_info_str;
use __globals::cell_id_info_str;
use __globals::sec_cell_id_info_str;
use __globals::build_id_info_str;
use __globals::display_debug_policy;
use __globals::g_dsi_read_info;
use __globals::__param_string_oled_wp;
use __globals::__param_str_oled_wp;
use __globals::__param_oled_wp;
use __globals::__param_string_sec_oled_wp;
use __globals::__param_str_sec_oled_wp;
use __globals::__param_sec_oled_wp;
use __globals::__param_string_panel_build_id;
use __globals::__param_str_panel_build_id;
use __globals::__param_panel_build_id;
use __globals::__param_string_panel_cell_id;
use __globals::__param_str_panel_cell_id;
use __globals::__param_panel_cell_id;
use __globals::__param_string_sec_cell_id;
use __globals::__param_str_sec_cell_id;
use __globals::__param_sec_cell_id;
use __globals::__param_string_debugpolicy;
use __globals::__param_str_debugpolicy;
use __globals::__param_debugpolicy;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_display_power_mode_name(mut power_mode: i32) -> *mut u8 {
    match ((power_mode) as i128) {
        0 => '__kf_sw_1: {
            return ((b"On\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"Doze\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"Doze_Suspend\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Standby\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"Suspend\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"Off\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_disp_id(mut display_type: *const u8) -> i32 {
    if (!((strncmp(display_type, ((b"primary\0".as_ptr()) as *const u8), (((7 as i32)) as u64))) != 0)) {
        return (0 as i32);
    } else {
        return (1 as i32);
    }
    0 as i32
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_primary_dsi_display() -> *mut dsi_display {
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if !(df).is_null() {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset(((0 as i32)) as isize))) as *mut disp_display);
        if ((!((*(dd_ptr)).display).is_null()) && ((((*(dd_ptr)).intf_type) == ((0 as i32))))) {
            dsi_display = (((*(dd_ptr)).display) as *mut dsi_display);
            return dsi_display;
        } else {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display)
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_get_secondary_dsi_display() -> *mut dsi_display {
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    if !(df).is_null() {
        dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset(((1 as i32)) as isize))) as *mut disp_display);
        if ((!((*(dd_ptr)).display).is_null()) && ((((*(dd_ptr)).intf_type) == ((0 as i32))))) {
            dsi_display = (((*(dd_ptr)).display) as *mut dsi_display);
            return dsi_display;
        } else {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display)
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_disp_param(mut display: *mut core::ffi::c_void, mut ctl: *mut disp_feature_ctl) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut trace_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut ret: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        ret = (0 as i32);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        if (((!(!(dsi_display).is_null()))) || ((!(!(ctl).is_null())))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display or ctl ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_disp_param\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev)) as i32)) != 0) && ((((mi_dsi_panel_need_tx_or_rx_cmd((*(ctl)).feature_id)) as i32)) != 0)) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to set disp_param\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_disp_param\0".as_ptr()) as *const u8)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if ((!(sde_kms).is_null()) && ((((mi_dsi_panel_need_tx_or_rx_cmd((*(ctl)).feature_id)) as i32)) != 0)) {
            sde_vm_lock(sde_kms);
            if (!(sde_vm_owns_hw(sde_kms))) {
                { {
}
_printk(((b"\x013mi-dsi-display:[%s] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_disp_param\0".as_ptr()) as *const u8)) };
                ret = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        mi_dsi_acquire_wakelock((*(dsi_display)).panel);
        snprintf((((&raw mut (trace_buf))) as *mut u8), (64u64), ((b"set_disp_param:%s\0".as_ptr()) as *const u8), get_disp_feature_id_name((*(ctl)).feature_id));
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
        ret = mi_dsi_panel_set_disp_param((*(dsi_display)).panel, ctl);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
        mi_dsi_release_wakelock((*(dsi_display)).panel);
    } // label: end
    if ((!(sde_kms).is_null()) && ((((mi_dsi_panel_need_tx_or_rx_cmd((*(ctl)).feature_id)) as i32)) != 0)) {
        sde_vm_unlock(sde_kms);
    }
    return ret;
    0 as i32
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_disp_param(mut display: *mut core::ffi::c_void, mut ctl: *mut disp_feature_ctl) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_disp_param\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_get_disp_param((*(dsi_display)).panel, ctl);
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_disp_param(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_show_disp_param\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return mi_dsi_panel_show_disp_param((*(dsi_display)).panel, buf, size);
}

// source line 172
unsafe extern "C" fn mi_dsi_display_set_vdo_timing(mut timing: *mut dsi_mode_info, mut r#type: *const u8, mut value: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((strncmp(r#type, ((b"HPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
        (*(timing)).h_sync_width = value;
    } else {
        if ((strncmp(r#type, ((b"HFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
            (*(timing)).h_front_porch = value;
        } else {
            if ((strncmp(r#type, ((b"HBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                (*(timing)).h_back_porch = value;
            } else {
                if ((strncmp(r#type, ((b"VPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                    (*(timing)).v_sync_width = value;
                } else {
                    if ((strncmp(r#type, ((b"VFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                        (*(timing)).v_front_porch = value;
                    } else {
                        if ((strncmp(r#type, ((b"VBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                            (*(timing)).v_back_porch = value;
                        } else {
                            { {
}
_printk(((b"\x013mi-dsi-display:[%s] MI_dsi set timing :no such type!!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_vdo_timing\0".as_ptr()) as *const u8)) };
                            ret = ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 196
unsafe extern "C" fn mi_dsi_display_get_cmd_timing_val(mut timing: *mut dsi_mode_info, mut r#type: *const u8) -> u32 {
    let mut ret: u32 = (0 as u32);
    if ((strncmp(r#type, ((b"HPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
        ret = (*(timing)).h_sync_width;
    } else {
        if ((strncmp(r#type, ((b"HFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
            ret = (*(timing)).h_front_porch;
        } else {
            if ((strncmp(r#type, ((b"HBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                ret = (*(timing)).h_back_porch;
            } else {
                if ((strncmp(r#type, ((b"HACT\0".as_ptr()) as *const u8), (((4 as i32)) as u64))) == ((0 as i32))) {
                    ret = (*(timing)).h_active;
                } else {
                    if ((strncmp(r#type, ((b"VPW\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                        ret = (*(timing)).v_sync_width;
                    } else {
                        if ((strncmp(r#type, ((b"VFP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                            ret = (*(timing)).v_front_porch;
                        } else {
                            if ((strncmp(r#type, ((b"VBP\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                                ret = (*(timing)).v_back_porch;
                            } else {
                                if ((strncmp(r#type, ((b"VACT\0".as_ptr()) as *const u8), (((4 as i32)) as u64))) == ((0 as i32))) {
                                    ret = (*(timing)).v_active;
                                } else {
                                    if ((strncmp(r#type, ((b"FPS\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                                        ret = (*(timing)).refresh_rate;
                                    } else {
                                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] MI_dsi set timing :no such type!!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_cmd_timing_val\0".as_ptr()) as *const u8)) };
                                        ret = ((((22 as i32)).wrapping_neg()) as u32);
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 226
unsafe extern "C" fn mi_dsi_display_set_dsi_phy_rw_real(mut display: *mut core::ffi::c_void, mut buffer: *mut u32, mut buf_size: u32) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut ret: i32 = (0 as i32);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_phy_rw_real\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    cur_mode = (*((*(dsi_display)).panel)).cur_mode;
    if !(cur_mode).is_null() {
        let mut priv_info: *mut dsi_display_mode_priv_info = (*(cur_mode)).priv_info;
        (*(priv_info)).phy_timing_val = buffer;
        if ((((*(priv_info)).phy_timing_len) != 0) && ((((*(priv_info)).phy_timing_len) == (buf_size)))) {
            let mut i: i32 = (0 as i32);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                    let mut ctrl: *mut dsi_display_ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                    ret = dsi_phy_set_timing_params((*(ctrl)).phy, (*(priv_info)).phy_timing_val, (*(priv_info)).phy_timing_len, ((1 as i32)) != 0);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Fail to add timing params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_phy_rw_real\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return ((ret) as i64);
}

// source line 271
unsafe extern "C" fn mi_dsi_display_set_dsi_porch_rw_real(mut display: *mut core::ffi::c_void, mut r#type: *const u8, mut value: u32) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut host_mode: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_ctrl = (*(ctrl)).ctrl;
            break '__kf_loop_1;
        }
    }
    if (((((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null()))))) || ((!(!(dsi_ctrl).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_porch_rw_real\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    host_mode = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
    mi_dsi_display_set_vdo_timing(host_mode, r#type, value);
    if ((((*(dsi_ctrl)).host_config).panel_mode) == ((((2 as i32)) as u32))) {
        (((((*(dsi_ctrl)).hw).ops).setup_cmd_stream).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info), (((&raw mut ((*(dsi_ctrl)).host_config).common_config)) as *mut dsi_host_common_cfg), (0 as u32), (((&raw mut (*(dsi_ctrl)).roi)) as *mut dsi_rect));
    } else {
        (((((*(dsi_ctrl)).hw).ops).set_video_timing).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), (((&raw mut (*(dsi_ctrl)).host_config)) as *mut dsi_host_config));
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return ((ret) as i64);
}

// source line 316
unsafe extern "C" fn mi_dsi_display_get_dsi_porch_rw(mut display: *mut core::ffi::c_void, mut r#type: *const u8) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut host_mode: *mut dsi_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_mode_info);
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut dsi_ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: Invalid params\n\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            dsi_ctrl = (*(ctrl)).ctrl;
            break '__kf_loop_1;
        }
    }
    if (((((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null()))))) || ((!(!(dsi_ctrl).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_dsi_porch_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    host_mode = (((&raw mut ((*(dsi_ctrl)).host_config).video_timing)) as *mut dsi_mode_info);
    if ((((*(dsi_ctrl)).host_config).panel_mode) != ((((2 as i32)) as u32))) {
        ret = (((((((*(dsi_ctrl)).hw).ops).get_video_timing).unwrap_unchecked())((((&raw mut (*(dsi_ctrl)).hw)) as *mut dsi_ctrl_hw), r#type)) as i32);
    } else {
        ret = ((mi_dsi_display_get_cmd_timing_val(host_mode, r#type)) as i32);
    }
    mutex_unlock((((&raw mut (*(dsi_ctrl)).ctrl_lock)) as *mut mutex));
    return ((ret) as i64);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_dsi_phy_rw(mut dd_ptr: *mut disp_display, mut opt: *const u8) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut buffer: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ret: i32 = 0 as i32;
    let mut buf_size: u32 = 0 as u32;
    let mut tmp_data: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_exit_free0: {
            '__lbl_exit_free1: {
                input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                delim = ((b" \0".as_ptr()) as *const u8);
                buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                ret = (0 as i32);
                buf_size = (0 as u32);
                tmp_data = (0 as u32);
                buf = ((opt) as *mut u8);
                (0 as i32);
                input_copy = kstrdup(((buf) as *const u8), (3264 as u32));
                if (!(!(input_copy).is_null())) {
                    break '__lbl_exit;
                }
                input_dup = input_copy;
                input_copy = strim(input_copy);
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                if !(token).is_null() {
                    ret = kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] dsi_phy input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_phy_rw\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_free0;
                    }
                }
                if !(input_copy).is_null() {
                    input_copy = skip_spaces(((input_copy) as *const u8));
                } else {
                    break '__lbl_exit_free0;
                }
                buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(strlen(((input_copy) as *const u8)), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(strlen(((input_copy) as *const u8)), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                if (!(!(buffer).is_null())) {
                    break '__lbl_exit_free1;
                }
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                '__kf_loop_1: while !(token).is_null() {
                    ret = kstrtoint(((token) as *const u8), (((16 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] dsi_phy input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_phy_rw\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_free1;
                    }
                    (0 as i32);
                    (*(buffer).wrapping_offset(({ let __old = buf_size; let __nv = (__old).wrapping_add(1); buf_size = __nv; __old }) as isize)) = ((tmp_data) & ((((255 as i32)) as u32)));
                    if !(input_copy).is_null() {
                        input_copy = skip_spaces(((input_copy) as *const u8));
                        token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                    } else {
                        token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                }
                mi_dsi_display_set_dsi_phy_rw_real((*(dd_ptr)).display, buffer, buf_size);
            } // label: exit_free1
            kfree(((buffer) as *const core::ffi::c_void));
        } // label: exit_free0
        kfree(((input_dup) as *const core::ffi::c_void));
    } // label: exit
    return;
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_dsi_porch_rw(mut dd_ptr: *mut disp_display, mut opt: *const u8) {
    let mut phy_timming_value: u32 = 0 as u32;
    if ((strncmp(opt, ((b"set\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
        let mut option: [u8; 100] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
        let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        let mut i: i32 = 0 as i32;
        let mut ret: i32 = 0 as i32;
        tmp = (((opt).wrapping_offset(((4 as i32)) as isize)) as *mut u8);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((100 as i32)))) { break '__kf_loop_1; }
                if (((((((*(tmp).wrapping_offset((i) as isize))) as i32)) != ((44 as i32)))) && ((((((*(tmp).wrapping_offset((i) as isize))) as i32)) != ((32 as i32))))) {
                    (*((((&raw mut (option))) as *mut u8)).wrapping_offset((i) as isize)) = (*(tmp).wrapping_offset((i) as isize));
                } else {
                    break '__kf_loop_1;
                }
            }
        }
        { let __old = tmp; let __nv = __old.wrapping_offset((((i).wrapping_add((1 as i32)))) as isize); tmp = __nv; __nv };
        ret = sscanf(((tmp) as *const u8), ((b"%u\n\0".as_ptr()) as *const u8), (((&raw mut (phy_timming_value))) as *mut u32));
        if ((ret) != ((1 as i32))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] error to parse cmd %s: %s %s ret=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_dsi_porch_rw\0".as_ptr()) as *const u8), opt, (((&raw mut (option))) as *mut u8), tmp, ret) };
            return;
        }
        ret = ((mi_dsi_display_set_dsi_porch_rw_real((*(dd_ptr)).display, (((((&raw mut (option))) as *mut u8)) as *const u8), phy_timming_value)) as i32);
    }
    return;
}

// source line 454
unsafe extern "C" fn mi_dsi_display_get_dsi_phy_rw(mut dsi_display: *mut dsi_display, mut phy_timming: *mut u32, mut buf: *mut u8, mut size: u64, mut phy_len: u8) -> i64 {
    let mut ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut i: i32 = (0 as i32);
    let mut count: i64 = (0 as i64);
    if (((((((!(!(phy_timming).is_null()))) || ((!(!(dsi_display).is_null()))))) || ((!(!((*(dsi_display)).panel).is_null()))))) || ((((*((*(dsi_display)).panel)).power_mode) != ((0 as i32))))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr or power off\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_dsi_phy_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(dsi_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
            ctrl = (((((((&raw mut (*(dsi_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
            if (!(!((*(ctrl)).ctrl).is_null())) {
                continue '__kf_loop_1;
            }
            phy = (*(ctrl)).phy;
            break '__kf_loop_1;
        }
    }
    if ((!(phy).is_null()) && (((((*(phy)).hw).ops).get_phy_timing).is_some())) {
        (((((*(phy)).hw).ops).get_phy_timing).unwrap_unchecked())((((&raw mut (*(phy)).hw)) as *mut dsi_phy_hw), phy_timming, ((phy_len) as u32));
    }
    if (!(!(phy_timming).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_dsi_phy_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); count = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((phy_len) as i32)))) { break '__kf_loop_2; }
            if ((i) == (((((phy_len) as i32)).wrapping_sub((1 as i32))))) {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"0x%02X\n\0".as_ptr()) as *const u8), (*(phy_timming).wrapping_offset((i) as isize)))) as i64)); count = __nv; __nv };
            } else {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"0x%02X,\0".as_ptr()) as *const u8), (*(phy_timming).wrapping_offset((i) as isize)))) as i64)); count = __nv; __nv };
            }
        }
    }
    return count;
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_dsi_phy_rw(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut ret: i32 = (0 as i32);
    let mut phy_timing_len: u8 = (0 as u8);
    let mut phy_timing: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_show_dsi_phy_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    cur_mode = (*((*(dsi_display)).panel)).cur_mode;
    if !(cur_mode).is_null() {
        phy_timing_len = (((*((*(cur_mode)).priv_info)).phy_timing_len) as u8);
        phy_timing = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((phy_timing_len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((phy_timing_len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
        if (!(!(phy_timing).is_null())) {
            mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        mi_dsi_display_get_dsi_phy_rw(dsi_display, phy_timing, buf, size, phy_timing_len);
        ret = (1 as i32);
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    kfree(((phy_timing) as *const core::ffi::c_void));
    return ((ret) as i64);
}

// source line 536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_dsi_porch_rw(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut vdo_type: [u8; 24] = { let mut __init: [u8; 24] = core::mem::zeroed();
__init[0] = 72u8;
__init[1] = 80u8;
__init[2] = 87u8;
__init[3] = 32u8;
__init[4] = 72u8;
__init[5] = 70u8;
__init[6] = 80u8;
__init[7] = 32u8;
__init[8] = 72u8;
__init[9] = 66u8;
__init[10] = 80u8;
__init[11] = 32u8;
__init[12] = 86u8;
__init[13] = 80u8;
__init[14] = 87u8;
__init[15] = 32u8;
__init[16] = 86u8;
__init[17] = 70u8;
__init[18] = 80u8;
__init[19] = 32u8;
__init[20] = 86u8;
__init[21] = 66u8;
__init[22] = 80u8;
__init };
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = ((b" \0".as_ptr()) as *const u8);
    let mut count: i64 = (0 as i64);
    p = (((&raw mut (vdo_type))) as *mut u8);
    token = strsep((((&raw mut (p))) as *mut *mut u8), delim);
    { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); count = __nv; __nv };
    '__kf_loop_1: while !(token).is_null() {
        let mut dsi_porch_ret: u32 = ((mi_dsi_display_get_dsi_porch_rw(display, ((token) as *const u8))) as u32);
        { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"%s:%u\n\0".as_ptr()) as *const u8), token, dsi_porch_ret)) as i64)); count = __nv; __nv };
        if !(p).is_null() {
            p = skip_spaces(((p) as *const u8));
            token = strsep((((&raw mut (p))) as *mut *mut u8), delim);
        } else {
            token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
    }
    return count;
}

// source line 564
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_pps_rw(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut i: u32 = (0 as u32);
    let mut count: i64 = (0 as i64);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_show_pps_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"\n\0".as_ptr()) as *const u8))) as i64)); count = __nv; __nv };
    mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    {
        i = (((7 as i32)) as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((135 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((i) as u64)) == (((size).wrapping_sub((((1 as i32)) as u64)))))) || ((({ let __a: u32 = ((i).wrapping_sub((((6 as i32)) as u32))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"0x%02X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (*((*(dsi_display)).panel)).dce_pps_cmd)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as i64)); count = __nv; __nv };
            } else {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), ((size).wrapping_sub(((count) as u64))), ((b"0x%02X,\0".as_ptr()) as *const u8), (((*((((&raw mut (*((*(dsi_display)).panel)).dce_pps_cmd)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as i64)); count = __nv; __nv };
            }
        }
    }
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return count;
}

// source line 590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_write_dsi_cmd(mut display: *mut core::ffi::c_void, mut ctl: *mut dsi_cmd_rw_ctl) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ret: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        ret = (0 as i32);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        if (!(!(dsi_display).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to write dsi cmd\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid kms\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd\0".as_ptr()) as *const u8)) };
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mi_dsi_acquire_wakelock((*(dsi_display)).panel);
        ret = mi_dsi_panel_write_dsi_cmd((*(dsi_display)).panel, ctl);
        mi_dsi_release_wakelock((*(dsi_display)).panel);
    } // label: end
    sde_vm_unlock(sde_kms);
    return ret;
    0 as i32
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_dsi_cmd(mut display: *mut core::ffi::c_void, mut ctl: *mut dsi_cmd_rw_ctl) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ret: i32 = 0 as i32;
    let mut ts: i64 = 0 as i64;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        ret = (0 as i32);
        ts = (0 as i64);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        if (!(!(dsi_display).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to read dsi cmd\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid kms\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_dsi_cmd\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_dsi_cmd\0".as_ptr()) as *const u8)) };
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mi_dsi_acquire_wakelock((*(dsi_display)).panel);
        ret = dsi_display_cmd_receive(((dsi_display) as *mut core::ffi::c_void), (((*(ctl)).tx_ptr) as *const u8), (*(ctl)).tx_len, (*(ctl)).rx_ptr, (*(ctl)).rx_len, (((&raw mut (ts))) as *mut i64));
        mi_dsi_release_wakelock((*(dsi_display)).panel);
    } // label: end
    sde_vm_unlock(sde_kms);
    return ret;
    0 as i32
}

// source line 668
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_mipi_rw(mut display: *mut core::ffi::c_void, mut buf: *mut u8) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ctl: dsi_cmd_rw_ctl = core::mem::zeroed::<dsi_cmd_rw_ctl>();
    let mut ret: i32 = 0 as i32;
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut is_read: bool = false;
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut alloc_buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_size: u32 = 0 as u32;
    let mut tmp_data: u32 = 0 as u32;
    let mut recv_len: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_exit_free0: {
            '__lbl_exit_free1: {
                dsi_display = ((display) as *mut dsi_display);
                ret = (0 as i32);
                input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                delim = ((b" \0".as_ptr()) as *const u8);
                is_read = ((0 as i32)) != 0;
                buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                alloc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                buf_size = (0 as u32);
                tmp_data = (0 as u32);
                recv_len = (0 as u32);
                if (!(!(dsi_display).is_null())) {
                    { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                memset((((((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl)) as *mut core::ffi::c_void), (0 as i32), (32u64));
                memset((((((&raw mut (g_dsi_read_info))) as *mut dsi_read_info)) as *mut core::ffi::c_void), (0 as i32), (264u64));
                (0 as i32);
                input_copy = kstrdup(((buf) as *const u8), (3264 as u32));
                if (!(!(input_copy).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                input_dup = input_copy;
                input_copy = strim(input_copy);
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                if !(token).is_null() {
                    ret = kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_free0;
                    }
                    is_read = (!((!((tmp_data) != 0))));
                }
                if !(input_copy).is_null() {
                    input_copy = skip_spaces(((input_copy) as *const u8));
                } else {
                    break '__lbl_exit_free0;
                }
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                if !(token).is_null() {
                    ret = kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_free0;
                    }
                    if ((((tmp_data) as u64)) > ((256u64))) {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] read size exceeding the limit %lu\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8), (256u64)) };
                        break '__lbl_exit_free0;
                    }
                    (ctl).rx_len = tmp_data;
                    (ctl).rx_ptr = (((&raw mut (g_dsi_read_info).rx_buf)) as *mut u8);
                }
                if !(input_copy).is_null() {
                    input_copy = skip_spaces(((input_copy) as *const u8));
                } else {
                    break '__lbl_exit_free0;
                }
                alloc_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((strlen(((input_copy) as *const u8))).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((strlen(((input_copy) as *const u8))).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if (!(!(alloc_buffer).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit_free0;
                }
                buffer = alloc_buffer;
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                '__kf_loop_1: while !(token).is_null() {
                    ret = kstrtoint(((token) as *const u8), (((16 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8)) };
                        break '__lbl_exit_free1;
                    }
                    (0 as i32);
                    (*(buffer).wrapping_offset(({ let __old = buf_size; let __nv = (__old).wrapping_add(1); buf_size = __nv; __old }) as isize)) = ((((tmp_data) & ((((255 as i32)) as u32)))) as u8);
                    if !(input_copy).is_null() {
                        input_copy = skip_spaces(((input_copy) as *const u8));
                        token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
                    } else {
                        token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                    }
                }
                if (((((*(buffer).wrapping_offset(((0 as i32)) as isize))) as i32)) <= ((1 as i32))) {
                    if (((((*(buffer).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
                        (ctl).rx_state = (0 as u8);
                    } else {
                        if (((((*(buffer).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((1 as i32))) {
                            (ctl).rx_state = (((1 as i32)) as u8);
                        }
                    }
                    { let __old = buffer; let __nv = (__old).wrapping_offset(1); buffer = __nv; __nv };
                    { let __old = buf_size; let __nv = (__old).wrapping_sub(1); buf_size = __nv; __nv };
                } else {
                    (ctl).rx_state = (0 as u8);
                    (0 as i32);
                }
                (0 as i32);
                (ctl).tx_len = buf_size;
                (ctl).tx_ptr = buffer;
                if is_read {
                    recv_len = ((mi_dsi_display_read_dsi_cmd(((dsi_display) as *mut core::ffi::c_void), (((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl))) as u32);
                    if ((((recv_len) <= ((0 as u32)))) || (((recv_len) != ((ctl).rx_len)))) {
                        { {
}
_printk(((b"\x013mi-dsi-display:[%s] read dsi cmd transfer failed rc = %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_mipi_rw\0".as_ptr()) as *const u8), ret) };
                        ret = ((11 as i32)).wrapping_neg();
                    } else {
                        (g_dsi_read_info).is_read_sucess = ((1 as i32)) != 0;
                        (g_dsi_read_info).rx_len = recv_len;
                        ret = (0 as i32);
                    }
                } else {
                    ret = mi_dsi_display_write_dsi_cmd(((dsi_display) as *mut core::ffi::c_void), (((&raw mut (ctl))) as *mut dsi_cmd_rw_ctl));
                }
            } // label: exit_free1
            kfree(((alloc_buffer) as *const core::ffi::c_void));
        } // label: exit_free0
        kfree(((input_dup) as *const core::ffi::c_void));
    } // label: exit
    return ret;
    0 as i32
}

// source line 824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_mipi_rw(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut count: i64 = (0 as i64);
    let mut i: i32 = (0 as i32);
    let mut help_message: [u8; 251] = { let mut __init: [u8; 251] = core::mem::zeroed();
__init[0] = 9u8;
__init[1] = 70u8;
__init[2] = 105u8;
__init[3] = 114u8;
__init[4] = 115u8;
__init[5] = 116u8;
__init[6] = 32u8;
__init[7] = 98u8;
__init[8] = 121u8;
__init[9] = 116u8;
__init[10] = 101u8;
__init[11] = 32u8;
__init[12] = 109u8;
__init[13] = 101u8;
__init[14] = 97u8;
__init[15] = 110u8;
__init[16] = 115u8;
__init[17] = 32u8;
__init[18] = 119u8;
__init[19] = 114u8;
__init[20] = 105u8;
__init[21] = 116u8;
__init[22] = 101u8;
__init[23] = 47u8;
__init[24] = 114u8;
__init[25] = 101u8;
__init[26] = 97u8;
__init[27] = 100u8;
__init[28] = 58u8;
__init[29] = 32u8;
__init[30] = 48u8;
__init[31] = 48u8;
__init[32] = 47u8;
__init[33] = 48u8;
__init[34] = 49u8;
__init[35] = 32u8;
__init[36] = 40u8;
__init[37] = 68u8;
__init[38] = 101u8;
__init[39] = 99u8;
__init[40] = 105u8;
__init[41] = 109u8;
__init[42] = 97u8;
__init[43] = 108u8;
__init[44] = 105u8;
__init[45] = 115u8;
__init[46] = 109u8;
__init[47] = 41u8;
__init[48] = 10u8;
__init[49] = 9u8;
__init[50] = 83u8;
__init[51] = 101u8;
__init[52] = 99u8;
__init[53] = 101u8;
__init[54] = 110u8;
__init[55] = 100u8;
__init[56] = 32u8;
__init[57] = 98u8;
__init[58] = 121u8;
__init[59] = 116u8;
__init[60] = 101u8;
__init[61] = 32u8;
__init[62] = 109u8;
__init[63] = 101u8;
__init[64] = 97u8;
__init[65] = 110u8;
__init[66] = 115u8;
__init[67] = 32u8;
__init[68] = 114u8;
__init[69] = 101u8;
__init[70] = 97u8;
__init[71] = 100u8;
__init[72] = 32u8;
__init[73] = 98u8;
__init[74] = 97u8;
__init[75] = 99u8;
__init[76] = 107u8;
__init[77] = 32u8;
__init[78] = 98u8;
__init[79] = 121u8;
__init[80] = 116u8;
__init[81] = 101u8;
__init[82] = 115u8;
__init[83] = 32u8;
__init[84] = 115u8;
__init[85] = 105u8;
__init[86] = 122u8;
__init[87] = 101u8;
__init[88] = 32u8;
__init[89] = 40u8;
__init[90] = 68u8;
__init[91] = 101u8;
__init[92] = 99u8;
__init[93] = 105u8;
__init[94] = 109u8;
__init[95] = 97u8;
__init[96] = 108u8;
__init[97] = 105u8;
__init[98] = 115u8;
__init[99] = 109u8;
__init[100] = 41u8;
__init[101] = 10u8;
__init[102] = 9u8;
__init[103] = 84u8;
__init[104] = 104u8;
__init[105] = 105u8;
__init[106] = 114u8;
__init[107] = 100u8;
__init[108] = 32u8;
__init[109] = 98u8;
__init[110] = 121u8;
__init[111] = 116u8;
__init[112] = 101u8;
__init[113] = 32u8;
__init[114] = 109u8;
__init[115] = 101u8;
__init[116] = 97u8;
__init[117] = 110u8;
__init[118] = 115u8;
__init[119] = 32u8;
__init[120] = 76u8;
__init[121] = 80u8;
__init[122] = 47u8;
__init[123] = 72u8;
__init[124] = 83u8;
__init[125] = 32u8;
__init[126] = 115u8;
__init[127] = 101u8;
__init[128] = 110u8;
__init[129] = 100u8;
__init[130] = 58u8;
__init[131] = 32u8;
__init[132] = 48u8;
__init[133] = 48u8;
__init[134] = 47u8;
__init[135] = 48u8;
__init[136] = 49u8;
__init[137] = 32u8;
__init[138] = 40u8;
__init[139] = 72u8;
__init[140] = 101u8;
__init[141] = 120u8;
__init[142] = 97u8;
__init[143] = 100u8;
__init[144] = 101u8;
__init[145] = 99u8;
__init[146] = 105u8;
__init[147] = 109u8;
__init[148] = 97u8;
__init[149] = 108u8;
__init[150] = 41u8;
__init[151] = 10u8;
__init[152] = 9u8;
__init[153] = 69u8;
__init[154] = 120u8;
__init[155] = 97u8;
__init[156] = 109u8;
__init[157] = 112u8;
__init[158] = 108u8;
__init[159] = 101u8;
__init[160] = 58u8;
__init[161] = 10u8;
__init[162] = 9u8;
__init[163] = 9u8;
__init[164] = 119u8;
__init[165] = 114u8;
__init[166] = 105u8;
__init[167] = 116u8;
__init[168] = 101u8;
__init[169] = 58u8;
__init[170] = 48u8;
__init[171] = 48u8;
__init[172] = 32u8;
__init[173] = 48u8;
__init[174] = 48u8;
__init[175] = 32u8;
__init[176] = 48u8;
__init[177] = 48u8;
__init[178] = 32u8;
__init[179] = 51u8;
__init[180] = 57u8;
__init[181] = 32u8;
__init[182] = 48u8;
__init[183] = 48u8;
__init[184] = 32u8;
__init[185] = 48u8;
__init[186] = 48u8;
__init[187] = 32u8;
__init[188] = 48u8;
__init[189] = 48u8;
__init[190] = 32u8;
__init[191] = 48u8;
__init[192] = 48u8;
__init[193] = 32u8;
__init[194] = 48u8;
__init[195] = 48u8;
__init[196] = 32u8;
__init[197] = 48u8;
__init[198] = 51u8;
__init[199] = 32u8;
__init[200] = 53u8;
__init[201] = 49u8;
__init[202] = 32u8;
__init[203] = 48u8;
__init[204] = 55u8;
__init[205] = 32u8;
__init[206] = 70u8;
__init[207] = 70u8;
__init[208] = 10u8;
__init[209] = 9u8;
__init[210] = 9u8;
__init[211] = 114u8;
__init[212] = 101u8;
__init[213] = 97u8;
__init[214] = 100u8;
__init[215] = 58u8;
__init[216] = 32u8;
__init[217] = 48u8;
__init[218] = 49u8;
__init[219] = 32u8;
__init[220] = 48u8;
__init[221] = 50u8;
__init[222] = 32u8;
__init[223] = 48u8;
__init[224] = 48u8;
__init[225] = 32u8;
__init[226] = 48u8;
__init[227] = 54u8;
__init[228] = 32u8;
__init[229] = 48u8;
__init[230] = 49u8;
__init[231] = 32u8;
__init[232] = 48u8;
__init[233] = 48u8;
__init[234] = 32u8;
__init[235] = 48u8;
__init[236] = 48u8;
__init[237] = 32u8;
__init[238] = 48u8;
__init[239] = 48u8;
__init[240] = 32u8;
__init[241] = 48u8;
__init[242] = 48u8;
__init[243] = 32u8;
__init[244] = 48u8;
__init[245] = 49u8;
__init[246] = 32u8;
__init[247] = 53u8;
__init[248] = 50u8;
__init[249] = 10u8;
__init };
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_show_mipi_rw\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (g_dsi_read_info).is_read_sucess {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((g_dsi_read_info).rx_len))) { break '__kf_loop_1; }
                if ((((i) as u32)) == ((((g_dsi_read_info).rx_len).wrapping_sub((((1 as i32)) as u32))))) {
                    { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"0x%02X\n\0".as_ptr()) as *const u8), (((*((((&raw mut (g_dsi_read_info).rx_buf)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as i64)); count = __nv; __nv };
                } else {
                    { let __old = count; let __nv = __old.wrapping_add(((snprintf((buf).wrapping_offset((count) as isize), (((4096 as u64)).wrapping_sub(((count) as u64))), ((b"0x%02X,\0".as_ptr()) as *const u8), (((*((((&raw mut (g_dsi_read_info).rx_buf)) as *mut u8)).wrapping_offset((i) as isize))) as i32))) as i64)); count = __nv; __nv };
                }
            }
        }
    } else {
        count = ((snprintf(buf, (4096 as u64), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (help_message))) as *const u8))) as i64);
    }
    return count;
}

// source line 862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_panel_info(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut pname: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_panel_info\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    pname = mi_dsi_display_get_cmdline_panel_info(dsi_display);
    if !(pname).is_null() {
        ret = snprintf(buf, size, ((b"panel_name=%s\n\0".as_ptr()) as *const u8), pname);
        kfree(((pname) as *const core::ffi::c_void));
    } else {
        if !((*(dsi_display)).name).is_null() {
            pname = strrchr((*(dsi_display)).name, (44 as i32));
            if ((!(pname).is_null()) && (((((*(pname))) as i32)) != 0)) {
                ret = snprintf(buf, size, ((b"panel_name=%s\n\0".as_ptr()) as *const u8), { let __old = pname; let __nv = (__old).wrapping_offset(1); pname = __nv; __nv });
            } else {
                ret = snprintf(buf, size, ((b"panel_name=%s\n\0".as_ptr()) as *const u8), (*(dsi_display)).name);
            }
        } else {
            ret = snprintf(buf, size, ((b"panel_name=%s\n\0".as_ptr()) as *const u8), ((b"null\0".as_ptr()) as *mut u8));
        }
    }
    return ((ret) as i64);
}

// source line 895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_panel_build_id(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut tmp_data: u32 = (0 as u32);
    let mut config: *mut drm_panel_build_id_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_build_id_config);
    let mut cmd: dsi_cmd_desc = core::mem::zeroed::<dsi_cmd_desc>();
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    panel = (*(display)).panel;
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (((!(!(mi_cfg).is_null()))) || ((!((*(mi_cfg)).panel_build_id_read_needed)))) {
        (0 as i32);
        return (0 as i32);
    }
    config = (((&raw mut (*(panel)).id_config)) as *mut drm_panel_build_id_config);
    cmd = (*(((*(config)).id_cmd).cmds).wrapping_offset(((0 as i32)) as isize));
    if (strlen((((((&raw mut (build_id_info_str))) as *mut u8)) as *const u8))) != 0 {
        rc = kstrtoint(((((((&raw mut (build_id_info_str))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const u8), (((16 as i32)) as u32), (((((&raw mut (tmp_data))) as *mut u32)) as *mut i32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_panel_build_id\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(config)).build_id = ((((tmp_data) & ((((255 as i32)) as u32)))) as u8);
    } else {
        rc = mi_dsi_display_cmd_read_locked(display, cmd, (((&raw mut (*(config)).build_id)) as *mut u8), (*(config)).id_cmds_rlen);
        if ((rc) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Display command receive failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_panel_build_id\0".as_ptr()) as *const u8), rc) };
            return rc;
        }
    }
    (*(mi_cfg)).panel_build_id_read_needed = ((0 as i32)) != 0;
    return rc;
}

// source line 939
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_panel_build_id_info(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut real_build_id: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_panel_build_id_info\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (strlen((((((&raw mut (build_id_info_str))) as *mut u8)) as *const u8))) != 0 {
        ret = snprintf(buf, size, ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (build_id_info_str))) as *mut u8));
    } else {
        panel = (*(dsi_display)).panel;
        real_build_id = ((mi_get_panel_build_id(((*(panel)).mi_cfg).mi_panel_id, ((((*(panel)).id_config).build_id) as u64))) as i32);
        ret = snprintf(buf, size, ((b"P%02X\n\0".as_ptr()) as *const u8), real_build_id);
    }
    return ((ret) as i64);
}

// source line 964
unsafe extern "C" fn mi_dsi_display_re_read_wp_info(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut config: *mut drm_panel_wp_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_wp_config);
    let mut cmd: dsi_cmd_desc = core::mem::zeroed::<dsi_cmd_desc>();
    let mut cmd_sets: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    config = (((&raw mut (*((*(display)).panel)).wp_config)) as *mut drm_panel_wp_config);
    if ((((((*(config)).wp_cmd).count) == ((0 as u32)))) || ((((*(config)).wp_cmds_rlen) == ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    cmd_sets = (((&raw mut (*(config)).pre_tx_cmd)) as *mut dsi_panel_cmd_set);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_panel_acquire_panel_lock((*(display)).panel);
    if (((*(cmd_sets)).count) != ((0 as u32))) {
        rc = mi_dsi_display_cmd_write_locked(display, cmd_sets);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] send wp_info cmd failed!\0".as_ptr()) as *const u8), ((b"mi_dsi_display_re_read_wp_info\0".as_ptr()) as *const u8)) };
            dsi_panel_release_panel_lock((*(display)).panel);
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            return rc;
        }
    }
    cmd = (*(((*(config)).wp_cmd).cmds).wrapping_offset(((0 as i32)) as isize));
    if (!(!((*(config)).return_buf).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [%s] wp_info return buffer is null, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_re_read_wp_info\0".as_ptr()) as *const u8), (*(display)).name, rc) };
        dsi_panel_release_panel_lock((*(display)).panel);
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    memset((((*(config)).return_buf) as *mut core::ffi::c_void), (0 as i32), (1u64));
    rc = mi_dsi_display_cmd_read_panel_locked(display, cmd, (*(config)).return_buf, (*(config)).wp_cmds_rlen);
    if ((rc) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Display command receive failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_re_read_wp_info\0".as_ptr()) as *const u8), rc) };
    }
    dsi_panel_release_panel_lock((*(display)).panel);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 1012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_wp_info(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut display_id: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut wp_info_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_wp_info\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    display_id = mi_get_disp_id((*(dsi_display)).display_type);
    panel = (*(dsi_display)).panel;
    if ((display_id) == ((0 as i32))) {
        wp_info_str = (((&raw mut (oled_wp_info_str))) as *mut u8);
    } else {
        if ((display_id) == ((1 as i32))) {
            wp_info_str = (((&raw mut (sec_oled_wp_info_str))) as *mut u8);
        } else {
            ret = snprintf(buf, size, ((b"%s\n\0".as_ptr()) as *const u8), ((b"Unsupported display\0".as_ptr()) as *mut u8));
            return ((ret) as i64);
        }
    }
    if (!((strlen(((wp_info_str) as *const u8))) != 0)) {
        (0 as i32);
        ret = mi_dsi_display_re_read_wp_info(((display) as *mut dsi_display));
        if ((ret) <= ((0 as i32))) {
            wp_info_str = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] [%s-%d] read wp_info failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_wp_info\0".as_ptr()) as *const u8), (*(dsi_display)).name, display_id, ret) };
            return ((ret) as i64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (((((*(panel)).wp_config).wp_cmds_rlen).wrapping_sub(((*(panel)).wp_config).wp_read_info_index))))) { break '__kf_loop_1; }
                snprintf((wp_info_str).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize), ((size).wrapping_sub(((((i).wrapping_mul((2 as i32)))) as u64))), ((b"%02x\0".as_ptr()) as *const u8), (((*(((*(panel)).wp_config).return_buf).wrapping_offset((((((i) as u32)).wrapping_add(((*(panel)).wp_config).wp_read_info_index))) as isize))) as i32));
            }
        }
    }
    (0 as i32);
    ret = snprintf(buf, size, ((b"%s\n\0".as_ptr()) as *const u8), wp_info_str);
    return ((ret) as i64);
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_fps(mut display: *mut core::ffi::c_void, mut fps_info: *mut disp_fps_info) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut cur_mode: *mut dsi_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_mode);
    let mut ret: i32 = (0 as i32);
    if (((((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null()))))) || ((!(!(fps_info).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid params\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_fps\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    cur_mode = (*((*(dsi_display)).panel)).cur_mode;
    if !(cur_mode).is_null() {
        (*(fps_info)).fps = ((*(cur_mode)).timing).refresh_rate;
        memcpy((((((&raw mut (*(fps_info)).mode)) as *mut mi_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cur_mode)).mi_timing)) as *mut mi_mode_info)) as *const core::ffi::c_void), (16u64));
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(dsi_display)).display_lock)) as *mut mutex));
    return ret;
}

// source line 1091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_doze_brightness(mut display: *mut core::ffi::c_void, mut doze_brightness: u32) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut disp_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        disp_id = (0 as i32);
        ret = (0 as i32);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid display/panel\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_doze_brightness\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to set doze brightness\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_doze_brightness\0".as_ptr()) as *const u8)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid kms\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_doze_brightness\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_doze_brightness\0".as_ptr()) as *const u8)) };
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mi_dsi_acquire_wakelock((*(dsi_display)).panel);
        mutex_lock((((&raw mut ((*((*(dsi_display)).panel)).mi_cfg).doze_lock)) as *mut mutex));
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"set_doze_brightness\0".as_ptr()) as *const u8), (0 as i32));
        ret = mi_dsi_panel_set_doze_brightness((*(dsi_display)).panel, doze_brightness);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"set_doze_brightness\0".as_ptr()) as *const u8), (0 as i32));
        mutex_unlock((((&raw mut ((*((*(dsi_display)).panel)).mi_cfg).doze_lock)) as *mut mutex));
        mi_dsi_release_wakelock((*(dsi_display)).panel);
        disp_id = mi_get_disp_id((*(dsi_display)).display_type);
        mi_disp_feature_event_notify_by_type(disp_id, (((3 as i32)) as u32), (((4u64)) as u32), ((doze_brightness) as u64));
    } // label: end
    sde_vm_unlock(sde_kms);
    return ret;
    0 as i32
}

// source line 1141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_doze_brightness(mut display: *mut core::ffi::c_void, mut doze_brightness: *mut u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_doze_brightness\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_get_doze_brightness((*(dsi_display)).panel, doze_brightness);
}

// source line 1154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_brightness(mut display: *mut core::ffi::c_void, mut brightness: *mut u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_brightness\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_get_brightness((*(dsi_display)).panel, brightness);
}

// source line 1166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_fp_unlock_state(mut display: *mut core::ffi::c_void, mut fp_unlock_value: u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_fp_unlock_state\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_set_fp_unlock_state((*(dsi_display)).panel, fp_unlock_value);
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_write_dsi_cmd_set(mut display: *mut core::ffi::c_void, mut r#type: i32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd_set\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to write dsi cmd_set\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_write_dsi_cmd_set\0".as_ptr()) as *const u8)) };
        return ((16 as i32)).wrapping_neg();
    }
    mi_dsi_acquire_wakelock((*(dsi_display)).panel);
    ret = mi_dsi_panel_write_dsi_cmd_set((*(dsi_display)).panel, r#type);
    mi_dsi_release_wakelock((*(dsi_display)).panel);
    return ret;
}

// source line 1201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_show_dsi_cmd_set_type(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_show_dsi_cmd_set_type\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return mi_dsi_panel_show_dsi_cmd_set_type((*(dsi_display)).panel, buf, size);
}

// source line 1215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_brightness_clone(mut display: *mut core::ffi::c_void, mut brightness_clone: u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_brightness_clone\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = mi_dsi_panel_set_brightness_clone((*(dsi_display)).panel, brightness_clone);
    return ret;
}

// source line 1231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_brightness_clone(mut display: *mut core::ffi::c_void, mut brightness_clone: *mut u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_brightness_clone\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_get_brightness_clone((*(dsi_display)).panel, brightness_clone);
}

// source line 1244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_max_brightness_clone(mut display: *mut core::ffi::c_void, mut max_brightness_clone: *mut u32) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_max_brightness_clone\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return mi_dsi_panel_get_max_brightness_clone((*(dsi_display)).panel, max_brightness_clone);
}

// source line 1258
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_hw_vsync_info(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_hw_vsync_info\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return mi_sde_encoder_calc_hw_vsync_info(dsi_display, buf, size);
}

// source line 1270
unsafe extern "C" fn compose_ddic_cell_id(mut outbuf: *mut u8, mut outbuf_len: u32, mut inbuf: *const u8, mut inbuf_len: u32) -> i64 {
    let mut i: i32 = (0 as i32);
    let mut idx: i32 = (0 as i32);
    let mut count: i64 = (0 as i64);
    let mut ddic_cell_id_dictionary: [u8; 36] = { let mut __init: [u8; 36] = core::mem::zeroed();
__init[0] = (((48 as i32)) as u8);
__init[1] = (((49 as i32)) as u8);
__init[2] = (((50 as i32)) as u8);
__init[3] = (((51 as i32)) as u8);
__init[4] = (((52 as i32)) as u8);
__init[5] = (((53 as i32)) as u8);
__init[6] = (((54 as i32)) as u8);
__init[7] = (((55 as i32)) as u8);
__init[8] = (((56 as i32)) as u8);
__init[9] = (((57 as i32)) as u8);
__init[10] = (((65 as i32)) as u8);
__init[11] = (((66 as i32)) as u8);
__init[12] = (((67 as i32)) as u8);
__init[13] = (((68 as i32)) as u8);
__init[14] = (((69 as i32)) as u8);
__init[15] = (((70 as i32)) as u8);
__init[16] = (((71 as i32)) as u8);
__init[17] = (((72 as i32)) as u8);
__init[18] = (((73 as i32)) as u8);
__init[19] = (((74 as i32)) as u8);
__init[20] = (((75 as i32)) as u8);
__init[21] = (((76 as i32)) as u8);
__init[22] = (((77 as i32)) as u8);
__init[23] = (((78 as i32)) as u8);
__init[24] = (((79 as i32)) as u8);
__init[25] = (((80 as i32)) as u8);
__init[26] = (((81 as i32)) as u8);
__init[27] = (((82 as i32)) as u8);
__init[28] = (((83 as i32)) as u8);
__init[29] = (((84 as i32)) as u8);
__init[30] = (((85 as i32)) as u8);
__init[31] = (((86 as i32)) as u8);
__init[32] = (((87 as i32)) as u8);
__init[33] = (((88 as i32)) as u8);
__init[34] = (((89 as i32)) as u8);
__init[35] = (((90 as i32)) as u8);
__init };
    if (((!(!(outbuf).is_null()))) || ((!(!(inbuf).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid params\n\0".as_ptr()) as *const u8), ((b"compose_ddic_cell_id\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (inbuf_len))) { break '__kf_loop_1; }
            idx = (if (((((*(inbuf).wrapping_offset((i) as isize))) as i32)) > ((35 as i32))) { (35 as i32) } else { (((*(inbuf).wrapping_offset((i) as isize))) as i32) });
            if ((((i) as u32)) == (((inbuf_len).wrapping_sub((((1 as i32)) as u32))))) {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((outbuf).wrapping_offset((count) as isize), ((((((outbuf_len) as i64)).wrapping_sub(count))) as u64), ((b"%c\n\0".as_ptr()) as *const u8), (((*((((&raw mut (ddic_cell_id_dictionary))) as *const u8)).wrapping_offset((idx) as isize))) as i32))) as i64)); count = __nv; __nv };
            } else {
                { let __old = count; let __nv = __old.wrapping_add(((snprintf((outbuf).wrapping_offset((count) as isize), ((((((outbuf_len) as i64)).wrapping_sub(count))) as u64), ((b"%c\0".as_ptr()) as *const u8), (((*((((&raw mut (ddic_cell_id_dictionary))) as *const u8)).wrapping_offset((idx) as isize))) as i32))) as i64)); count = __nv; __nv };
            }
            (0 as i32);
        }
    }
    return count;
}

// source line 1302
unsafe extern "C" fn mi_dsi_display_read_ddic_cell_id(mut display: *mut dsi_display, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut config: *mut drm_panel_cell_id_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_cell_id_config);
    let mut cmd: dsi_cmd_desc = core::mem::zeroed::<dsi_cmd_desc>();
    let mut cmd_sets: *mut dsi_panel_cmd_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel_cmd_set);
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((!((*((*(display)).panel)).panel_initialized)))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    config = (((&raw mut (*((*(display)).panel)).cell_id_config)) as *mut drm_panel_cell_id_config);
    if ((((((*(config)).cell_id_cmd).count) == ((0 as u32)))) || ((((*(config)).cell_id_cmds_rlen) == ((0 as u32))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cmd_sets = (((&raw mut (*(config)).pre_tx_cmd)) as *mut dsi_panel_cmd_set);
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_panel_acquire_panel_lock((*(display)).panel);
    if (((*(cmd_sets)).count) != ((0 as u32))) {
        rc = mi_dsi_display_cmd_write_locked(display, cmd_sets);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] send cell id pre cmd failed!\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_ddic_cell_id\0".as_ptr()) as *const u8)) };
            dsi_panel_release_panel_lock((*(display)).panel);
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            return ((rc) as i64);
        }
    }
    cmd = (*(((*(config)).cell_id_cmd).cmds).wrapping_offset(((0 as i32)) as isize));
    if (!(!((*(config)).return_buf).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [%s] cell_id_info return buffer is null, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_ddic_cell_id\0".as_ptr()) as *const u8), (*(display)).name, rc) };
        dsi_panel_release_panel_lock((*(display)).panel);
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    memset((((*(config)).return_buf) as *mut core::ffi::c_void), (0 as i32), (1u64));
    rc = mi_dsi_display_cmd_read_panel_locked(display, cmd, (*(config)).return_buf, (*(config)).cell_id_cmds_rlen);
    if ((((rc) as u32)) == ((*(config)).cell_id_cmds_rlen)) {
        rc = ((compose_ddic_cell_id(buf, ((size) as u32), (((*(config)).return_buf) as *const u8), (*(config)).cell_id_cmds_rlen)) as i32);
        (0 as i32);
    } else {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] failed to read panel cell id, rc = %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_ddic_cell_id\0".as_ptr()) as *const u8), rc) };
        dsi_panel_release_panel_lock((*(display)).panel);
        mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    cmd_sets = (((&raw mut (*(config)).after_tx_cmd)) as *mut dsi_panel_cmd_set);
    if (((*(cmd_sets)).count) != ((0 as u32))) {
        rc = mi_dsi_display_cmd_write_locked(display, cmd_sets);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] send cell id post cmd failed!\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_ddic_cell_id\0".as_ptr()) as *const u8)) };
            dsi_panel_release_panel_lock((*(display)).panel);
            mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
            return ((rc) as i64);
        }
    }
    dsi_panel_release_panel_lock((*(display)).panel);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return ((rc) as i64);
}

// source line 1370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_read_cell_id(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut cell_id_read_buffer: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_read_cell_id\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!((strcmp((*(dsi_display)).display_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
        if (!((strlen((((((&raw mut (cell_id_info_str))) as *mut u8)) as *const u8))) != 0)) {
            mi_dsi_acquire_wakelock((*(dsi_display)).panel);
            ret = ((mi_dsi_display_read_ddic_cell_id(dsi_display, (((&raw mut (cell_id_read_buffer))) as *mut u8), size)) as i32);
            mi_dsi_release_wakelock((*(dsi_display)).panel);
            ret = snprintf(buf, size, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (cell_id_read_buffer))) as *mut u8));
            (0 as i32);
        } else {
            ret = snprintf(buf, size, ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (cell_id_info_str))) as *mut u8));
            (0 as i32);
        }
    }
    if (!((strcmp((*(dsi_display)).display_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
        if (!((strlen((((((&raw mut (sec_cell_id_info_str))) as *mut u8)) as *const u8))) != 0)) {
            mi_dsi_acquire_wakelock((*(dsi_display)).panel);
            ret = ((mi_dsi_display_read_ddic_cell_id(dsi_display, (((&raw mut (cell_id_read_buffer))) as *mut u8), size)) as i32);
            mi_dsi_release_wakelock((*(dsi_display)).panel);
            ret = snprintf(buf, size, ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (cell_id_read_buffer))) as *mut u8));
            (0 as i32);
        } else {
            ret = snprintf(buf, size, ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (sec_cell_id_info_str))) as *mut u8));
            (0 as i32);
        }
    }
    return ((ret) as i64);
}

// source line 1413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_disp_count(mut display: *mut core::ffi::c_void, mut buf: *mut u8) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_disp_count\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_fullscreen_aod_status(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_fullscreen_aod_status\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return snprintf(buf, size, ((b"%d\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*((*(dsi_display)).panel)).mi_cfg).feature_val)) as *mut i32)).wrapping_offset(((35 as i32)) as isize)));
}

// source line 1441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_esd_irq_ctrl(mut display: *mut dsi_display, mut enable: bool) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_esd_irq_ctrl\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    ret = mi_dsi_panel_esd_irq_ctrl((*(display)).panel, enable);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [%s] failed to set esd irq, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_esd_irq_ctrl\0".as_ptr()) as *const u8), (*(display)).name, ret) };
    }
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return ret;
}

// source line 1462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_wakeup_pending_doze_work(mut display: *mut dsi_display) {
    let mut disp_id: i32 = (0 as i32);
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut df: *mut disp_feature = mi_get_disp_feature();
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_wakeup_pending_doze_work\0".as_ptr()) as *const u8)) };
        return;
    }
    disp_id = mi_get_disp_id((*(display)).display_type);
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    (0 as i32);
    if (atomic_read((((((&raw mut (*(dd_ptr)).pending_doze_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        (0 as i32);
        __wake_up((((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_cmd_read_panel_locked(mut display: *mut dsi_display, mut cmd: dsi_cmd_desc, mut rx_buf: *mut u8, mut rx_len: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut state: bool = ((0 as i32)) != 0;
    { let __lp = ((&raw mut ((cmd).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u16))); *__lp = __nv; __nv };
    ((cmd).msg).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
    ((cmd).msg).rx_len = ((rx_len) as u64);
    (cmd).ctrl_flags = (((1 as u64)) as u32);
    rc = dsi_display_ctrl_get_host_init_state(display, (((&raw mut (state))) as *mut bool));
    if (((!((rc) != 0))) && ((!(state)))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Command xfer attempted while device is in suspend state\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_panel_locked\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((rc) != 0) || ((!(state)))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Invalid host state %d rc %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_panel_locked\0".as_ptr()) as *const u8), ((state) as i32), rc) };
        return ((1 as i32)).wrapping_neg();
    }
    rc = dsi_display_cmd_rx_panel_locked(display, (((&raw mut (cmd))) as *mut dsi_cmd_desc));
    if ((rc) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Display command receive failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_panel_locked\0".as_ptr()) as *const u8), rc) };
    }
    return rc;
}

// source line 1516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_cmd_read_locked(mut display: *mut dsi_display, mut cmd: dsi_cmd_desc, mut rx_buf: *mut u8, mut rx_len: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut state: bool = false;
    '__lbl_end: {
        rc = (0 as i32);
        state = ((0 as i32)) != 0;
        { let __lp = ((&raw mut ((cmd).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((128 as u64)) as u16))); *__lp = __nv; __nv };
        ((cmd).msg).rx_buf = ((rx_buf) as *mut core::ffi::c_void);
        ((cmd).msg).rx_len = ((rx_len) as u64);
        (cmd).ctrl_flags = (((1 as u64)) as u32);
        rc = dsi_display_ctrl_get_host_init_state(display, (((&raw mut (state))) as *mut bool));
        if (((!((rc) != 0))) && ((!(state)))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Command xfer attempted while device is in suspend state\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_locked\0".as_ptr()) as *const u8)) };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((rc) != 0) || ((!(state)))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Invalid host state %d rc %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_locked\0".as_ptr()) as *const u8), ((state) as i32), rc) };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = dsi_display_cmd_rx(display, (((&raw mut (cmd))) as *mut dsi_cmd_desc));
        if ((rc) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Display command receive failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read_locked\0".as_ptr()) as *const u8), rc) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_cmd_read(mut display: *mut dsi_display, mut cmd: dsi_cmd_desc, mut rx_buf: *mut u8, mut rx_len: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_read\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    rc = mi_dsi_display_cmd_read_locked(display, cmd, rx_buf, rx_len);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 1565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_cmd_write_locked(mut display: *mut dsi_display, mut cmd_sets: *mut dsi_panel_cmd_set) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut state: bool = ((0 as i32)) != 0;
    if (((!(!(display).is_null()))) || ((!(!(cmd_sets).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid param!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_write_locked\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    rc = dsi_display_ctrl_get_host_init_state(display, (((&raw mut (state))) as *mut bool));
    if (((!((rc) != 0))) && ((!(state)))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Command xfer attempted while device is in suspend state\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_write_locked\0".as_ptr()) as *const u8)) };
        return ((1 as i32)).wrapping_neg();
    }
    if (((rc) != 0) || ((!(state)))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Invalid host state %d rc %d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_write_locked\0".as_ptr()) as *const u8), ((state) as i32), rc) };
        return ((1 as i32)).wrapping_neg();
    }
    rc = mi_dsi_panel_write_cmd_set((*(display)).panel, cmd_sets);
    if ((rc) != ((0 as i32))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] [DSI] Display command send failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_write_locked\0".as_ptr()) as *const u8), rc) };
    }
    return rc;
}

// source line 1596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_cmd_write(mut display: *mut dsi_display, mut cmd_sets: *mut dsi_panel_cmd_set) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_cmd_write\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    dsi_panel_acquire_panel_lock((*(display)).panel);
    rc = mi_dsi_display_cmd_write_locked(display, cmd_sets);
    dsi_panel_release_panel_lock((*(display)).panel);
    mutex_unlock((((&raw mut (*(display)).display_lock)) as *mut mutex));
    return rc;
}

// source line 1615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_check_flatmode_status(mut display: *mut core::ffi::c_void, mut status: *mut bool) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_end: {
        dsi_display = ((display) as *mut dsi_display);
        rc = (0 as i32);
        sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
        if (((!(!(display).is_null()))) || ((!(!(status).is_null())))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display/status ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_check_flatmode_status\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (*(status)) = ((0 as i32)) != 0;
        if sde_kms_is_suspend_blocked((*(dsi_display)).drm_dev) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] sde_kms is suspended, skip to write dsi cmd\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_check_flatmode_status\0".as_ptr()) as *const u8)) };
            return ((16 as i32)).wrapping_neg();
        }
        sde_kms = dsi_display_get_kms(dsi_display);
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid kms\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_check_flatmode_status\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_check_flatmode_status\0".as_ptr()) as *const u8)) };
            rc = ((95 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mi_dsi_acquire_wakelock((*(dsi_display)).panel);
        rc = mi_dsi_panel_flatmode_validate_status(dsi_display, status);
        mi_dsi_release_wakelock((*(dsi_display)).panel);
    } // label: end
    sde_vm_unlock(sde_kms);
    return rc;
    0 as i32
}

// source line 1655
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_ramdump_support() -> bool {
    if ((((strcmp((((((&raw mut (display_debug_policy))) as *mut u8)) as *const u8), ((b"0x0\0".as_ptr()) as *const u8))) != ((0 as i32)))) && (((strcmp((((((&raw mut (display_debug_policy))) as *mut u8)) as *const u8), ((b"0x20\0".as_ptr()) as *const u8))) != ((0 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1665
unsafe extern "C" fn mi_display_pm_suspend_delayed_work_handler(mut work: *mut kthread_work) {
    let mut delayed_work: *mut disp_delayed_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut disp_delayed_work) };
    let mut dsi_panel: *mut dsi_panel = (((*(delayed_work)).data) as *mut dsi_panel);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(dsi_panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    let mut mode_flags_backup: u64 = (0 as u64);
    let mut pmic_pwrkey_status: i32 = (*(mi_cfg)).pmic_pwrkey_status;
    let mut rc: i32 = (0 as i32);
    mi_dsi_acquire_wakelock(dsi_panel);
    dsi_panel_acquire_panel_lock(dsi_panel);
    if ((((((*(dsi_panel)).panel_initialized) as i32)) != 0) && (((pmic_pwrkey_status) == ((1 as i32))))) {
        if (*(mi_cfg)).esd_err_enabled {
            mi_dsi_panel_esd_irq_ctrl_locked(dsi_panel, ((0 as i32)) != 0);
        }
        mode_flags_backup = ((*(dsi_panel)).mipi_device).mode_flags;
        { let __lp = ((&raw mut ((*(dsi_panel)).mipi_device).mode_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((2048 as u64))); *__lp = __nv; __nv };
        rc = mipi_dsi_dcs_set_display_off((((&raw mut (*(dsi_panel)).mipi_device)) as *mut mipi_dsi_device));
        ((*(dsi_panel)).mipi_device).mode_flags = mode_flags_backup;
        if ((rc) < ((0 as i32))) {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] failed to send MIPI_DCS_SET_DISPLAY_OFF\n\0".as_ptr()) as *const u8), ((b"mi_display_pm_suspend_delayed_work_handler\0".as_ptr()) as *const u8)) };
        } else {
            (0 as i32);
        }
    } else {
        (0 as i32);
    }
    dsi_panel_release_panel_lock(dsi_panel);
    mi_dsi_release_wakelock(dsi_panel);
    kfree(((delayed_work) as *const core::ffi::c_void));
}

// source line 1704
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_display_pm_suspend_delayed_work(mut display: *mut dsi_display) -> i32 {
    let mut disp_id: i32 = (0 as i32);
    let mut df: *mut disp_feature = mi_get_disp_feature();
    let mut panel: *mut dsi_panel = (*(display)).panel;
    let mut dd_ptr: *mut disp_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_display);
    let mut suspend_delayed_work: *mut disp_delayed_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut disp_delayed_work);
    if (!(!(panel).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid params\n\0".as_ptr()) as *const u8), ((b"mi_display_pm_suspend_delayed_work\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    suspend_delayed_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut disp_delayed_work);
    if (!(!(suspend_delayed_work).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] failed to allocate delayed_work buffer\n\0".as_ptr()) as *const u8), ((b"mi_display_pm_suspend_delayed_work\0".as_ptr()) as *const u8)) };
        return ((12 as i32)).wrapping_neg();
    }
    disp_id = mi_get_disp_id((*(panel)).r#type);
    dd_ptr = (((((((&raw mut (*(df)).d_display)) as *mut disp_display)).wrapping_offset((disp_id) as isize))) as *mut disp_display);
    {
        {
            memset((((((&raw mut (*((((&raw mut (*(suspend_delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(suspend_delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*((((&raw mut (*(suspend_delayed_work)).delayed_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(mi_display_pm_suspend_delayed_work_handler);
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(suspend_delayed_work)).delayed_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    (*(suspend_delayed_work)).dd_ptr = dd_ptr;
    (*(suspend_delayed_work)).wq = (((&raw mut (*(dd_ptr)).pending_wq)) as *mut wait_queue_head);
    (*(suspend_delayed_work)).data = ((panel) as *mut core::ffi::c_void);
    return ((kthread_queue_delayed_work((*(dd_ptr)).worker, (((&raw mut (*(suspend_delayed_work)).delayed_work)) as *mut kthread_delayed_work), msecs_to_jiffies((((1800 as i32)) as u32)))) as i32);
}

// source line 1737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_display_powerkey_callback(mut status: i32) -> i32 {
    let mut dsi_display: *mut dsi_display = mi_get_primary_dsi_display();
    let mut panel: *mut dsi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] invalid dsi_display or dsi_panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_display_powerkey_callback\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    panel = (*(dsi_display)).panel;
    mi_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).pmic_pwrkey_status = status;
    if ((status) == ((1 as i32))) {
        return mi_display_pm_suspend_delayed_work(dsi_display);
    }
    return (0 as i32);
}

// source line 1758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_count_info(mut display: *mut core::ffi::c_void, mut count_info: *mut disp_count_info) -> i32 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_count_info\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = mi_dsi_panel_set_count_info((*(dsi_display)).panel, count_info);
    return ret;
}

// source line 1774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_debug_param(mut display: *mut core::ffi::c_void) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_debug_param\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return mi_dsi_panel_set_debug_param((*(dsi_display)).panel);
}

// source line 1786
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_debug_param(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_debug_param\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return mi_dsi_panel_get_debug_param((*(dsi_display)).panel, buf, size);
}

// source line 1807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_get_debug_mafr(mut display: *mut core::ffi::c_void, mut buf: *mut u8, mut size: u64) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_get_debug_mafr\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"[Normal]-MafrFeatureEnable: %s\n---------------------------\n[Debug]-MafrDebugSwitch: %s\n[Debug]-MafrFeatureEnable: %s\nFirstArea-FrameRate: %d hz \nSecondArea-FrameRate: %d hz\nThirdArea-FrameRate: %d hz \nMafrArea: {y:%d, h:%d, x:%d, w:%d} \n\0".as_ptr()) as *const u8), (if (((((*((*(dsi_display)).panel)).mi_cfg).mafr_enable_flag_) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), (if (((((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_switch) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), (if (((((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_feature_enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }), ((*((*(dsi_display)).panel)).mi_cfg).first_mafr_framerate, ((*((*(dsi_display)).panel)).mi_cfg).second_mafr_framerate, ((*((*(dsi_display)).panel)).mi_cfg).third_mafr_framerate, (((((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).y) as i32), (((((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).h) as i32), (((((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).x) as i32), (((((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).w) as i32))) as i64);
}

// source line 1856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_display_set_debug_mafr(mut display: *mut core::ffi::c_void, mut input: *mut u8) -> i64 {
    let mut dsi_display: *mut dsi_display = ((display) as *mut dsi_display);
    if (!(!(dsi_display).is_null())) {
        { {
}
_printk(((b"\x013mi-dsi-display:[%s] Invalid display ptr\n\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_debug_mafr\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_buf: [i32; 8] = { let mut __init: [i32; 8] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
    let mut num_values: i32 = (0 as i32);
    let mut valid_input: bool = ((0 as i32)) != 0;
    let mut ret: i32 = (0 as i32);
    '__kf_loop_1: while (({ let __v: *mut u8 = strsep((((&raw mut (input))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if ((num_values) >= ((8 as i32))) {
            break '__kf_loop_1;
        }
        let mut value: i32 = 0 as i32;
        if (!((kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((&raw mut (value))) as *mut i32))) != 0)) {
            (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(({ let __old = num_values; let __nv = (__old).wrapping_add(1); num_values = __nv; __old }) as isize)) = value;
            valid_input = ((1 as i32)) != 0;
        }
    }
    if (((!(valid_input))) || ((!((*((*(dsi_display)).panel)).panel_initialized)))) {
        kfree(((input) as *const core::ffi::c_void));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    let mut config_updated: bool = ((0 as i32)) != 0;
    if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_switch = ((1 as i32)) != 0;
        if (!(((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0)) {
            ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_feature_enable = ((0 as i32)) != 0;
            ret = mi_dsi_panel_update_mafr_status((*(dsi_display)).panel, (((&raw mut ((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi)) as *mut dsi_rect));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013mi-dsi-display:[%s] Inval Param!\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_debug_mafr\0".as_ptr()) as *const u8)) };
            }
            config_updated = ((0 as i32)) != 0;
        } else {
            ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_feature_enable = ((1 as i32)) != 0;
            config_updated = ((1 as i32)) != 0;
        }
    } else {
        ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_switch = ((0 as i32)) != 0;
        ((*((*(dsi_display)).panel)).mi_cfg).mafr_debug_feature_enable = ((0 as i32)) != 0;
        config_updated = ((0 as i32)) != 0;
    }
    if config_updated {
        ((*((*(dsi_display)).panel)).mi_cfg).first_mafr_framerate = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) } else { (1 as i32) })) as u32);
        ((*((*(dsi_display)).panel)).mi_cfg).second_mafr_framerate = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((2 as i32)) as isize)) } else { (120 as i32) })) as u32);
        ((*((*(dsi_display)).panel)).mi_cfg).third_mafr_framerate = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((3 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((3 as i32)) as isize)) } else { (1 as i32) })) as u32);
        (((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).y = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((4 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((4 as i32)) as isize)) } else { (0 as i32) })) as u16);
        (((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).h = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((5 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((5 as i32)) as isize)) } else { (3200 as i32) })) as u16);
        (((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).x = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((6 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((6 as i32)) as isize)) } else { (0 as i32) })) as u16);
        (((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi).w = (((if ((*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((7 as i32)) as isize))) != 0 { (*((((&raw mut (data_buf))) as *mut i32)).wrapping_offset(((7 as i32)) as isize)) } else { (1400 as i32) })) as u16);
        ret = mi_dsi_panel_update_mafr_status((*(dsi_display)).panel, (((&raw mut ((*((*(dsi_display)).panel)).mi_cfg).last_surface_view_roi)) as *mut dsi_rect));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013mi-dsi-display:[%s] Inval Param!\0".as_ptr()) as *const u8), ((b"mi_dsi_display_set_debug_mafr\0".as_ptr()) as *const u8)) };
        }
    }
    return ((ret) as i64);
}

