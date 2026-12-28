// ===========================================================================
// LAYER 1: Module Core Logic — mi_disp_flatmode
// Source: qcom/opensource/display-drivers/msm/mi_disp/mi_disp_flatmode.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
unsafe extern "C" fn mi_disp_parse_flatmode_status_len(mut utils: *mut dsi_parser_utils, mut prop_key: *mut u8, mut target: *mut *mut u32, mut cmd_cnt: u32) -> bool {
    let mut tmp: i32 = 0 as i32;
    if (!(!((((*(utils)).find_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((prop_key) as *const u8), (((&raw mut (tmp))) as *mut i32))).is_null())) {
        return ((0 as i32)) != 0;
    }
    { let __old = tmp; let __nv = { let __b: i32 = (((4u64)) as i32); if __b == 0 || (__old == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __old / __b }; tmp = __nv; __nv };
    if ((((tmp) as u32)) != (cmd_cnt)) {
        { {
}
_printk(((b"\x013request property(%d) do not match cmd count(%d)\n\0".as_ptr()) as *const u8), tmp, cmd_cnt) };
        return ((0 as i32)) != 0;
    }
    (*(target)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((tmp) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((tmp) as u64), (4u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
    if IS_ERR_OR_NULL((((*(target))) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013Error allocating memory for property\n\0".as_ptr()) as *const u8)) };
        return ((0 as i32)) != 0;
    }
    if ((((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((prop_key) as *const u8), (*(target)), ((tmp) as u64))) != 0 {
        { {
}
_printk(((b"\x013cannot get values from dts\n\0".as_ptr()) as *const u8)) };
        kfree((((*(target))) as *const core::ffi::c_void));
        (*(target)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 45
unsafe extern "C" fn mi_dsi_panel_parse_flatmode_configs(mut panel: *mut dsi_panel, mut config: *mut mi_panel_flatmode_config) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut tmp: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut status_len: u32 = 0 as u32;
    let mut data: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut utils: *mut dsi_parser_utils = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_parser_utils);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_error1: {
            '__lbl_error2: {
                '__lbl_error3: {
                    '__lbl_error4: {
                        '__lbl_error5: {
                            rc = (0 as i32);
                            if (((!(!(panel).is_null()))) || ((!(!(config).is_null())))) {
                                { {
}
_printk(((b"\x013invalid param!\n\0".as_ptr()) as *const u8)) };
                                rc = ((11 as i32)).wrapping_neg();
                                return rc;
                            }
                            utils = (((&raw mut (*(panel)).utils)) as *mut dsi_parser_utils);
                            (*(config)).flatmode_check_enabled = (((*(utils)).read_bool).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,flatmode-status-check-enabled\0".as_ptr()) as *const u8));
                            if (!((*(config)).flatmode_check_enabled)) {
                                break '__lbl_error;
                            }
                            dsi_panel_parse_cmd_sets_sub((((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set), (((77 as i32)) as u32), utils);
                            if (!((((*(config)).offset_cmd).count) != 0)) {
                                (0 as i32);
                            }
                            dsi_panel_parse_cmd_sets_sub((((&raw mut (*(config)).status_cmd)) as *mut dsi_panel_cmd_set), (((76 as i32)) as u32), utils);
                            if (!((((*(config)).status_cmd).count) != 0)) {
                                { {
}
_printk(((b"\x013flat mode status command parsing failed\n\0".as_ptr()) as *const u8)) };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_error;
                            }
                            if (!(mi_disp_parse_flatmode_status_len(utils, ((b"mi,mdss-dsi-panel-flatmode-status-read-length\0".as_ptr()) as *mut u8), (((&raw mut (*(config)).status_cmds_rlen)) as *mut *mut u32), ((*(config)).status_cmd).count))) {
                                { {
}
_printk(((b"\x013Invalid flat mode status read length\n\0".as_ptr()) as *const u8)) };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_error1;
                            }
                            status_len = (0 as u32);
                            {
                                i = (0 as u32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                                    if !(((i) < (((*(config)).status_cmd).count))) { break '__kf_loop_1; }
                                    { let __old = status_len; let __nv = __old.wrapping_add((*((*(config)).status_cmds_rlen).wrapping_offset((i) as isize))); status_len = __nv; __nv };
                                }
                            }
                            if (!((status_len) != 0)) {
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_error2;
                            }
                            data = (((*(utils)).find_property).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-flatmode-on-status-value\0".as_ptr()) as *const u8), (((((&raw mut (tmp))) as *mut u32)) as *mut i32));
                            { let __old = tmp; let __nv = { let __b: u32 = (((4u64)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; tmp = __nv; __nv };
                            if (((((IS_ERR_OR_NULL(((data) as *const core::ffi::c_void))) as i32)) != 0) || (((tmp) != (status_len)))) {
                                { {
}
_printk(((b"\x013error parse panel-status-value\n\0".as_ptr()) as *const u8)) };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_error2;
                            }
                            (*(config)).status_value = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((status_len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4u64)).wrapping_mul(((status_len) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
                            if (!(!((*(config)).status_value).is_null())) {
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_error2;
                            }
                            (*(config)).return_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((status_len) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((status_len) as u64), (1u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                            if (!(!((*(config)).return_buf).is_null())) {
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_error3;
                            }
                            (*(config)).status_buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((256 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
                            if (!(!((*(config)).status_buf).is_null())) {
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_error4;
                            }
                            rc = (((*(utils)).read_u32_array).unwrap_unchecked())((((*(utils)).data) as *const device_node), ((b"mi,mdss-dsi-panel-flatmode-on-status-value\0".as_ptr()) as *const u8), (*(config)).status_value, ((status_len) as u64));
                            if (rc) != 0 {
                                { {
}
_printk(((b"\x013error reading flat mode status values\n\0".as_ptr()) as *const u8)) };
                                memset((((*(config)).status_value) as *mut core::ffi::c_void), (0 as i32), ((status_len) as u64));
                                break '__lbl_error5;
                            }
                            dsi_panel_parse_cmd_sets_sub((((&raw mut (*(config)).offset_end_cmd)) as *mut dsi_panel_cmd_set), (((78 as i32)) as u32), utils);
                            if (!((((*(config)).offset_end_cmd).count) != 0)) {
                                (0 as i32);
                            }
                            return rc;
                        } // label: error5
                        kfree((((*(config)).status_buf) as *const core::ffi::c_void));
                    } // label: error4
                    kfree((((*(config)).return_buf) as *const core::ffi::c_void));
                } // label: error3
                kfree((((*(config)).status_value) as *const core::ffi::c_void));
            } // label: error2
            kfree((((*(config)).status_cmds_rlen) as *const core::ffi::c_void));
        } // label: error1
        dsi_panel_destroy_cmd_packets((((&raw mut (*(config)).status_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_dealloc_cmd_packets((((&raw mut (*(config)).status_cmd)) as *mut dsi_panel_cmd_set));
    } // label: error
    dsi_panel_destroy_cmd_packets((((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set));
    dsi_panel_dealloc_cmd_packets((((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set));
    (*(config)).flatmode_check_enabled = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 160
unsafe extern "C" fn mi_dsi_panel_flatmode_freemem(mut config: *mut mi_panel_flatmode_config) {
    if ((!(config).is_null()) && (((((*(config)).flatmode_check_enabled) as i32)) != 0)) {
        dsi_panel_destroy_cmd_packets((((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_dealloc_cmd_packets((((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_destroy_cmd_packets((((&raw mut (*(config)).status_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_dealloc_cmd_packets((((&raw mut (*(config)).status_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_destroy_cmd_packets((((&raw mut (*(config)).offset_end_cmd)) as *mut dsi_panel_cmd_set));
        dsi_panel_dealloc_cmd_packets((((&raw mut (*(config)).offset_end_cmd)) as *mut dsi_panel_cmd_set));
        kfree((((*(config)).status_buf) as *const core::ffi::c_void));
        kfree((((*(config)).return_buf) as *const core::ffi::c_void));
        kfree((((*(config)).status_value) as *const core::ffi::c_void));
        kfree((((*(config)).status_cmds_rlen) as *const core::ffi::c_void));
    }
}

// source line 179
unsafe extern "C" fn mi_flatmode_write_offset_cmd(mut display: *mut dsi_display, mut config: *mut mi_panel_flatmode_config, mut is_end: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmd_sets: *mut dsi_panel_cmd_set = (((&raw mut (*(config)).offset_cmd)) as *mut dsi_panel_cmd_set);
    if is_end {
        cmd_sets = (((&raw mut (*(config)).offset_end_cmd)) as *mut dsi_panel_cmd_set);
    }
    if (((*(cmd_sets)).count) != ((0 as u32))) {
        rc = mi_dsi_display_cmd_write(display, cmd_sets);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013send flatmode cmd failed!\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
}

// source line 197
unsafe extern "C" fn mi_flatmode_validate_status(mut display: *mut dsi_display, mut config: *mut mi_panel_flatmode_config) -> bool {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut lenp: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut cmds: *mut dsi_cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_cmd_desc);
    let mut flags: u16 = 0 as u16;
    '__lbl_error: {
        count = (0 as i32);
        start = (0 as i32);
        len = (0 as i32);
        flags = (0 as u16);
        lenp = (((*(config)).status_cmds_rlen) as *mut i32);
        count = ((((*(config)).status_cmd).count) as i32);
        cmds = ((*(config)).status_cmd).cmds;
        memset((((*(config)).return_buf) as *mut core::ffi::c_void), (0 as i32), (1u64));
        if ((((*(config)).status_cmd).state) == ((0 as u32))) {
            flags = (((2 as u64)) as u16);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                memset((((*(config)).status_buf) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
                { let __lp = ((&raw mut (((*(cmds).wrapping_offset((i) as isize))).msg).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | (((((flags) as i32)) as u16))); *__lp = __nv; __nv };
                if ((mi_dsi_display_cmd_read(display, (*(cmds).wrapping_offset((i) as isize)), (*(config)).status_buf, (((*(lenp).wrapping_offset((i) as isize))) as u32))) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013mi_dsi_display_cmd_read fail\n\0".as_ptr()) as *const u8)) };
                    break '__lbl_error;
                }
                memcpy(((((*(config)).return_buf).wrapping_offset((start) as isize)) as *mut core::ffi::c_void), (((*(config)).status_buf) as *const core::ffi::c_void), (((*(lenp).wrapping_offset((i) as isize))) as u64));
                { let __old = start; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); start = __nv; __nv };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add((*(lenp).wrapping_offset((i) as isize))); len = __nv; __nv };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (len))) { break '__kf_loop_3; }
                (0 as i32);
                if (((((*((*(config)).return_buf).wrapping_offset((i) as isize))) as u32)) != ((*((*(config)).status_value).wrapping_offset((i) as isize)))) {
                    break '__lbl_error;
                }
            }
        }
        return ((1 as i32)) != 0;
    } // label: error
    return ((0 as i32)) != 0;
    false
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mi_dsi_panel_flatmode_validate_status(mut display: *mut dsi_display, mut status: *mut bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flatmode_config: mi_panel_flatmode_config = core::mem::zeroed::<mi_panel_flatmode_config>();
    if (((((!(!(display).is_null()))) || ((!(!((*(display)).panel).is_null()))))) || ((!(!(status).is_null())))) {
        { {
}
_printk(((b"\x013Invalid ptr\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(display)).panel)).panel_initialized)) {
        (0 as i32);
        return ((19 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config)) as *mut core::ffi::c_void), (0 as i32), (112u64));
    mi_dsi_panel_parse_flatmode_configs((*(display)).panel, (((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config));
    if (!((flatmode_config).flatmode_check_enabled)) {
        (0 as i32);
        return rc;
    }
    rc = mi_flatmode_write_offset_cmd(display, (((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config), ((0 as i32)) != 0);
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    (*(status)) = mi_flatmode_validate_status(display, (((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config));
    rc = mi_flatmode_write_offset_cmd(display, (((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config), ((1 as i32)) != 0);
    mi_dsi_panel_flatmode_freemem((((&raw mut (flatmode_config))) as *mut mi_panel_flatmode_config));
    return rc;
}

