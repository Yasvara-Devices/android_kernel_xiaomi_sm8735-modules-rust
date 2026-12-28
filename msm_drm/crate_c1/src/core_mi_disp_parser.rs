// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_parser
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_parse_esd_gpio_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).esd_err_irq_gpio = of_get_named_gpio((((*(utils)).data) as *const device_node), ((b"mi,esd-err-irq-gpio\0".as_ptr()) as *const u8), (0 as i32));
    if gpio_is_valid((*(mi_cfg)).esd_err_irq_gpio) {
        (*(mi_cfg)).esd_err_irq = gpio_to_irq((((*(mi_cfg)).esd_err_irq_gpio) as u32));
        rc = gpio_request((((*(mi_cfg)).esd_err_irq_gpio) as u32), ((b"esd_err_irq_gpio\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013mi-disp-parse:[%s:%d] Failed to request esd irq gpio %d, rc=%d\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_esd_gpio_config\0".as_ptr()) as *const u8), (36 as i32), (*(mi_cfg)).esd_err_irq_gpio, rc) };
        } else {
            gpio_direction_input((((*(mi_cfg)).esd_err_irq_gpio) as u32));
        }
    } else {
        rc = ((22 as i32)).wrapping_neg();
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,esd-err-irq-gpio-flag\0".as_ptr()) as *const u8), (((((&raw mut (*(mi_cfg)).esd_err_irq_flags)) as *mut i32)) as *mut u32));
    if ((*(mi_cfg)).esd_err_irq_flags) != 0 {
        (0 as i32);
    }
    return rc;
}

// source line 51
unsafe extern "C" fn mi_dsi_panel_parse_round_corner_config(mut panel: *mut dsi_panel) {
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).ddic_round_corner_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,ddic-round-corner-enabled\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).ddic_round_corner_enabled {
        (0 as i32);
    }
}

// source line 62
unsafe extern "C" fn mi_dsi_panel_parse_flat_config(mut panel: *mut dsi_panel) {
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).flat_sync_te = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,flat-need-sync-te\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).flat_sync_te {
        (0 as i32);
    } else {
        (0 as i32);
    }
    (*(mi_cfg)).flatmode_default_on_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,flatmode-default-on-enabled\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).flatmode_default_on_enabled {
        (0 as i32);
    }
    (*(mi_cfg)).flat_update_flag = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,flat-update-flag\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).flat_update_flag {
        (0 as i32);
    } else {
        (0 as i32);
    }
}

// source line 91
unsafe extern "C" fn mi_dsi_panel_parse_dc_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    let mut string: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    (*(mi_cfg)).dc_feature_enable = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,dc-feature-enabled\0".as_ptr()) as *const u8));
    if (!((*(mi_cfg)).dc_feature_enable)) {
        (0 as i32);
        return rc;
    }
    (0 as i32);
    rc = (((*(utils)).read_string).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,dc-feature-type\0".as_ptr()) as *const u8), (((&raw mut (string))) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013mi-disp-parse:[%s:%d] mi,dc-feature-type not defined!\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_dc_config\0".as_ptr()) as *const u8), (108 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((strcmp(string, ((b"crc_skip_backlight\0".as_ptr()) as *const u8))) != 0)) {
        (*(mi_cfg)).dc_type = (((1 as i32)) as u32);
    } else {
        { {
}
_printk(((b"\x013mi-disp-parse:[%s:%d] No valid mi,dc-feature-type string\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_dc_config\0".as_ptr()) as *const u8), (114 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (0 as i32);
    (*(mi_cfg)).dc_update_flag = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,dc-update-flag\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).dc_update_flag {
        (0 as i32);
    } else {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-dc-threshold\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).dc_threshold)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).dc_threshold = (((440 as i32)) as u32);
        (0 as i32);
    } else {
        (0 as i32);
    }
    return rc;
}

// source line 140
unsafe extern "C" fn mi_dsi_panel_parse_gamma_read_config(mut panel: *mut dsi_panel) {
    let mut i: i32 = (0 as i32);
    let mut tmp: i32 = (0 as i32);
    let mut item_size: u64 = 0 as u64;
    let mut gamma_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    if ((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((3 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((1 as i32)) as u32))))) {
        gamma_ptr = qcom_smem_get(((((1 as i32)).wrapping_neg()) as u32), (((498 as i32)) as u32), (((&raw mut (item_size))) as *mut u64));
        if (((!(__kforge_is_err(((gamma_ptr) as *const core::ffi::c_void))))) && (((item_size) > ((0 as u64))))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: gamma data size %lu\n\0".as_ptr()) as *const u8), item_size);
            memcpy((((((&raw mut (*(mi_cfg)).gamma_rgb_param)) as *mut u8)) as *mut core::ffi::c_void), ((gamma_ptr) as *const core::ffi::c_void), item_size);
            {
                i = (1 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
                    if !(((((i) as u64)) < (item_size))) { break '__kf_loop_1; }
                    tmp = (((((((*((((&raw mut (*(mi_cfg)).gamma_rgb_param)) as *mut u8)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (*(mi_cfg)).gamma_rgb_param)) as *mut u8)).wrapping_offset((i) as isize))) as i32)));
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: gamma index %d = 0x%04X\n\0".as_ptr()) as *const u8), i, tmp);
                    if ((tmp) == ((0 as i32))) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: uefi read gamma data failed, use default param!\n\0".as_ptr()) as *const u8));
                        (*(mi_cfg)).read_gamma_success = ((0 as i32)) != 0;
                    } else {
                        (*(mi_cfg)).read_gamma_success = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
}

// source line 172
unsafe extern "C" fn mi_dsi_panel_parse_backlight_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,panel-on-dimming-delay\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).panel_on_dimming_delay)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).panel_on_dimming_delay = (0 as u32);
        (0 as i32);
    } else {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,doze-hbm-dbv-level\0".as_ptr()) as *const u8), (((((&raw mut (*(mi_cfg)).doze_hbm_dbv_level)) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).doze_hbm_dbv_level = (0 as i32);
        (0 as i32);
    } else {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,doze-lbm-dbv-level\0".as_ptr()) as *const u8), (((((&raw mut (*(mi_cfg)).doze_lbm_dbv_level)) as *mut i32)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).doze_lbm_dbv_level = (0 as i32);
        (0 as i32);
    } else {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,max-brightness-clone\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).max_brightness_clone)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).max_brightness_clone = (((16383 as i32)) as u32);
    }
    (0 as i32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,max-brightness-normal\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (rc) != 0 {
        ((*(panel)).bl_config).bl_normal_max = (0 as u32);
    } else {
        ((*(panel)).bl_config).bl_normal_max = val;
    }
    (0 as i32);
    (*(mi_cfg)).disable_ic_dimming = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,disable-ic-dimming-flag\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).disable_ic_dimming {
        (0 as i32);
    }
    (*(mi_cfg)).sf_set_doze_brightness = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,sf-set-doze-brightness\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).sf_set_doze_brightness {
        (0 as i32);
    }
    return rc;
}

// source line 259
unsafe extern "C" fn mi_dsi_panel_parse_lhbm_config(mut panel: *mut dsi_panel) {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut tmp: i32 = (0 as i32);
    let mut item_size: u64 = 0 as u64;
    let mut lhbm_ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).local_hbm_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,local-hbm-enabled\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).local_hbm_enabled {
        (0 as i32);
    }
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,local-hbm-ui-ready-delay-num-frame\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).lhbm_ui_ready_delay_frame)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).lhbm_ui_ready_delay_frame = (0 as u32);
    }
    (0 as i32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,local-hbm-update-with-hbm-mode-threshold\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).lhbm_hbm_mode_threshold)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).lhbm_hbm_mode_threshold = (((2047 as i32)) as u32);
    }
    (0 as i32);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,local-hbm-update-to-lbl-mode-threshold\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).lhbm_lbl_mode_threshold)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).lhbm_lbl_mode_threshold = (0 as u32);
    }
    (0 as i32);
    (*(mi_cfg)).need_fod_animal_in_normal = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,need-fod-animal-in-normal-enabled\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).need_fod_animal_in_normal {
        (0 as i32);
    }
    (*(mi_cfg)).lhbm_off_sync_te = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,lhbm-off-need-sync-te\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).lhbm_off_sync_te {
        (0 as i32);
    }
    if ((((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((7 as i32)) as u32)))) || (((mi_get_panel_id(((*(panel)).mi_cfg).mi_panel_id)) == ((((8 as i32)) as u32))))) {
        lhbm_ptr = qcom_smem_get(((((1 as i32)).wrapping_neg()) as u32), (((500 as i32)) as u32), (((&raw mut (item_size))) as *mut u64));
        if (((!(__kforge_is_err(((lhbm_ptr) as *const core::ffi::c_void))))) && (((item_size) > ((0 as u64))))) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: lhbm data size %zu\n\0".as_ptr()) as *const u8), item_size);
            memcpy((((((&raw mut (*(mi_cfg)).lhbm_rgb_param)) as *mut u8)) as *mut core::ffi::c_void), ((lhbm_ptr) as *const core::ffi::c_void), item_size);
            {
                i = (1 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((2 as i32)); i = __nv; __nv }; }
                    if !(((((i) as u64)) < (item_size))) { break '__kf_loop_1; }
                    tmp = (((((((*((((&raw mut (*(mi_cfg)).lhbm_rgb_param)) as *mut u8)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (*(mi_cfg)).lhbm_rgb_param)) as *mut u8)).wrapping_offset((i) as isize))) as i32)));
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: lhbm index %d = 0x%04X\n\0".as_ptr()) as *const u8), i, tmp);
                    if ((tmp) == ((0 as i32))) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-info]: uefi read lhbm data failed, use default param!\n\0".as_ptr()) as *const u8));
                        (*(mi_cfg)).read_lhbm_gamma_success = ((0 as i32)) != 0;
                    } else {
                        (*(mi_cfg)).read_lhbm_gamma_success = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
        }
    }
}

// source line 333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_parse_config(mut panel: *mut dsi_panel) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut utils: *mut dsi_parser_utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
    let mut mi_cfg: *mut mi_dsi_panel_cfg = (((&raw mut (*(panel)).mi_cfg)) as *mut mi_dsi_panel_cfg);
    (*(mi_cfg)).panel_build_id_read_needed = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,panel-build-id-read-needed\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).panel_build_id_read_needed {
        rc = dsi_panel_parse_build_id_read_config(panel);
        if (rc) != 0 {
            (*(mi_cfg)).panel_build_id_read_needed = ((0 as i32)) != 0;
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get panel build id read infos, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        }
    }
    rc = dsi_panel_parse_cell_id_read_config(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get panel cell id read infos, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        rc = (0 as i32);
    }
    rc = dsi_panel_parse_wp_reg_read_config(panel);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: [%s] failed to get panel wp read infos, rc=%d\n\0".as_ptr()) as *const u8), (*(panel)).name, rc);
        rc = (0 as i32);
    }
    (*(mi_cfg)).is_tddi_flag = ((0 as i32)) != 0;
    (*(mi_cfg)).panel_dead_flag = ((0 as i32)) != 0;
    (*(mi_cfg)).tddi_gesture_flag = ((0 as i32)) != 0;
    (*(mi_cfg)).is_tddi_flag = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,is-tddi-flag\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).is_tddi_flag {
        { {
}
_printk(((b"\x016mi-disp-parse:[%s:%d] panel is tddi\n\0".as_ptr()) as *const u8), ((b"mi_dsi_panel_parse_config\0".as_ptr()) as *const u8), (367 as i32)) };
    }
    mi_dsi_panel_parse_round_corner_config(panel);
    mi_dsi_panel_parse_lhbm_config(panel);
    mi_dsi_panel_parse_flat_config(panel);
    mi_dsi_panel_parse_dc_config(panel);
    mi_dsi_panel_parse_backlight_config(panel);
    mi_dsi_panel_parse_gamma_read_config(panel);
    rc = (((*(utils)).read_u32).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,panel-hbm-backlight-threshold\0".as_ptr()) as *const u8), (((&raw mut (*(mi_cfg)).hbm_backlight_threshold)) as *mut u32));
    if (rc) != 0 {
        (*(mi_cfg)).hbm_backlight_threshold = (((8192 as i32)) as u32);
    }
    (0 as i32);
    (*(mi_cfg)).count_hbm_by_backlight = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,panel-count-hbm-by-backlight-flag\0".as_ptr()) as *const u8));
    if (*(mi_cfg)).count_hbm_by_backlight {
        (0 as i32);
    }
    return rc;
}

