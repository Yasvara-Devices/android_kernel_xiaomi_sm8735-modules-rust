// ===========================================================================
// LAYER 1: Module Core Logic — hfi_packetization
// Source: qcom/opensource/eva-kernel/msm/eva/hfi_packetization.c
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
    pub static mut hfi_default: cvp_hfi_packetization_ops = unsafe { { let mut __init: cvp_hfi_packetization_ops = core::mem::zeroed();
__init.sys_init = Some(cvp_create_pkt_cmd_sys_init);
__init.sys_pc_prep = Some(cvp_create_pkt_cmd_sys_pc_prep);
__init.sys_power_control = Some(cvp_create_pkt_cmd_sys_power_control);
__init.sys_set_resource = Some(cvp_create_pkt_cmd_sys_set_resource);
__init.sys_debug_config = Some(cvp_create_pkt_cmd_sys_debug_config);
__init.sys_coverage_config = Some(cvp_create_pkt_cmd_sys_coverage_config);
__init.sys_set_idle_indicator = Some(cvp_create_pkt_cmd_sys_set_idle_indicator);
__init.sys_release_resource = Some(cvp_create_pkt_cmd_sys_release_resource);
__init.sys_image_version = Some(cvp_create_pkt_cmd_sys_image_version);
__init.sys_ubwc_config = Some(create_pkt_cmd_sys_ubwc_config);
__init.ssr_cmd = Some(cvp_create_pkt_ssr_cmd);
__init.session_init = Some(cvp_create_pkt_cmd_sys_session_init);
__init.session_cmd = Some(cvp_create_pkt_cmd_session_cmd);
__init.session_cmd_ktid = Some(cvp_session_cmd_ktid);
__init.session_set_buffers = Some(cvp_create_pkt_cmd_session_set_buffers);
__init.session_release_buffers = Some(cvp_create_pkt_cmd_session_release_buffers);
__init.session_send = Some(cvp_create_pkt_cmd_session_send);
__init } };
}
use __globals::hfi_default;

// source line 20
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_init(mut pkt: *mut cvp_hfi_cmd_sys_init_packet, mut arch_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pkt).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).packet_type = (((65537 as i32)) as u32);
    (*(pkt)).size = (((12u64)) as u32);
    (*(pkt)).arch_type = arch_type;
    return rc;
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_pc_prep(mut pkt: *mut cvp_hfi_cmd_sys_pc_prep_packet) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(pkt).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).packet_type = (((65538 as i32)) as u32);
    (*(pkt)).size = (((8u64)) as u32);
    return rc;
}

// source line 46
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_debug_config(mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet, mut mode: u32) -> i32 {
    let mut hfi: *mut cvp_hfi_debug_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_debug_config);
    if (!(!(pkt).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((24 as u64)) as u32);
    (*(pkt)).packet_type = (((65541 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u32);
    hfi = (((((((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut cvp_hfi_debug_config);
    (*(hfi)).debug_config = mode;
    (*(hfi)).debug_mode = (((1 as i32)) as u32);
    if ((msm_cvp_fw_debug_mode) <= ((3 as i32))) {
        (*(hfi)).debug_mode = ((msm_cvp_fw_debug_mode) as u32);
    }
    return (0 as i32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_coverage_config(mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet, mut mode: u32) -> i32 {
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: In %s(), No input packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_create_pkt_cmd_sys_coverage_config\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((20 as u64)) as u32);
    (*(pkt)).packet_type = (((65541 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((7 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = mode;
    {
        if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Firmware coverage mode %d\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_set_idle_indicator(mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet, mut mode: u32) -> i32 {
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: In %s(), No input packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_create_pkt_cmd_sys_set_idle_indicator\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((20 as u64)) as u32);
    (*(pkt)).packet_type = (((65541 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = mode;
    {
        if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Firmware idle indicator mode %d\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_set_resource(mut pkt: *mut cvp_hfi_cmd_sys_set_resource_packet, mut res_hdr: *mut cvp_resource_hdr, mut res_value: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = (0 as u32);
    if (((((!(!(pkt).is_null()))) || ((!(!(res_hdr).is_null()))))) || ((!(!(res_value).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid paramas pkt %pK res_hdr %pK res_value %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), pkt, res_hdr, res_value) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).packet_type = (((65539 as i32)) as u32);
    (*(pkt)).size = (((20 as u64)) as u32);
    (*(pkt)).resource_handle = hash32_ptr((((*(res_hdr)).resource_handle) as *const core::ffi::c_void));
    match (((*(res_hdr)).resource_id) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut res_sc_info: *mut cvp_hfi_resource_syscache_info_type = ((res_value) as *mut cvp_hfi_resource_syscache_info_type);
                let mut res_sc: *mut cvp_hfi_resource_subcache_type = (((((((&raw mut (*(res_sc_info)).rg_subcache_entries)) as *mut cvp_hfi_resource_subcache_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_hfi_resource_subcache_type);
                let mut hfi_sc_info: *mut cvp_hfi_resource_syscache_info_type = (((((((((&raw mut (*(pkt)).rg_resource_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32)) as *mut cvp_hfi_resource_syscache_info_type);
                let mut hfi_sc: *mut cvp_hfi_resource_subcache_type = (((((((&raw mut (*(hfi_sc_info)).rg_subcache_entries)) as *mut cvp_hfi_resource_subcache_type)).wrapping_offset(((0 as i32)) as isize))) as *mut cvp_hfi_resource_subcache_type);
                (*(pkt)).resource_type = (((2 as i32)) as u32);
                (*(hfi_sc_info)).num_entries = (*(res_sc_info)).num_entries;
                { let __lp = ((&raw mut (*(pkt)).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((8u64)).wrapping_mul((((*(hfi_sc_info)).num_entries) as u64)))) as u32)); *__lp = __nv; __nv };
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*(hfi_sc_info)).num_entries))) { break '__kf_loop_2; }
                        (*(hfi_sc).wrapping_offset((i) as isize)) = (*(res_sc).wrapping_offset((i) as isize));
                        {
                            if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: entry hfi#%d, sc_id %d, size %d\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), i, ((*(hfi_sc).wrapping_offset((i) as isize))).sc_id, ((*(hfi_sc).wrapping_offset((i) as isize))).size) };
                                    }
                                }
                            }
                        }
                    }
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid resource_id %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(res_hdr)).resource_id) };
                        }
                    }
                }
            }
            rc = ((524 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_release_resource(mut pkt: *mut cvp_hfi_cmd_sys_release_resource_packet, mut res_hdr: *mut cvp_resource_hdr) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(pkt).is_null()))) || ((!(!(res_hdr).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid paramas pkt %pK res_hdr %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), pkt, res_hdr) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((16u64)) as u32);
    (*(pkt)).packet_type = (((65540 as i32)) as u32);
    (*(pkt)).resource_handle = hash32_ptr((((*(res_hdr)).resource_handle) as *const core::ffi::c_void));
    match (((*(res_hdr)).resource_id) as i128) {
        1 => '__kf_sw_1: {
            (*(pkt)).resource_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid resource_id %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(res_hdr)).resource_id) };
                        }
                    }
                }
            }
            rc = ((524 as i32)).wrapping_neg();
        },
    }
    {
        if (((msm_cvp_debug) & ((32 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: rel_res: pkt_type 0x%x res_type 0x%x prepared\n\0".as_ptr()) as *const u8), get_debug_level_str((32 as i32)), (*(pkt)).packet_type, (*(pkt)).resource_type) };
                }
            }
        }
    }
    return rc;
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_session_init(mut pkt: *mut cvp_hfi_cmd_sys_session_init_packet, mut session: *mut cvp_hal_session) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    if (((!(!(pkt).is_null()))) || ((!(!(inst).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((32u64)) as u32);
    (*(pkt)).packet_type = (((65543 as i32)) as u32);
    (*(pkt)).session_id = (*(inst)).sess_id;
    (*(pkt)).session_type = ((*(inst)).prop).r#type;
    (*(pkt)).session_kmask = ((*(inst)).prop).kernel_mask;
    (*(pkt)).session_prio = ((*(inst)).prop).priority;
    (*(pkt)).is_secure = ((*(inst)).prop).is_secure;
    (*(pkt)).dsp_ac_mask = ((*(inst)).prop).dsp_mask;
    return rc;
}

// source line 227
unsafe extern "C" fn create_pkt_cmd_sys_ubwc_config(mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet, mut ubwc_config: *mut msm_cvp_ubwc_config_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hfi: *mut cvp_hfi_cmd_sys_set_ubwc_config_packet_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_sys_set_ubwc_config_packet_type);
    if (!(!(pkt).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((56 as u64)) as u32);
    (*(pkt)).packet_type = (((65541 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((8 as i32)) as u32);
    hfi = (((((((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut cvp_hfi_cmd_sys_set_ubwc_config_packet_type);
    (*(hfi)).max_channels = (*(ubwc_config)).max_channels;
    __anon_rec_cb0f808c5072::__bf_set_max_channel_override((((&raw mut (*(hfi)).override_bit_info)) as *mut __anon_rec_cb0f808c5072), __anon_rec_6e0a0e50222e::__bf_get_max_channel_override((((&raw mut (*(ubwc_config)).override_bit_info)) as *const __anon_rec_6e0a0e50222e)));
    (*(hfi)).mal_length = (*(ubwc_config)).mal_length;
    __anon_rec_cb0f808c5072::__bf_set_mal_length_override((((&raw mut (*(hfi)).override_bit_info)) as *mut __anon_rec_cb0f808c5072), __anon_rec_6e0a0e50222e::__bf_get_mal_length_override((((&raw mut (*(ubwc_config)).override_bit_info)) as *const __anon_rec_6e0a0e50222e)));
    (*(hfi)).highest_bank_bit = (*(ubwc_config)).highest_bank_bit;
    __anon_rec_cb0f808c5072::__bf_set_hb_override((((&raw mut (*(hfi)).override_bit_info)) as *mut __anon_rec_cb0f808c5072), __anon_rec_6e0a0e50222e::__bf_get_hb_override((((&raw mut (*(ubwc_config)).override_bit_info)) as *const __anon_rec_6e0a0e50222e)));
    (*(hfi)).bank_swzl_level = (*(ubwc_config)).bank_swzl_level;
    __anon_rec_cb0f808c5072::__bf_set_bank_swzl_level_override((((&raw mut (*(hfi)).override_bit_info)) as *mut __anon_rec_cb0f808c5072), __anon_rec_6e0a0e50222e::__bf_get_bank_swzl_level_override((((&raw mut (*(ubwc_config)).override_bit_info)) as *const __anon_rec_6e0a0e50222e)));
    (*(hfi)).bank_spreading = (*(ubwc_config)).bank_spreading;
    __anon_rec_cb0f808c5072::__bf_set_bank_spreading_override((((&raw mut (*(hfi)).override_bit_info)) as *mut __anon_rec_cb0f808c5072), __anon_rec_6e0a0e50222e::__bf_get_bank_spreading_override((((&raw mut (*(ubwc_config)).override_bit_info)) as *const __anon_rec_6e0a0e50222e)));
    (*(hfi)).size = (((40u64)) as u32);
    return rc;
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_session_cmd(mut pkt: *mut cvp_hal_session_cmd_pkt, mut pkt_type: i32, mut session: *mut cvp_hal_session) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    if (((!(!(pkt).is_null()))) || ((!(!(inst).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((12u64)) as u32);
    (*(pkt)).packet_type = ((pkt_type) as u32);
    (*(pkt)).session_id = (*(inst)).sess_id;
    return rc;
}

// source line 287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_session_cmd_ktid(mut pkt: *mut cvp_hfi_cmd_session_hdr, mut pkt_type: i32, mut session: *mut cvp_hal_session, mut ktid: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_cvp_inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    if (((!(!(pkt).is_null()))) || ((!(!(inst).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    core::ptr::write_unaligned(((&raw mut (*(pkt)).size)) as *mut u32, (((44u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).packet_type)) as *mut u32, ((pkt_type) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).session_id)) as *mut u32, (*(inst)).sess_id);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, ktid);
    return rc;
}

// source line 305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_power_control(mut pkt: *mut cvp_hfi_cmd_sys_set_property_packet, mut enable: u32) -> i32 {
    let mut hfi: *mut cvp_hfi_enable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_enable);
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: No input packet\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((20 as u64)) as u32);
    (*(pkt)).packet_type = (((65541 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((5 as i32)) as u32);
    hfi = (((((((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32)) as *mut cvp_hfi_enable);
    (*(hfi)).enable = enable;
    return (0 as i32);
}

// source line 325
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_session_set_buffers(mut cmd: *mut core::ffi::c_void, mut session: *mut cvp_hal_session, mut iova: u32, mut size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pkt: *mut cvp_hfi_cmd_session_set_buffers_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_set_buffers_packet);
    let mut inst: *mut msm_cvp_inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    if (((((!(!(cmd).is_null()))) || ((!(!(session).is_null()))))) || ((!(!(inst).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    pkt = ((cmd) as *mut cvp_hfi_cmd_session_set_buffers_packet);
    core::ptr::write_unaligned(((&raw mut (*(pkt)).packet_type)) as *mut u32, (((67178497 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).session_id)) as *mut u32, (*(inst)).sess_id);
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pkt)).buf_type)) as *mut cvp_hfi_buf_type)).size)) as *mut u32, size);
    core::ptr::write_unaligned(((&raw mut (*(pkt)).size)) as *mut u32, (((84u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(pkt)).buf_type)) as *mut cvp_hfi_buf_type)).iova)) as *mut u32, iova);
    return rc;
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_session_release_buffers(mut cmd: *mut core::ffi::c_void, mut session: *mut cvp_hal_session) -> i32 {
    let mut pkt: *mut cvp_session_release_buffers_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_release_buffers_packet);
    let mut inst: *mut msm_cvp_inst = (((*(session)).session_id) as *mut msm_cvp_inst);
    if (((((!(!(cmd).is_null()))) || ((!(!(session).is_null()))))) || ((!(!(inst).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    pkt = ((cmd) as *mut cvp_session_release_buffers_packet);
    core::ptr::write_unaligned(((&raw mut (*(pkt)).packet_type)) as *mut u32, (((67178498 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).session_id)) as *mut u32, (*(inst)).sess_id);
    core::ptr::write_unaligned(((&raw mut (*(pkt)).num_buffers)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).buffer_type)) as *mut u32, (0 as u32));
    core::ptr::write_unaligned(((&raw mut (*(pkt)).size)) as *mut u32, (((((56u64)).wrapping_add(((((((core::ptr::read_unaligned(((&raw mut (*(pkt)).num_buffers)) as *const u32)).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((4u64)))))) as u32));
    return (0 as i32);
}

// source line 377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_session_send(mut out_pkt: *mut eva_kmd_hfi_packet, mut session: *mut cvp_hal_session, mut in_pkt: *mut eva_kmd_hfi_packet) -> i32 {
    let mut def_idx: i32 = 0 as i32;
    let mut ptr: *mut cvp_hal_session_cmd_pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session_cmd_pkt);
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    '__lbl_error_hfi_packet: {
        ptr = ((in_pkt) as *mut cvp_hal_session_cmd_pkt);
        inst = (((*(session)).session_id) as *mut msm_cvp_inst);
        if (((((!(!(out_pkt).is_null()))) || ((!(!(in_pkt).is_null()))))) || ((!(!(session).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*(ptr)).size) as u64)) > ((1960 as u64))) {
            break '__lbl_error_hfi_packet;
        }
        if (((*(ptr)).session_id) != ((*(inst)).sess_id)) {
            break '__lbl_error_hfi_packet;
        }
        def_idx = get_pkt_index(ptr);
        if ((def_idx) < ((0 as i32))) {
            memcpy(((out_pkt) as *mut core::ffi::c_void), ((in_pkt) as *const core::ffi::c_void), (((*(ptr)).size) as u64));
            return (0 as i32);
        }
        if ((((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((def_idx) as isize))).r#type) != ((*(ptr)).packet_type)) {
            break '__lbl_error_hfi_packet;
        }
        memcpy(((out_pkt) as *mut core::ffi::c_void), ((in_pkt) as *const core::ffi::c_void), (((*(ptr)).size) as u64));
        return (0 as i32);
    } // label: error_hfi_packet
    {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect packet: size=%d type=%d sessionid=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_create_pkt_cmd_session_send\0".as_ptr()) as *const u8), (*(ptr)).size, (*(ptr)).packet_type, (*(ptr)).session_id) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 416
unsafe extern "C" fn get_hfi_ssr_type(mut r#type: u32) -> i32 {
    let mut rc: i32 = ((r#type) as i32);
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            rc = (1 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = (2 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = (3 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = (1 as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            rc = (1 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = (6 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: SSR trigger type not recognized, using %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                        }
                    }
                }
            }
        },
    }
    return rc;
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_ssr_cmd(mut r#type: u32, mut pkt: *mut cvp_hfi_cmd_sys_test_ssr_packet) -> i32 {
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid params, device: %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), pkt) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((12u64)) as u32);
    (*(pkt)).packet_type = (((65793 as i32)) as u32);
    (*(pkt)).trigger_type = ((get_hfi_ssr_type(r#type)) as u32);
    return (0 as i32);
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_create_pkt_cmd_sys_image_version(mut pkt: *mut cvp_hfi_cmd_sys_get_property_packet) -> i32 {
    if (!(!(pkt).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid param :%pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_create_pkt_cmd_sys_image_version\0".as_ptr()) as *const u8), pkt) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(pkt)).size = (((16 as u64)) as u32);
    (*(pkt)).packet_type = (((65542 as i32)) as u32);
    (*(pkt)).num_properties = (((1 as i32)) as u32);
    (*((((&raw mut (*(pkt)).rg_property_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((6 as i32)) as u32);
    return (0 as i32);
}

// source line 496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_hfi_get_pkt_ops_handle(mut r#type: u32) -> *mut cvp_hfi_packetization_ops {
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s selected\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), (if ((r#type) == ((0 as u32))) { ((b"4xx packetization\0".as_ptr()) as *mut u8) } else { ((b"Unknown hfi\0".as_ptr()) as *mut u8) })) };
                }
            }
        }
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (((&raw mut (hfi_default))) as *mut cvp_hfi_packetization_ops);
        },
        _ => {}
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_packetization_ops);
}

