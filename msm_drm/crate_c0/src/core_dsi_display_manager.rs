// ===========================================================================
// LAYER 1: Module Core Logic — dsi_display_manager
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_display_manager.c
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
    pub static mut disp_mgr: dsi_display_manager = unsafe { core::mem::zeroed() };
}
use __globals::disp_mgr;

// source line 14
unsafe extern "C" fn display_manager_get_master() -> *mut dsi_display {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    {
        { { let __v: *mut list_head = (*((((&raw mut (disp_mgr).display_list)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (disp_mgr).display_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            display = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
            if (*(display)).is_master {
                return display;
            }
        }
    }
    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: master display not found\n\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
}

// source line 29
unsafe extern "C" fn display_manager_get_slave() -> *mut dsi_display {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    {
        { { let __v: *mut list_head = (*((((&raw mut (disp_mgr).display_list)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (disp_mgr).display_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            display = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
            if (!((*(display)).is_master)) {
                return display;
            }
        }
    }
    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: slave display not found\n\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
}

// source line 44
unsafe extern "C" fn dsi_display_manager_init() {
    if (!((disp_mgr).init)) {
        INIT_LIST_HEAD((((&raw mut (disp_mgr).display_list)) as *mut list_head));
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __mutex_init((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex), ((b"&disp_mgr.disp_mgr_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (disp_mgr).init = ((1 as i32)) != 0;
    }
}

// source line 53
unsafe extern "C" fn dsi_display_manager_view() {
    let mut pos: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    {
        { { let __v: *mut list_head = (*((((&raw mut (disp_mgr).display_list)) as *mut list_head))).next; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut list_head = tmp; pos = __v; __v }; { let __v: *mut list_head = (*(pos)).next; tmp = __v; __v } }; }
            if !((!((list_is_head(((pos) as *const list_head), (((((&raw mut (disp_mgr).display_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut display: *mut dsi_display = { {
}
(((((((pos) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dsi_display) };
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: display name: %s type: %s\n\0".as_ptr()) as *const u8), (*((*(display)).panel)).name, (*((*(display)).panel)).r#type);
        }
    }
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_manager_register(mut display: *mut dsi_display) {
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: no need of a mgr\n\0".as_ptr()) as *const u8));
        return;
    }
    ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl;
    dsi_display_manager_init();
    list_add((((&raw mut (*(display)).list)) as *mut list_head), (((&raw mut (disp_mgr).display_list)) as *mut list_head));
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: cell_index = %d\n\0".as_ptr()) as *const u8), (*(ctrl)).cell_index);
    if (((*(ctrl)).cell_index) == ((0 as u32))) {
        (*(display)).is_master = ((1 as i32)) != 0;
    }
    dsi_display_manager_view();
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_manager_unregister(mut display: *mut dsi_display) {
    let mut ctrl: *mut dsi_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_ctrl);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: no need of a mgr\n\0".as_ptr()) as *const u8));
        return;
    }
    ctrl = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).ctrl;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: cell_index = %d\n\0".as_ptr()) as *const u8), (*(ctrl)).cell_index);
    list_del((((&raw mut (*(display)).list)) as *mut list_head));
}

// source line 104
unsafe extern "C" fn dsi_display_mgr_phy_control_enable(mut display: *mut dsi_display, mut r#type: u32) -> i32 {
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut m_phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut display_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_error_display_get: {
        '__lbl_error: {
            '__lbl_error_ctrl_clk_off: {
                '__lbl_not_first_enable: {
                    ret = (0 as i32);
                    mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
                    phy = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).phy;
                    m_display = display_manager_get_master();
                    if (!(!(m_display).is_null())) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_error_display_get;
                    }
                    m_phy = ((*((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).phy;
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_enable\0".as_ptr()) as *const u8), (127 as i32), ((-1i128) as i32), (4369 as i32), r#type, (3235823343 as u32));
                    if (((*(phy)).sync_en_refcount) > ((0 as u32))) {
                        break '__lbl_not_first_enable;
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_enable\0".as_ptr()) as *const u8), (138 as i32), ((-1i128) as i32), (((*(display)).is_master) as i32), (*(phy)).sync_en_refcount, (*(m_phy)).sync_en_refcount, (3235823343 as u32));
                    if (*(display)).is_master {
                        if ((r#type) == ((0 as u32))) {
                            ret = dsi_display_phy_sw_reset(display);
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to reset master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                break '__lbl_error;
                            }
                            ret = dsi_display_phy_enable(display, (((1 as i32)) as u32));
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                break '__lbl_error;
                            }
                        } else {
                            if ((r#type) == ((((1 as i32)) as u32))) {
                                ret = dsi_display_phy_idle_on(display, (*(display)).clamp_enabled, (((1 as i32)) as u32));
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to phy_idle_on master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                    break '__lbl_error;
                                }
                            }
                        }
                    } else {
                        ret = dsi_display_clk_ctrl_nolock((*(m_display)).dsi_clk_handle, (((1 as i32)) as u32), (((1 as i32)) as u32));
                        if (ret) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable core clk on master, rc %d\n\0".as_ptr()) as *const u8), ret);
                            break '__lbl_error;
                        }
                        if ((!(m_display).is_null()) && ((((*(m_phy)).sync_en_refcount) == ((0 as u32))))) {
                            if (((*(m_phy)).dsi_phy_state) == ((0 as u32))) {
                                ret = dsi_display_phy_sw_reset(m_display);
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to reset master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                    break '__lbl_error_ctrl_clk_off;
                                }
                                memcpy((((((&raw mut ((*(m_display)).config).common_config)) as *mut dsi_host_common_cfg)) as *mut core::ffi::c_void), (((((&raw mut ((*(display)).config).common_config)) as *mut dsi_host_common_cfg)) as *const core::ffi::c_void), (100u64));
                                memcpy((((((&raw mut ((*(m_display)).config).lane_map)) as *mut dsi_lane_map)) as *mut core::ffi::c_void), (((((&raw mut ((*(display)).config).lane_map)) as *mut dsi_lane_map)) as *const core::ffi::c_void), (8u64));
                                {
                                    i = (0 as i32);
                                    let mut __kf_first_1: bool = true;
                                    '__kf_loop_1: loop {
                                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                        if !(((((((i) as u32)) < ((*(m_display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_1; }
                                        display_ctrl = (((((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                                        if (!(!(display_ctrl).is_null())) {
                                            continue '__kf_loop_1;
                                        }
                                        dsi_phy_update_phy_timings((*(display_ctrl)).phy, (((&raw mut (*(display)).config)) as *mut dsi_host_config), ((0 as i32)) != 0);
                                    }
                                }
                                ret = dsi_display_phy_enable(m_display, (((1 as i32)) as u32));
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                    dsi_display_clk_ctrl_nolock((*(m_display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
                                    break '__lbl_error_ctrl_clk_off;
                                }
                            } else {
                                ret = dsi_display_phy_idle_on(m_display, (*(display)).clamp_enabled, (((1 as i32)) as u32));
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to idle on master, rc %d\n\0".as_ptr()) as *const u8), ret);
                                    break '__lbl_error_ctrl_clk_off;
                                }
                            }
                        }
                        if ((r#type) == ((0 as u32))) {
                            ret = dsi_display_phy_sw_reset(display);
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to reset slave, rc %d\n\0".as_ptr()) as *const u8), ret);
                                break '__lbl_error_ctrl_clk_off;
                            }
                            ret = dsi_display_phy_enable(display, (((2 as i32)) as u32));
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to enable slave, rc %d\n\0".as_ptr()) as *const u8), ret);
                                break '__lbl_error_ctrl_clk_off;
                            }
                        } else {
                            if ((r#type) == ((((1 as i32)) as u32))) {
                                ret = dsi_display_phy_idle_on(display, (*(display)).clamp_enabled, (((2 as i32)) as u32));
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: error phy_idle_on slave phy, rc %d\n\0".as_ptr()) as *const u8), ret);
                                    break '__lbl_error_ctrl_clk_off;
                                }
                            }
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((((i) as u32)) < ((*(display)).ctrl_count))) && (((i) < ((2 as i32)))))) { break '__kf_loop_2; }
                                display_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset((i) as isize))) as *mut dsi_display_ctrl);
                                if (!(!(display_ctrl).is_null())) {
                                    continue '__kf_loop_2;
                                }
                                ret = dsi_pll_program_slave((*((*(display_ctrl)).phy)).pll, is_skip_op_required(display));
                                if (ret) != 0 {
                                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to program slave %d\n\0".as_ptr()) as *const u8), ret);
                                    break '__lbl_error_ctrl_clk_off;
                                }
                            }
                        }
                    }
                } // label: not_first_enable
                if (!((*(display)).is_master)) {
                    { let __lp = ((&raw mut (*(m_phy)).sync_en_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
                { let __lp = ((&raw mut (*(phy)).sync_en_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                break '__lbl_error;
            } // label: error_ctrl_clk_off
            dsi_display_clk_ctrl_nolock((*(m_display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
        } // label: error
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: master: %d phy ref_cnt = %d m_phy ref_cnt = %d\n\0".as_ptr()) as *const u8), (((*(display)).is_master) as i32), (*(phy)).sync_en_refcount, (*(m_phy)).sync_en_refcount);
    } // label: error_display_get
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_enable\0".as_ptr()) as *const u8), (291 as i32), ((-1i128) as i32), (8738 as i32), r#type, (3235823343 as u32));
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 298
unsafe extern "C" fn dsi_display_mgr_phy_control_disable(mut display: *mut dsi_display, mut r#type: u32) -> i32 {
    let mut m_phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut s_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut s_phy: *mut msm_dsi_phy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_dsi_phy);
    let mut ret: i32 = 0 as i32;
    '__lbl_error_display_get: {
        '__lbl_not_last_disable: {
            ret = (0 as i32);
            mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            m_display = display_manager_get_master();
            s_display = display_manager_get_slave();
            if (((!(!(m_display).is_null()))) || ((!(!(s_display).is_null())))) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error_display_get;
            }
            phy = ((*((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).phy;
            m_phy = ((*((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).phy;
            s_phy = ((*((((&raw mut (*(s_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((0 as i32)) as isize))).phy;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_disable\0".as_ptr()) as *const u8), (322 as i32), ((-1i128) as i32), (4369 as i32), r#type, (3235823343 as u32));
            { let __lp = ((&raw mut (*(phy)).sync_en_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (!((*(display)).is_master)) {
                { let __lp = ((&raw mut (*(m_phy)).sync_en_refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_disable\0".as_ptr()) as *const u8), (330 as i32), ((-1i128) as i32), (((*(display)).is_master) as i32), (*(phy)).sync_en_refcount, (*(m_phy)).sync_en_refcount, (3235823343 as u32));
            if (((*(phy)).sync_en_refcount) > ((0 as u32))) {
                break '__lbl_not_last_disable;
            }
            if (!((*(display)).is_master)) {
                if ((r#type) == ((0 as u32))) {
                    ret = dsi_display_phy_disable(display);
                    if (ret) != 0 {
                        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable slave, rc %d\n\0".as_ptr()) as *const u8), ret);
                    }
                    if (!((*((*(m_display)).panel)).panel_initialized)) {
                        ret = dsi_display_phy_disable(m_display);
                        if (ret) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable master, rc %d\n\0".as_ptr()) as *const u8), ret);
                        }
                    }
                } else {
                    if ((r#type) == ((((1 as i32)) as u32))) {
                        ret = dsi_display_phy_idle_off(display);
                        if (ret) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable slave%d\n\0".as_ptr()) as *const u8), ret);
                        }
                        if (((*(m_phy)).sync_en_refcount) == ((0 as u32))) {
                            ret = dsi_display_phy_idle_off(m_display);
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to phy_idle_off master, rc %d\n\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
                ret = dsi_display_clk_ctrl_nolock((*(m_display)).dsi_clk_handle, (((1 as i32)) as u32), (0 as u32));
                if (ret) != 0 {
                    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable core clk on master, rc %d\n\0".as_ptr()) as *const u8), ret);
                }
            } else {
                if (((*(s_phy)).sync_en_refcount) == ((0 as u32))) {
                    if ((r#type) == ((0 as u32))) {
                        ret = dsi_display_phy_disable(display);
                        if (ret) != 0 {
                            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable master, rc %d\n\0".as_ptr()) as *const u8), ret);
                        }
                    } else {
                        if ((r#type) == ((((1 as i32)) as u32))) {
                            ret = dsi_display_phy_idle_off(display);
                            if (ret) != 0 {
                                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: failed to disable master, rc %d\n\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
            }
        } // label: not_last_disable
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: master: %d phy ref_cnt = %d m_phy ref_cnt = %d\n\0".as_ptr()) as *const u8), (((*(display)).is_master) as i32), (*(phy)).sync_en_refcount, (*(m_phy)).sync_en_refcount);
    } // label: error_display_get
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_control_disable\0".as_ptr()) as *const u8), (394 as i32), ((-1i128) as i32), (8738 as i32), r#type, (3235823343 as u32));
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 401
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_enable(mut display: *mut dsi_display) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut m_src: u32 = (((if (((*(display)).ctrl_count) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        ret = dsi_display_phy_sw_reset(display);
        if (!((ret) != 0)) {
            return dsi_display_phy_enable(display, m_src);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_enable\0".as_ptr()) as *const u8), (415 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    ret = dsi_display_mgr_phy_control_enable(display, (0 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_enable\0".as_ptr()) as *const u8), (419 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_disable(mut display: *mut dsi_display) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        return dsi_display_phy_disable(display);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_disable\0".as_ptr()) as *const u8), (431 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    ret = dsi_display_mgr_phy_control_disable(display, (0 as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_disable\0".as_ptr()) as *const u8), (435 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_idle_off(mut display: *mut dsi_display) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        return dsi_display_phy_idle_off(display);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_idle_off\0".as_ptr()) as *const u8), (447 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    ret = dsi_display_mgr_phy_control_disable(display, (((1 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_idle_off\0".as_ptr()) as *const u8), (451 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_idle_on(mut display: *mut dsi_display) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!((*((*(display)).panel)).ctl_op_sync)) {
        return dsi_display_phy_idle_on(display, (*(display)).clamp_enabled, (0 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_idle_on\0".as_ptr()) as *const u8), (465 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    ret = dsi_display_mgr_phy_control_enable(display, (((1 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dsi_display_mgr_phy_idle_on\0".as_ptr()) as *const u8), (469 as i32), ((-1i128) as i32), (8738 as i32), (3235823343 as u32));
    return ret;
}

// source line 474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_configure(mut r#priv: *mut core::ffi::c_void, mut commit: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut c_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut pll_res: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    '__lbl_not_first_configure: {
        rc = (0 as i32);
        display = ((r#priv) as *mut dsi_display);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*((*(display)).panel)).ctl_op_sync)) {
            return dsi_display_phy_configure(r#priv, commit);
        }
        mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
        m_display = display_manager_get_master();
        if (!(!(m_display).is_null())) {
            mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        m_ctrl = (((((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        c_ctrl = (((((((&raw mut (*(display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        pll_res = (*((*(m_ctrl)).phy)).pll;
        if (!(!(pll_res).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PLL res not found\n\0".as_ptr()) as *const u8), (*(display)).name);
            mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(pll_res)).refcount) > ((0 as u32))) {
            break '__lbl_not_first_configure;
        }
        ((*((*(m_ctrl)).ctrl)).clk_freq).byte_clk_rate = ((*((*(c_ctrl)).ctrl)).clk_freq).byte_clk_rate;
        ((*((*(m_ctrl)).ctrl)).clk_freq).pix_clk_rate = ((*((*(c_ctrl)).ctrl)).clk_freq).pix_clk_rate;
        rc = dsi_display_phy_configure(((m_display) as *mut core::ffi::c_void), commit);
    } // label: not_first_configure
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_phy_pll_toggle(mut r#priv: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut pll_res: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    '__lbl_error_display_get: {
        rc = (0 as i32);
        display = ((r#priv) as *mut dsi_display);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*((*(display)).panel)).ctl_op_sync)) {
            if enable {
                dsi_display_phy_pll_toggle(r#priv, enable);
                rc = dsi_display_set_clk_src(display, ((0 as i32)) != 0);
            } else {
                dsi_display_set_clk_src(display, ((1 as i32)) != 0);
                rc = dsi_display_phy_pll_toggle(r#priv, enable);
            }
            return rc;
        }
        mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
        m_display = display_manager_get_master();
        if (!(!(m_display).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error_display_get;
        }
        m_ctrl = (((((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        pll_res = (*((*(m_ctrl)).phy)).pll;
        if (!(!(pll_res).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PLL res not found\n\0".as_ptr()) as *const u8), (*(display)).name);
            mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        if enable {
            if (((*(pll_res)).refcount) == ((0 as u32))) {
                dsi_display_phy_pll_toggle(((m_display) as *mut core::ffi::c_void), enable);
            }
            dsi_display_set_clk_src(display, ((0 as i32)) != 0);
            { let __lp = ((&raw mut (*(pll_res)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            if (((*(pll_res)).refcount) == ((0 as u32))) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: unbalanced pll refcount\n\0".as_ptr()) as *const u8));
            } else {
                { let __lp = ((&raw mut (*(pll_res)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                dsi_display_set_clk_src(display, ((1 as i32)) != 0);
                if (((*(pll_res)).refcount) == ((0 as u32))) {
                    dsi_display_phy_pll_toggle(((m_display) as *mut core::ffi::c_void), enable);
                }
            }
        }
    } // label: error_display_get
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_panel_pre_prepare(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut s_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    '__lbl_done: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*((*(display)).panel)).ctl_op_sync)) {
            return dsi_panel_pre_prepare((*(display)).panel);
        }
        mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
        if (*((*(display)).panel)).powered {
            break '__lbl_done;
        }
        m_display = display_manager_get_master();
        s_display = display_manager_get_slave();
        if (((!(!(m_display).is_null()))) || ((!(!(s_display).is_null())))) {
            mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
        rc = dsi_panel_pre_prepare((*(m_display)).panel);
        if (rc) != 0 {
            mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
            return rc;
        }
        (*((*(m_display)).panel)).powered = ((1 as i32)) != 0;
        (*((*(s_display)).panel)).powered = ((1 as i32)) != 0;
    } // label: done
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_mgr_panel_post_unprepare(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut s_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    '__lbl_error_display_get: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (*(display)).twm_enabled {
            return rc;
        }
        if (!((*((*(display)).panel)).ctl_op_sync)) {
            return dsi_panel_post_unprepare((*(display)).panel);
        }
        mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
        m_display = display_manager_get_master();
        s_display = display_manager_get_slave();
        if (((!(!(m_display).is_null()))) || ((!(!(s_display).is_null())))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error_display_get;
        }
        (*((*(display)).panel)).powered = ((0 as i32)) != 0;
        if (((!((*((*(m_display)).panel)).powered))) && ((!((*((*(s_display)).panel)).powered)))) {
            rc = dsi_panel_post_unprepare((*(m_display)).panel);
        }
    } // label: error_display_get
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 692
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_display_config_mgr_for_cont_splash(mut display: *mut dsi_display) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut m_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut m_ctrl: *mut dsi_display_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display_ctrl);
    let mut pll_res: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    '__lbl_error: {
        rc = (0 as i32);
        if (!(!(display).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: invalid arguments\n\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*((*(display)).panel)).ctl_op_sync)) {
            return (0 as i32);
        }
        mutex_lock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
        m_display = display_manager_get_master();
        if (!(!(m_display).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        m_ctrl = (((((((&raw mut (*(m_display)).ctrl)) as *mut dsi_display_ctrl)).wrapping_offset(((*(m_display)).clk_master_idx) as isize))) as *mut dsi_display_ctrl);
        pll_res = (*((*(m_ctrl)).phy)).pll;
        if (!(!(pll_res).is_null())) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] PLL res not found\n\0".as_ptr()) as *const u8), (*(display)).name);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = ((&raw mut (*(pll_res)).refcount)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*((*(display)).panel)).powered = ((1 as i32)) != 0;
    } // label: error
    mutex_unlock((((&raw mut (disp_mgr).disp_mgr_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

