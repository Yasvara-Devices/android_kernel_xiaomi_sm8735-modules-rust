// ===========================================================================
// LAYER 1: Module Core Logic — mi_sde_connector
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_sde_connector.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 27
unsafe extern "C" fn mi_esd_err_irq_handle(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut c_conn: *mut sde_connector = ((data) as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut power_mode: i32 = 0 as i32;
    if (((!(!(c_conn).is_null()))) || ((!(!((*(c_conn)).display).is_null())))) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid c_conn/display\n\0".as_ptr()) as *const u8), ((b"mi_esd_err_irq_handle\0".as_ptr()) as *const u8), (35 as i32)) };
        return (((1 as i32)) as u32);
    }
    if (((*(c_conn)).connector_type) == ((16 as i32))) {
        display = (((*(c_conn)).display) as *mut dsi_display);
        if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid display/panel\n\0".as_ptr()) as *const u8), ((b"mi_esd_err_irq_handle\0".as_ptr()) as *const u8), (42 as i32)) };
            return (((1 as i32)) as u32);
        }
        (0 as i32);
        dsi_panel_acquire_panel_lock((*(display)).panel);
        mi_dsi_panel_esd_irq_ctrl_locked((*(display)).panel, ((0 as i32)) != 0);
        if (!(dsi_panel_initialized((*(display)).panel))) {
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] %s display panel not initialized!\n\0".as_ptr()) as *const u8), ((b"mi_esd_err_irq_handle\0".as_ptr()) as *const u8), (54 as i32), (*(display)).display_type) };
            dsi_panel_release_panel_lock((*(display)).panel);
            return (((1 as i32)) as u32);
        }
        if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            (0 as i32);
            dsi_panel_release_panel_lock((*(display)).panel);
            return (((1 as i32)) as u32);
        }
        if (!((*(c_conn)).panel_dead)) {
            atomic_set((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t), (1 as i32));
        } else {
            (0 as i32);
            dsi_panel_release_panel_lock((*(display)).panel);
            return (((1 as i32)) as u32);
        }
        power_mode = (*((*(display)).panel)).power_mode;
        (0 as i32);
        dsi_panel_release_panel_lock((*(display)).panel);
        if ((((power_mode) == ((0 as i32)))) || (((power_mode) == ((1 as i32))))) {
            _sde_connector_report_panel_dead(c_conn, ((0 as i32)) != 0);
        } else {
            (*(c_conn)).panel_dead = ((1 as i32)) != 0;
            (event).r#type = (2147483654 as u32);
            (event).length = (((1u64)) as u32);
            msm_mode_object_event_notify((((&raw mut ((*(c_conn)).base).base)) as *mut drm_mode_object), ((*(c_conn)).base).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (*(c_conn)).panel_dead)) as *mut bool)) as *mut u8));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"mi_esd_err_irq_handle\0".as_ptr()) as *const u8), (98 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] %s display esd irq check failed report PANEL_DEAD conn_id: %d enc_id: %d\n\0".as_ptr()) as *const u8), ((b"mi_esd_err_irq_handle\0".as_ptr()) as *const u8), (102 as i32), (*(display)).display_type, (((*(c_conn)).base).base).id, ((*((*(c_conn)).encoder)).base).id) };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_connector_register_esd_irq(mut c_conn: *mut sde_connector) -> i32 {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    if (((!(!(c_conn).is_null()))) || ((!(!((*(c_conn)).display).is_null())))) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid c_conn/display\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_register_esd_irq\0".as_ptr()) as *const u8), (115 as i32)) };
        return (0 as i32);
    }
    if (((*(c_conn)).connector_type) == ((16 as i32))) {
        display = (((*(c_conn)).display) as *mut dsi_display);
        if (((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null())))) {
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid display/panel\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_register_esd_irq\0".as_ptr()) as *const u8), (123 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((*((*(display)).panel)).mi_cfg).esd_err_irq_gpio) > ((0 as i32))) {
            rc = request_threaded_irq(((((*((*(display)).panel)).mi_cfg).esd_err_irq) as u32), (Option::<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>::None), Some(mi_esd_err_irq_handle), ((((*((*(display)).panel)).mi_cfg).esd_err_irq_flags) as u64), ((b"esd_err_irq\0".as_ptr()) as *const u8), ((c_conn) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] %s display register esd irq failed\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_register_esd_irq\0".as_ptr()) as *const u8), (135 as i32), (*(display)).display_type) };
            } else {
                (0 as i32);
                disable_irq(((((*((*(display)).panel)).mi_cfg).esd_err_irq) as u32));
            }
        }
    }
    return rc;
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_connector_flat_fence(mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mi_dsi_panel_cfg);
    let mut flat_mode_val: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid connector ptr\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_flat_fence\0".as_ptr()) as *const u8), (234 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_conn)).connector_type) != ((16 as i32))) {
        return (0 as i32);
    }
    dsi_display = (((*(c_conn)).display) as *mut dsi_display);
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid display/panel ptr\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_flat_fence\0".as_ptr()) as *const u8), (245 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((mi_get_disp_id((*(dsi_display)).display_type)) != ((0 as i32)))) && (((mi_get_disp_id((*(dsi_display)).display_type)) != ((1 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    mi_cfg = (((&raw mut (*((*(dsi_display)).panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if (*(mi_cfg)).flat_sync_te {
        dsi_panel_acquire_panel_lock((*(dsi_display)).panel);
        flat_mode_val = (*((((&raw mut (*(mi_cfg)).feature_val)) as *mut i32)).wrapping_offset(((6 as i32)) as isize));
        if ((flat_mode_val) != (((*(mi_cfg)).flat_cfg).cur_flat_state)) {
            if ((flat_mode_val) == ((1 as i32))) {
                sde_encoder_wait_for_event((*(c_conn)).encoder, (((2 as i32)) as u32));
                dsi_panel_tx_cmd_set((*(dsi_display)).panel, (((51 as i32)) as u32), ((0 as i32)) != 0);
                (0 as i32);
            } else {
                sde_encoder_wait_for_event((*(c_conn)).encoder, (((2 as i32)) as u32));
                dsi_panel_tx_cmd_set((*(dsi_display)).panel, (((52 as i32)) as u32), ((0 as i32)) != 0);
                (0 as i32);
            }
            mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(dsi_display)).display_type), (((12 as i32)) as u32), (((4u64)) as u32), ((flat_mode_val) as u64));
            ((*(mi_cfg)).flat_cfg).cur_flat_state = flat_mode_val;
        }
        dsi_panel_release_panel_lock((*(dsi_display)).panel);
    }
    return rc;
}

// source line 288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_connector_state_get_mi_mode_info(mut conn_state: *mut drm_connector_state, mut mode_info: *mut mi_mode_info) -> i32 {
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((!(!(conn_state).is_null()))) || ((!(!(mode_info).is_null())))) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] [sde error]Invalid arguments\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_state_get_mi_mode_info\0".as_ptr()) as *const u8), (294 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    memcpy(((mode_info) as *mut core::ffi::c_void), (((((&raw mut ((*(sde_conn_state)).mode_info).mi_mode_info)) as *mut mi_mode_info)) as *const core::ffi::c_void), (16u64));
    return (0 as i32);
}

// source line 305
unsafe extern "C" fn mi_sde_connector_populate_mi_mode_info(mut conn: *mut drm_connector, mut info: *mut sde_kms_info) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut drm_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut rc: i32 = (0 as i32);
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!((((*(c_conn)).ops).get_mode_info).is_some())) {
        { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] conn%d get_mode_info not defined\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_populate_mi_mode_info\0".as_ptr()) as *const u8), (316 as i32), (((*(c_conn)).base).base).id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        drm_mode = { {
}
((((((((*((((&raw mut (*(conn)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(drm_mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; drm_mode = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(conn)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            memset((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (0 as i32), (928u64));
            rc = sde_connector_get_mode_info((((&raw mut (*(c_conn)).base)) as *mut drm_connector), ((drm_mode) as *const drm_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (mode_info))) as *mut msm_mode_info));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] conn%d failed to get mode info for mode %s\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_populate_mi_mode_info\0".as_ptr()) as *const u8), (328 as i32), (((*(c_conn)).base).base).id, (((&raw mut (*(drm_mode)).name)) as *mut u8)) };
                continue '__kf_loop_1;
            }
            sde_kms_info_add_keystr(info, ((b"mode_name\0".as_ptr()) as *const u8), (((((&raw mut (*(drm_mode)).name)) as *mut u8)) as *const u8));
            sde_kms_info_add_keyint(info, ((b"timing_refresh_rate\0".as_ptr()) as *const u8), ((((mode_info).mi_mode_info).timing_refresh_rate) as i64));
            sde_kms_info_add_keyint(info, ((b"ddic_mode\0".as_ptr()) as *const u8), ((((mode_info).mi_mode_info).ddic_mode) as i64));
            sde_kms_info_add_keyint(info, ((b"sf_refresh_rate\0".as_ptr()) as *const u8), ((((mode_info).mi_mode_info).sf_refresh_rate) as i64));
            sde_kms_info_add_keyint(info, ((b"ddic_min_refresh_rate\0".as_ptr()) as *const u8), ((((mode_info).mi_mode_info).ddic_min_refresh_rate) as i64));
        }
    }
    return rc;
}

// source line 349
unsafe extern "C" fn mi_sde_connector_set_blob_data(mut conn: *mut drm_connector, mut prop_id: u32) -> i32 {
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut blob: *mut *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property_blob);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
        blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property_blob);
        rc = (0 as i32);
        c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!(c_conn).is_null())) {
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] invalid argument\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_set_blob_data\0".as_ptr()) as *const u8), (359 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((16396u64));
    {
    }
} else {
    _res = vzalloc_noprof((16396u64));
}
_res } }) as *mut sde_kms_info);
        if (!(!(info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        sde_kms_info_reset(info);
        match ((prop_id) as i128) {
            10 => '__kf_sw_1: {
                rc = mi_sde_connector_populate_mi_mode_info(conn, info);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] conn%d mode info population failed, %d\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_set_blob_data\0".as_ptr()) as *const u8), (374 as i32), (((*(c_conn)).base).base).id, rc) };
                    break '__lbl_exit;
                }
                blob = (((&raw mut (*(c_conn)).blob_mi_mode_info)) as *mut *mut drm_property_blob);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] conn%d invalid prop_id: %d\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_set_blob_data\0".as_ptr()) as *const u8), (381 as i32), (((*(c_conn)).base).base).id, prop_id) };
                break '__lbl_exit;
            },
        }
        msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), blob, (((if !(info).is_null() { (((&raw mut (*(info)).data)) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) })) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), prop_id);
    } // label: exit
    vfree(((info) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 394
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_sde_connector_install_properties(mut c_conn: *mut sde_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(c_conn)).connector_type) == ((16 as i32))) {
        msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"mi_mode_info\0".as_ptr()) as *const u8), (4 as i32), (((10 as i32)) as u32));
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"mi_mafr_info\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((11 as i32)) as u32));
        rc = mi_sde_connector_set_blob_data((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((10 as i32)) as u32));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi_sde_connector:[%s:%d] conn%d failed to setup connector info, rc = %d\n\0".as_ptr()) as *const u8), ((b"mi_sde_connector_install_properties\0".as_ptr()) as *const u8), (413 as i32), (((*(c_conn)).base).base).id, rc) };
            return rc;
        }
    }
    return rc;
}

