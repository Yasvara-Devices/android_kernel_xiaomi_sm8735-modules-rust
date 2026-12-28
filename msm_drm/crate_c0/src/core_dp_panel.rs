// ===========================================================================
// LAYER 1: Module Core Logic — dp_panel
// Source: qcom/opensource/display-drivers/msm/dp/dp_panel.c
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
    pub static vendor_name: [u8; 8] = unsafe { { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (((81 as i32)) as u8);
__init[1] = (((117 as i32)) as u8);
__init[2] = (((97 as i32)) as u8);
__init[3] = (((108 as i32)) as u8);
__init[4] = (((99 as i32)) as u8);
__init[5] = (((111 as i32)) as u8);
__init[6] = (((109 as i32)) as u8);
__init[7] = (((109 as i32)) as u8);
__init } };
    pub static product_desc: [u8; 16] = unsafe { { let mut __init: [u8; 16] = core::mem::zeroed();
__init[0] = (((83 as i32)) as u8);
__init[1] = (((110 as i32)) as u8);
__init[2] = (((97 as i32)) as u8);
__init[3] = (((112 as i32)) as u8);
__init[4] = (((100 as i32)) as u8);
__init[5] = (((114 as i32)) as u8);
__init[6] = (((97 as i32)) as u8);
__init[7] = (((103 as i32)) as u8);
__init[8] = (((111 as i32)) as u8);
__init[9] = (((110 as i32)) as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (0 as u8);
__init[14] = (0 as u8);
__init[15] = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static dp_dsc_num_denom: [dp_dsc_dto_params; 5] = unsafe { { let mut __init: [dp_dsc_dto_params; 5] = core::mem::zeroed();
__init[0].tgt_bpp = (((12 as i32)) as u32);
__init[0].src_bpp = (((24 as i32)) as u32);
__init[0].num = (((1 as i32)) as u32);
__init[0].denom = (((2 as i32)) as u32);
__init[1].tgt_bpp = (((15 as i32)) as u32);
__init[1].src_bpp = (((30 as i32)) as u32);
__init[1].num = (((5 as i32)) as u32);
__init[1].denom = (((8 as i32)) as u32);
__init[2].tgt_bpp = (((8 as i32)) as u32);
__init[2].src_bpp = (((24 as i32)) as u32);
__init[2].num = (((1 as i32)) as u32);
__init[2].denom = (((3 as i32)) as u32);
__init[3].tgt_bpp = (((8 as i32)) as u32);
__init[3].src_bpp = (((30 as i32)) as u32);
__init[3].num = (((1 as i32)) as u32);
__init[3].denom = (((3 as i32)) as u32);
__init[4].tgt_bpp = (((10 as i32)) as u32);
__init[4].src_bpp = (((30 as i32)) as u32);
__init[4].num = (((5 as i32)) as u32);
__init[4].denom = (((12 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static slice_per_line_tbl: [dp_dsc_slices_per_line; 8] = unsafe { { let mut __init: [dp_dsc_slices_per_line; 8] = core::mem::zeroed();
__init[0].min_ppr = (0 as u32);
__init[0].max_ppr = (((340 as i32)) as u32);
__init[0].num_slices = (((1 as i32)) as u8);
__init[1].min_ppr = (((340 as i32)) as u32);
__init[1].max_ppr = (((680 as i32)) as u32);
__init[1].num_slices = (((2 as i32)) as u8);
__init[2].min_ppr = (((680 as i32)) as u32);
__init[2].max_ppr = (((1360 as i32)) as u32);
__init[2].num_slices = (((4 as i32)) as u8);
__init[3].min_ppr = (((1360 as i32)) as u32);
__init[3].max_ppr = (((3200 as i32)) as u32);
__init[3].num_slices = (((8 as i32)) as u8);
__init[4].min_ppr = (((3200 as i32)) as u32);
__init[4].max_ppr = (((4800 as i32)) as u32);
__init[4].num_slices = (((12 as i32)) as u8);
__init[5].min_ppr = (((4800 as i32)) as u32);
__init[5].max_ppr = (((6400 as i32)) as u32);
__init[5].num_slices = (((16 as i32)) as u8);
__init[6].min_ppr = (((6400 as i32)) as u32);
__init[6].max_ppr = (((8000 as i32)) as u32);
__init[6].num_slices = (((20 as i32)) as u8);
__init[7].min_ppr = (((8000 as i32)) as u32);
__init[7].max_ppr = (((9600 as i32)) as u32);
__init[7].num_slices = (((24 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static peak_throughput_mode_0_tbl: [dp_dsc_peak_throughput; 15] = unsafe { { let mut __init: [dp_dsc_peak_throughput; 15] = core::mem::zeroed();
__init[0].index = (0 as u32);
__init[0].peak_throughput = (0 as u32);
__init[1].index = (((1 as i32)) as u32);
__init[1].peak_throughput = (((340 as i32)) as u32);
__init[2].index = (((2 as i32)) as u32);
__init[2].peak_throughput = (((400 as i32)) as u32);
__init[3].index = (((3 as i32)) as u32);
__init[3].peak_throughput = (((450 as i32)) as u32);
__init[4].index = (((4 as i32)) as u32);
__init[4].peak_throughput = (((500 as i32)) as u32);
__init[5].index = (((5 as i32)) as u32);
__init[5].peak_throughput = (((550 as i32)) as u32);
__init[6].index = (((6 as i32)) as u32);
__init[6].peak_throughput = (((600 as i32)) as u32);
__init[7].index = (((7 as i32)) as u32);
__init[7].peak_throughput = (((650 as i32)) as u32);
__init[8].index = (((8 as i32)) as u32);
__init[8].peak_throughput = (((700 as i32)) as u32);
__init[9].index = (((9 as i32)) as u32);
__init[9].peak_throughput = (((750 as i32)) as u32);
__init[10].index = (((10 as i32)) as u32);
__init[10].peak_throughput = (((800 as i32)) as u32);
__init[11].index = (((11 as i32)) as u32);
__init[11].peak_throughput = (((850 as i32)) as u32);
__init[12].index = (((12 as i32)) as u32);
__init[12].peak_throughput = (((900 as i32)) as u32);
__init[13].index = (((13 as i32)) as u32);
__init[13].peak_throughput = (((950 as i32)) as u32);
__init[14].index = (((14 as i32)) as u32);
__init[14].peak_throughput = (((1000 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static slice_caps_bit_map_tbl: [dp_dsc_slice_caps_bit_map; 10] = unsafe { { let mut __init: [dp_dsc_slice_caps_bit_map; 10] = core::mem::zeroed();
__init[0].num_slices = (((1 as i32)) as u32);
__init[0].bit_index = (0 as u32);
__init[1].num_slices = (((2 as i32)) as u32);
__init[1].bit_index = (((1 as i32)) as u32);
__init[2].num_slices = (((4 as i32)) as u32);
__init[2].bit_index = (((3 as i32)) as u32);
__init[3].num_slices = (((6 as i32)) as u32);
__init[3].bit_index = (((4 as i32)) as u32);
__init[4].num_slices = (((8 as i32)) as u32);
__init[4].bit_index = (((5 as i32)) as u32);
__init[5].num_slices = (((10 as i32)) as u32);
__init[5].bit_index = (((6 as i32)) as u32);
__init[6].num_slices = (((12 as i32)) as u32);
__init[6].bit_index = (((7 as i32)) as u32);
__init[7].num_slices = (((16 as i32)) as u32);
__init[7].bit_index = (0 as u32);
__init[8].num_slices = (((20 as i32)) as u32);
__init[8].bit_index = (((1 as i32)) as u32);
__init[9].num_slices = (((24 as i32)) as u32);
__init[9].bit_index = (((2 as i32)) as u32);
__init } };
}
use __globals::vendor_name;
use __globals::product_desc;
pub use __globals::dp_dsc_num_denom;
pub use __globals::slice_per_line_tbl;
pub use __globals::peak_throughput_mode_0_tbl;
pub use __globals::slice_caps_bit_map_tbl;

// source line 107
unsafe extern "C" fn get_sdp_colorimetry_range(mut panel: *mut dp_panel_private, mut colorspace: u32, mut colorimetry: *mut u32, mut dynamic_range: *mut u32) {
    let mut cc: u32 = (((((*((*(panel)).link)).get_colorimetry_config).unwrap_unchecked())((*(panel)).link)) as u32);
    if (cc) != 0 {
        (*(colorimetry)) = (0 as u32);
        (*(dynamic_range)) = (((1 as i32)) as u32);
        return;
    }
    match ((colorspace) as i128) {
        9 => '__kf_sw_1: {
            (*(colorimetry)) = (((6 as i32)) as u32);
            (*(dynamic_range)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 | 12 => '__kf_sw_1: {
            (*(colorimetry)) = (((4 as i32)) as u32);
            (*(dynamic_range)) = (0 as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(colorimetry)) = (0 as u32);
            (*(dynamic_range)) = (0 as u32);
        },
    }
}

// source line 156
unsafe extern "C" fn get_misc_colorimetry_val(mut panel: *mut dp_panel_private, mut colorspace: u32) -> u8 {
    let mut colorimetry: u8 = 0 as u8;
    let mut cc: u32 = (((((*((*(panel)).link)).get_colorimetry_config).unwrap_unchecked())((*(panel)).link)) as u32);
    if (cc) != 0 {
        return ((cc) as u8);
    }
    match ((colorspace) as i128) {
        11 | 12 => '__kf_sw_1: {
            colorimetry = (((7 as i32)) as u8);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            colorimetry = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            colorimetry = (((11 as i32)) as u8);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            colorimetry = (((12 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            colorimetry = (0 as u8);
        },
    }
    return colorimetry;
}

// source line 191
#[inline(always)]
unsafe extern "C" fn fixp2int_ceil(mut a: i64) -> i32 {
    return (if (a) != 0 { drm_fixp2int_ceil(a) } else { (0 as i32) });
}

// source line 196
unsafe extern "C" fn dp_panel_calc_tu_parameters(mut dp_panel: *mut dp_panel, mut tu_table: *mut dp_vc_tu_mapping_table) {
    let mut r#in: dp_tu_calc_input = core::mem::zeroed::<dp_tu_calc_input>();
    let mut out: dp_tu_calc_output = core::mem::zeroed::<dp_tu_calc_output>();
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut bw_code: i32 = 0 as i32;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    pinfo = (((&raw mut (*(dp_panel)).pinfo)) as *mut dp_panel_info);
    bw_code = ((((*((*(panel)).link)).link_params).bw_code) as i32);
    (r#in).lclk = (({ let __a: i32 = drm_dp_bw_code_to_link_rate(((bw_code) as u8)); let __b: i32 = (1000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    (r#in).pclk_khz = (((*(pinfo)).pixel_clk_khz) as u64);
    (r#in).hactive = (((*(pinfo)).h_active) as u64);
    (r#in).hporch = (((((((*(pinfo)).h_back_porch).wrapping_add((*(pinfo)).h_front_porch))).wrapping_add((*(pinfo)).h_sync_width))) as u64);
    (r#in).nlanes = ((((*((*(panel)).link)).link_params).lane_count) as i32);
    (r#in).bpp = (((*(pinfo)).bpp) as i32);
    (r#in).pixel_enc = (444 as i32);
    (r#in).dsc_en = ((((*(pinfo)).comp_info).enabled) as i32);
    (r#in).async_en = (0 as i32);
    (r#in).fec_en = (((*(dp_panel)).fec_en) as i32);
    (r#in).num_of_dsc_slices = (((*(pinfo)).comp_info).dsc_info).slice_per_pkt;
    (r#in).ppc_div_factor = (((*(dp_panel)).pclk_factor) as i32);
    if ((*(pinfo)).comp_info).enabled {
        (r#in).compress_ratio = (({ let mut x_: i32 = (100 as i32);
let mut n_: u32 = ((*(pinfo)).comp_info).src_bpp;
let mut d_: u32 = ((*(pinfo)).comp_info).tgt_bpp;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    }
    dp_tu_calculate((((&raw mut (r#in))) as *mut dp_tu_calc_input), (((&raw mut (out))) as *mut dp_tu_calc_output));
    (*(tu_table)).valid_boundary_link = (out).valid_boundary_link;
    (*(tu_table)).delay_start_link = (out).delay_start_link;
    (*(tu_table)).boundary_moderation_en = (out).boundary_moderation_en;
    (*(tu_table)).valid_lower_boundary_link = (out).valid_lower_boundary_link;
    (*(tu_table)).upper_boundary_count = (out).upper_boundary_count;
    (*(tu_table)).lower_boundary_count = (out).lower_boundary_count;
    (*(tu_table)).tu_size_minus1 = (out).tu_size_minus1;
}

// source line 238
unsafe extern "C" fn dp_panel_config_tr_unit(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut dp_tu: u32 = (0 as u32);
    let mut valid_boundary: u32 = (0 as u32);
    let mut valid_boundary2: u32 = (0 as u32);
    let mut tu_calc_table: dp_vc_tu_mapping_table = core::mem::zeroed::<dp_vc_tu_mapping_table>();
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_config_tr_unit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(dp_panel)).stream_id) != ((0 as u32))) {
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    dp_panel_calc_tu_parameters(dp_panel, (((&raw mut (tu_calc_table))) as *mut dp_vc_tu_mapping_table));
    { let __old = dp_tu; let __nv = (__old | ((tu_calc_table).tu_size_minus1)); dp_tu = __nv; __nv };
    { let __old = valid_boundary; let __nv = (__old | ((tu_calc_table).valid_boundary_link)); valid_boundary = __nv; __nv };
    { let __old = valid_boundary; let __nv = (__old | ((((tu_calc_table).delay_start_link) << (((16 as i32)) as u32)))); valid_boundary = __nv; __nv };
    { let __old = valid_boundary2; let __nv = (__old | ((((tu_calc_table).valid_lower_boundary_link) << (((1 as i32)) as u32)))); valid_boundary2 = __nv; __nv };
    { let __old = valid_boundary2; let __nv = (__old | ((((tu_calc_table).upper_boundary_count) << (((16 as i32)) as u32)))); valid_boundary2 = __nv; __nv };
    { let __old = valid_boundary2; let __nv = (__old | ((((tu_calc_table).lower_boundary_count) << (((20 as i32)) as u32)))); valid_boundary2 = __nv; __nv };
    if (tu_calc_table).boundary_moderation_en {
        { let __old = valid_boundary2; let __nv = (__old | ((((1 as u64)) as u32))); valid_boundary2 = __nv; __nv };
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dp_tu=0x%x, valid_boundary=0x%x, valid_boundary2=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_tu, valid_boundary, valid_boundary2);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp_tu=0x%x, valid_boundary=0x%x, valid_boundary2=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dp_tu, valid_boundary, valid_boundary2);
            } else {
                (0 as i32);
            }
        }
    }
    (*(catalog)).dp_tu = dp_tu;
    (*(catalog)).valid_boundary = valid_boundary;
    (*(catalog)).valid_boundary2 = valid_boundary2;
    (((*(catalog)).update_transfer_unit).unwrap_unchecked())(catalog);
}

// source line 281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_get_dto_params(mut pclk_factor: u32, mut dsc_params: *mut dp_dsc_dto_params) {
    let mut i: i32 = 0 as i32;
    let mut num: u32 = (0 as u32);
    let mut denom: u32 = (((1 as i32)) as u32);
    let mut ratio: *const dp_dsc_dto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_dsc_dto_params);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            ratio = (((((((&raw const (dp_dsc_num_denom))) as *const dp_dsc_dto_params)).wrapping_offset((i) as isize))) as *const dp_dsc_dto_params);
            if (((((*(dsc_params)).src_bpp) == ((*(ratio)).src_bpp))) && ((((*(dsc_params)).tgt_bpp) == ((*(ratio)).tgt_bpp)))) {
                num = (*(ratio)).num;
                denom = (*(ratio)).denom;
                break '__kf_loop_1;
            }
        }
    }
    if ((pclk_factor) == ((((4 as i32)) as u32))) {
        num = ((num).wrapping_mul((((2 as i32)) as u32)));
        if ((num) > (denom)) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dto params not supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dto params not supported\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_dto_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            num = (0 as u32);
            denom = (((1 as i32)) as u32);
        }
    }
    (*(dsc_params)).num = num;
    (*(dsc_params)).denom = denom;
}

// source line 310
unsafe extern "C" fn dp_panel_dsc_prepare_pps_packet(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut dsc: *mut dp_dsc_cfg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_dsc_cfg_data);
    let mut pps: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut parity: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pps_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut parity_word: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut i: i32 = 0 as i32;
    let mut index_4: i32 = 0 as i32;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    dsc = (((&raw mut (*((*(panel)).catalog)).dsc)) as *mut dp_dsc_cfg_data);
    pps = (((&raw mut (*(dsc)).pps)) as *mut u8);
    pps_word = (((&raw mut (*(dsc)).pps_word)) as *mut u32);
    parity = (((&raw mut (*(dsc)).parity)) as *mut u8);
    parity_word = (((&raw mut (*(dsc)).parity_word)) as *mut u32);
    memset(((parity) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (*(dsc)).pps_word_len = (((*(dsc)).pps_len) >> (((2 as i32)) as u32));
    (*(dsc)).parity_len = (((*(dsc)).pps_word_len) as u8);
    (*(dsc)).parity_word_len = (((((((((*(dsc)).parity_len) as i32)) >> (((2 as i32)) as u32))).wrapping_add((1 as i32)))) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dsc)).pps_word_len))) { break '__kf_loop_1; }
            index_4 = ((i) << (((2 as i32)) as u32));
            (*(pps_word).wrapping_offset((i) as isize)) = (((((((((((*(pps).wrapping_offset((index_4) as isize))) as i32)) | ((((((*(pps).wrapping_offset((((index_4).wrapping_add((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(pps).wrapping_offset((((index_4).wrapping_add((2 as i32)))) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(pps).wrapping_offset((((index_4).wrapping_add((3 as i32)))) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
            (*(parity).wrapping_offset((i) as isize)) = dp_header_get_parity((*(pps_word).wrapping_offset((i) as isize)));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(dsc)).parity_word_len))) { break '__kf_loop_2; }
            index_4 = ((i) << (((2 as i32)) as u32));
            (*(parity_word).wrapping_offset((i) as isize)) = (((((((((((*(parity).wrapping_offset((index_4) as isize))) as i32)) | ((((((*(parity).wrapping_offset((((index_4).wrapping_add((1 as i32)))) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(parity).wrapping_offset((((index_4).wrapping_add((2 as i32)))) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(parity).wrapping_offset((((index_4).wrapping_add((3 as i32)))) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        }
    }
}

// source line 350
unsafe extern "C" fn _dp_panel_dsc_bw_overhead_calc(mut dp_panel: *mut dp_panel, mut dsc: *mut msm_display_dsc_info, mut dp_mode: *mut dp_display_mode, mut dsc_byte_cnt: u32) {
    let mut num_slices: i32 = 0 as i32;
    let mut tot_num_eoc_symbols: i32 = 0 as i32;
    let mut tot_num_hor_bytes: i32 = 0 as i32;
    let mut tot_num_dummy_bytes: i32 = 0 as i32;
    let mut dwidth_dsc_bytes: i32 = 0 as i32;
    let mut eoc_bytes: i32 = 0 as i32;
    let mut num_lanes: u32 = 0 as u32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    num_lanes = ((*((*(panel)).link)).link_params).lane_count;
    num_slices = (*(dsc)).slice_per_pkt;
    eoc_bytes = (({ let __a: u32 = dsc_byte_cnt; let __b: u32 = num_lanes; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    tot_num_eoc_symbols = ((((num_lanes).wrapping_mul(((num_slices) as u32)))) as i32);
    tot_num_hor_bytes = ((((dsc_byte_cnt).wrapping_mul(((num_slices) as u32)))) as i32);
    tot_num_dummy_bytes = ((((((num_lanes).wrapping_sub(((eoc_bytes) as u32)))).wrapping_mul(((num_slices) as u32)))) as i32);
    if (!((eoc_bytes) != 0)) {
        tot_num_dummy_bytes = (0 as i32);
    }
    dwidth_dsc_bytes = ((((tot_num_hor_bytes).wrapping_add(tot_num_eoc_symbols))).wrapping_add(tot_num_dummy_bytes));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dwidth_dsc_bytes:%d, tot_num_hor_bytes:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dwidth_dsc_bytes, tot_num_hor_bytes);
        } else {
            (0 as i32);
        }
    }
    (*(dp_mode)).dsc_overhead_fp = drm_fixp_from_fraction(((dwidth_dsc_bytes) as i64), ((tot_num_hor_bytes) as i64));
    ((*(dp_mode)).timing).dsc_overhead_fp = (*(dp_mode)).dsc_overhead_fp;
}

// source line 384
unsafe extern "C" fn dp_panel_dsc_pclk_param_calc(mut dp_panel: *mut dp_panel, mut comp_info: *mut msm_compression_info, mut dp_mode: *mut dp_display_mode) {
    let mut comp_ratio: i32 = (100 as i32);
    let mut intf_width: i32 = 0 as i32;
    let mut slice_per_pkt: i32 = 0 as i32;
    let mut slice_per_intf: i32 = 0 as i32;
    let mut temp1_fp: i64 = 0 as i64;
    let mut temp2_fp: i64 = 0 as i64;
    let mut numerator_fp: i64 = 0 as i64;
    let mut denominator_fp: i64 = 0 as i64;
    let mut dsc_byte_count_fp: i64 = 0 as i64;
    let mut dsc_byte_count: u32 = 0 as u32;
    let mut temp1: u32 = 0 as u32;
    let mut temp2: u32 = 0 as u32;
    let mut dsc: *mut msm_display_dsc_info = (((&raw mut (*(comp_info)).dsc_info)) as *mut msm_display_dsc_info);
    let mut calc_dsc_input: dp_tu_compression_info = core::mem::zeroed::<dp_tu_compression_info>();
    intf_width = ((((*(dp_mode)).timing).h_active) as i32);
    if (((((((!(!(dsc).is_null()))) || ((!((((*(dsc)).config).slice_width) != 0))))) || ((!(((*(dsc)).slice_per_pkt) != 0))))) || (((intf_width) < (((((*(dsc)).config).slice_width) as i32))))) {
        return;
    }
    slice_per_pkt = (*(dsc)).slice_per_pkt;
    slice_per_intf = { let __a: i32 = ((((intf_width).wrapping_add(((((*(dsc)).config).slice_width) as i32)))).wrapping_sub((1 as i32))); let __b: i32 = ((((*(dsc)).config).slice_width) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    comp_ratio = (({ let mut x_: i32 = (100 as i32);
let mut n_: u32 = (*(comp_info)).src_bpp;
let mut d_: u32 = (*(comp_info)).tgt_bpp;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
    temp1_fp = drm_fixp_from_fraction(((comp_ratio) as i64), (((100 as i32)) as i64));
    temp2_fp = drm_fixp_from_fraction(((((slice_per_pkt).wrapping_mul((8 as i32)))) as i64), (((1 as i32)) as i64));
    denominator_fp = drm_fixp_mul(temp1_fp, temp2_fp);
    numerator_fp = drm_fixp_from_fraction(((((((intf_width).wrapping_mul(((((*(dsc)).config).bits_per_component) as i32)))).wrapping_mul((3 as i32)))) as i64), (((1 as i32)) as i64));
    dsc_byte_count_fp = drm_fixp_div(numerator_fp, denominator_fp);
    dsc_byte_count = ((fixp2int_ceil(dsc_byte_count_fp)) as u32);
    temp1 = ((dsc_byte_count).wrapping_mul(((slice_per_intf) as u32)));
    temp2 = temp1;
    if (({ let __a: u32 = temp1; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u32))) {
        { let __old = temp1; let __nv = __old.wrapping_add((((((3 as i32)) as u32)).wrapping_sub({ let __a: u32 = temp1; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }))); temp1 = __nv; __nv };
    }
    (*(dsc)).eol_byte_num = ((((temp1).wrapping_sub(temp2))) as i32);
    temp1_fp = drm_fixp_from_fraction(((slice_per_intf) as i64), (((6 as i32)) as i64));
    temp2_fp = drm_fixp_mul(dsc_byte_count_fp, temp1_fp);
    (*(dsc)).pclk_per_line = fixp2int_ceil(temp2_fp);
    (calc_dsc_input).src_bpp = (*(comp_info)).src_bpp;
    (calc_dsc_input).tgt_bpp = (*(comp_info)).tgt_bpp;
    (calc_dsc_input).pic_width = ((*(dsc)).config).pic_width;
    (calc_dsc_input).pclk_per_line = (*(dsc)).pclk_per_line;
    (*(dsc)).extra_width = dp_tu_dsc_get_num_extra_pclk((*(dp_panel)).pclk_factor, (((&raw mut (calc_dsc_input))) as *mut dp_tu_compression_info));
    { let __lp = ((&raw mut (*(dsc)).pclk_per_line)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    _dp_panel_dsc_bw_overhead_calc(dp_panel, dsc, dp_mode, dsc_byte_count);
}

// source line 496
unsafe extern "C" fn dp_panel_check_slice_support(mut num_slices: u32, mut raw_data_1: u32, mut raw_data_2: u32) -> bool {
    let mut bcap: *const dp_dsc_slice_caps_bit_map = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_dsc_slice_caps_bit_map);
    let mut raw_data: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if ((num_slices) <= ((((12 as i32)) as u32))) {
        raw_data = raw_data_1;
    } else {
        raw_data = raw_data_2;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_1; }
            bcap = (((((((&raw const (slice_caps_bit_map_tbl))) as *const dp_dsc_slice_caps_bit_map)).wrapping_offset((i) as isize))) as *const dp_dsc_slice_caps_bit_map);
            if (((*(bcap)).num_slices) == (num_slices)) {
                { let __old = raw_data; let __nv = (__old & ((((((1 as i32)) << (((*(bcap)).bit_index) as u32))) as u32))); raw_data = __nv; __nv };
                if (raw_data) != 0 {
                    return ((1 as i32)) != 0;
                } else {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 524
unsafe extern "C" fn dp_panel_dsc_prepare_basic_params(mut comp_info: *mut msm_compression_info, mut dp_mode: *const dp_display_mode, mut dp_panel: *mut dp_panel) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rec: *const dp_dsc_slices_per_line = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_dsc_slices_per_line);
    let mut tput: *const dp_dsc_peak_throughput = (core::ptr::null_mut::<core::ffi::c_void>() as *const dp_dsc_peak_throughput);
    let mut slice_width: u32 = 0 as u32;
    let mut ppr: u32 = { let __a: u32 = ((*(dp_mode)).timing).pixel_clk_khz; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    let mut max_slice_width: u32 = 0 as u32;
    let mut ppr_max_index: u32 = 0 as u32;
    let mut peak_throughput: u32 = 0 as u32;
    let mut ppr_per_slice: u32 = 0 as u32;
    let mut slice_caps_1: u32 = 0 as u32;
    let mut slice_caps_2: u32 = 0 as u32;
    let mut dsc_version_major: u32 = 0 as u32;
    let mut dsc_version_minor: u32 = 0 as u32;
    let mut dsc_version_supported: bool = ((0 as i32)) != 0;
    dsc_version_major = ((((((((*(dp_panel)).sink_dsc_caps).version) as i32)) & ((15 as i32)))) as u32);
    dsc_version_minor = ((((((((((*(dp_panel)).sink_dsc_caps).version) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u32);
    dsc_version_supported = ((if ((((dsc_version_major) == ((((1 as i32)) as u32)))) && (((((dsc_version_minor) == ((((1 as i32)) as u32)))) || (((dsc_version_minor) == ((((2 as i32)) as u32))))))) { (1 as i32) } else { (0 as i32) })) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DSC version: %d.%d, dpcd value: %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dsc_version_major, dsc_version_minor, ((((*(dp_panel)).sink_dsc_caps).version) as i32));
        } else {
            (0 as i32);
        }
    }
    if (!(dsc_version_supported)) {
        dsc_version_major = (((1 as i32)) as u32);
        dsc_version_minor = (((1 as i32)) as u32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid sink DSC version, fallback to %d.%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dsc_version_major, dsc_version_minor);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid sink DSC version, fallback to %d.%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_dsc_prepare_basic_params\0".as_ptr()) as *const u8), (*(get_current())).pid, dsc_version_major, dsc_version_minor) };
        }
    }
    (((*(comp_info)).dsc_info).config).dsc_version_major = ((dsc_version_major) as u8);
    (((*(comp_info)).dsc_info).config).dsc_version_minor = ((dsc_version_minor) as u8);
    ((*(comp_info)).dsc_info).scr_rev = (0 as u8);
    ((*(comp_info)).dsc_info).slice_per_pkt = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            rec = (((((((&raw const (slice_per_line_tbl))) as *const dp_dsc_slices_per_line)).wrapping_offset((i) as isize))) as *const dp_dsc_slices_per_line);
            if ((((ppr) > ((*(rec)).min_ppr))) && (((ppr) <= ((*(rec)).max_ppr)))) {
                ((*(comp_info)).dsc_info).slice_per_pkt = (((*(rec)).num_slices) as i32);
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    if ((((*(comp_info)).dsc_info).slice_per_pkt) == ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    ppr_max_index = (({ let __lp = ((((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((11 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((15 as i32)) as u8))); *__lp = __nv; __nv }) as u32);
    if (((!((ppr_max_index) != 0))) || (((ppr_max_index) >= ((((15 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Throughput mode 0 not supported\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Throughput mode 0 not supported\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    tput = (((((((&raw const (peak_throughput_mode_0_tbl))) as *const dp_dsc_peak_throughput)).wrapping_offset((ppr_max_index) as isize))) as *const dp_dsc_peak_throughput);
    peak_throughput = (*(tput)).peak_throughput;
    if (((((((*(rec)).num_slices) as i32)) == ((8 as i32)))) && (((ppr) <= (((peak_throughput).wrapping_mul((((4 as i32)) as u32))))))) {
        ((*(comp_info)).dsc_info).slice_per_pkt = (4 as i32);
    }
    max_slice_width = (((((((*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((12 as i32)) as isize))) as i32)).wrapping_mul((320 as i32)))) as u32);
    slice_width = { let __a: u32 = ((*(dp_mode)).timing).h_active; let __b: u32 = ((((*(comp_info)).dsc_info).slice_per_pkt) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    ppr_per_slice = { let __a: u32 = ppr; let __b: u32 = ((((*(comp_info)).dsc_info).slice_per_pkt) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    slice_caps_1 = (((*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as u32);
    slice_caps_2 = (((((((*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((13 as i32)) as isize))) as i32)) & ((7 as i32)))) as u32);
    '__kf_loop_2: while ((((((slice_width) > (max_slice_width))) || (((ppr_per_slice) > (peak_throughput))))) || ((!(dp_panel_check_slice_support(((((*(comp_info)).dsc_info).slice_per_pkt) as u32), slice_caps_1, slice_caps_2))))) {
        if ((((i) as u64)) == ((8 as u64))) {
            return ((22 as i32)).wrapping_neg();
        }
        rec = (((((((&raw const (slice_per_line_tbl))) as *const dp_dsc_slices_per_line)).wrapping_offset((i) as isize))) as *const dp_dsc_slices_per_line);
        ((*(comp_info)).dsc_info).slice_per_pkt = (((*(rec)).num_slices) as i32);
        slice_width = { let __a: u32 = ((*(dp_mode)).timing).h_active; let __b: u32 = ((((*(comp_info)).dsc_info).slice_per_pkt) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        ppr_per_slice = { let __a: u32 = ppr; let __b: u32 = ((((*(comp_info)).dsc_info).slice_per_pkt) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
    }
    (((*(comp_info)).dsc_info).config).block_pred_enable = ((*(dp_panel)).sink_dsc_caps).block_pred_en;
    (((*(comp_info)).dsc_info).config).pic_width = ((((*(dp_mode)).timing).h_active) as u16);
    (((*(comp_info)).dsc_info).config).pic_height = ((((*(dp_mode)).timing).v_active) as u16);
    (((*(comp_info)).dsc_info).config).slice_width = ((slice_width) as u16);
    if (({ let __a: i32 = (((((*(comp_info)).dsc_info).config).pic_height) as i32); let __b: i32 = (108 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
        (((*(comp_info)).dsc_info).config).slice_height = (((108 as i32)) as u16);
    } else {
        if (({ let __a: i32 = (((((*(comp_info)).dsc_info).config).pic_height) as i32); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
            (((*(comp_info)).dsc_info).config).slice_height = (((16 as i32)) as u16);
        } else {
            if (({ let __a: i32 = (((((*(comp_info)).dsc_info).config).pic_height) as i32); let __b: i32 = (12 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) {
                (((*(comp_info)).dsc_info).config).slice_height = (((12 as i32)) as u16);
            } else {
                (((*(comp_info)).dsc_info).config).slice_height = (((15 as i32)) as u16);
            }
        }
    }
    (((*(comp_info)).dsc_info).config).bits_per_component = (({ let __a: u32 = ((*(dp_mode)).timing).bpp; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    (((*(comp_info)).dsc_info).config).bits_per_pixel = (((128 as i32)) as u16);
    (((*(comp_info)).dsc_info).config).slice_count = (({ let __a: u32 = ((((((*(dp_mode)).timing).h_active).wrapping_add(slice_width))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = slice_width; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    (*(comp_info)).comp_type = (((1 as i32)) as u32);
    (*(comp_info)).tgt_bpp = (((8 as i32)) as u32);
    (*(comp_info)).src_bpp = ((*(dp_mode)).timing).bpp;
    (*(comp_info)).comp_ratio = { let mut x_: i32 = (100 as i32);
let mut n_: u32 = ((*(dp_mode)).timing).bpp;
let mut d_: i32 = (8 as i32);
let mut q: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
let mut r: i32 = { let __a: i32 = x_; let __b: i32 = d_; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = ((d_) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    (*(comp_info)).enabled = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 660
unsafe extern "C" fn dp_panel_read_dpcd(mut dp_panel: *mut dp_panel, mut multi_func: bool) -> i32 {
    let mut rlen: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut link_info: *mut drm_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_link);
    let mut drm_aux: *mut drm_dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_aux);
    let mut dpcd: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rx_feature: u8 = 0 as u8;
    let mut temp: u8 = 0 as u8;
    let mut dfp_count: u32 = 0 as u32;
    let mut offset: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__6: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__7: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__719: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__720: u64 = 0 as u64;
    let mut ipc_logging_context__8: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__9: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__721: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__722: u32 = 0 as u32;
    let mut ipc_logging_context__10: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__11: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__12: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        dfp_count = (0 as u32);
        offset = (0 as u32);
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dpcd = (((&raw mut (*(dp_panel)).dpcd)) as *mut u8);
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        drm_aux = (*((*(panel)).aux)).drm_aux;
        link_info = (((&raw mut (*(dp_panel)).link_info)) as *mut drm_dp_link);
        (*(panel)).vsc_supported = ((0 as i32)) != 0;
        (*(panel)).vscext_supported = ((0 as i32)) != 0;
        (*(panel)).vscext_chaining_supported = ((0 as i32)) != 0;
        rlen = ((drm_dp_dpcd_read(drm_aux, (((14 as i32)) as u32), (((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64))) as i32);
        if ((rlen) != ((1 as i32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]error reading DP_TRAINING_AUX_RD_INTERVAL\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading DP_TRAINING_AUX_RD_INTERVAL\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((temp) as u64)) & ((128 as u64)))) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]using EXTENDED_RECEIVER_CAPABILITY_FIELD\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]using EXTENDED_RECEIVER_CAPABILITY_FIELD\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            offset = (((8704 as i32)) as u32);
        }
        rlen = ((drm_dp_dpcd_read(drm_aux, offset, (((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u64))) as i32);
        if ((rlen) < ((16 as i32))) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]dpcd read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dpcd read failed, rlen=%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen) };
            }
            if ((rlen) == (((110 as i32)).wrapping_neg())) {
                rc = rlen;
            } else {
                rc = ((22 as i32)).wrapping_neg();
            }
            break '__lbl_end;
        }
        print_hex_dump_debug(((b"[drm-dp] SINK DPCD: \0".as_ptr()) as *const u8), (0 as i32), (8 as i32), (1 as i32), (((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)) as *const core::ffi::c_void), ((rlen) as u64), ((0 as i32)) != 0);
        if (drm_dp_read_lttpr_common_caps(drm_aux, (((&raw mut (*(dp_panel)).dpcd)) as *mut u8), (((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8))) != 0 {
            {
                ipc_logging_context__4 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__4, ((b"[w][%-4d]dpcd lttpr read fail:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]dpcd lttpr read fail:%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[d][%-4d]lttpr caps - rev:0x%x, max_lr: 0x%x, phy_rp_cnt: 0x%x, phy_rp_mode: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]lttpr caps - rev:0x%x, max_lr: 0x%x, phy_rp_cnt: 0x%x, phy_rp_mode: 0x%x\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (*(dp_panel)).lttpr_common_caps)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((8720 as i32)) as u32), (((((&raw mut (rx_feature))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64))) as i32);
        if ((rlen) != ((1 as i32))) {
            {
                {
                    ipc_logging_context__6 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__6, ((b"[d][%-4d]failed to read DPRX_FEATURE_ENUMERATION_LIST\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed to read DPRX_FEATURE_ENUMERATION_LIST\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rx_feature = (0 as u8);
        } else {
            (*(panel)).vsc_supported = (!((!((((((rx_feature) as u64)) & ((8 as u64)))) != 0))));
            (*(panel)).vscext_supported = (!((!((((((rx_feature) as u64)) & ((16 as u64)))) != 0))));
            (*(panel)).vscext_chaining_supported = (!((!((((((rx_feature) as u64)) & ((32 as u64)))) != 0))));
            {
                {
                    ipc_logging_context__7 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__7, ((b"[d][%-4d]vsc=%d, vscext=%d, vscext_chaining=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(panel)).vsc_supported) as i32), (((*(panel)).vscext_supported) as i32), (((*(panel)).vscext_chaining_supported) as i32));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]vsc=%d, vscext=%d, vscext_chaining=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(panel)).vsc_supported) as i32), (((*(panel)).vscext_supported) as i32), (((*(panel)).vscext_chaining_supported) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        if (!(((*(dpcd).wrapping_offset(((1 as i32)) as isize))) != 0)) {
            (*(dpcd).wrapping_offset(((1 as i32)) as isize)) = (((20 as i32)) as u8);
        }
        (*(link_info)).revision = (*(dpcd).wrapping_offset(((0 as i32)) as isize));
        (*(panel)).major = (((((((((*(link_info)).revision) as i32)) >> (((4 as i32)) as u32))) & ((15 as i32)))) as u8);
        (*(panel)).minor = (((((((*(link_info)).revision) as i32)) & ((15 as i32)))) as u8);
        (*(link_info)).rate = (({ let mut __UNIQUE_ID_x__719: u64 = (((*((*(panel)).parser)).max_lclk_khz) as u64);
let mut __UNIQUE_ID_y__720: u64 = ((drm_dp_bw_code_to_link_rate((*(dpcd).wrapping_offset(((1 as i32)) as isize)))) as u64);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) }) as u32);
        (*(link_info)).num_lanes = (((((((*(dpcd).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((31 as i32)))) as u32);
        if is_link_rate_valid(((*(panel)).dp_panel).link_bw_code) {
            {
                {
                    ipc_logging_context__8 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__8, ((b"[d][%-4d]debug link bandwidth code: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(panel)).dp_panel).link_bw_code);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]debug link bandwidth code: 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(panel)).dp_panel).link_bw_code);
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(link_info)).rate = ((drm_dp_bw_code_to_link_rate(((((*(panel)).dp_panel).link_bw_code) as u8))) as u32);
        }
        if is_lane_count_valid(((*(panel)).dp_panel).lane_count) {
            {
                {
                    ipc_logging_context__9 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__9, ((b"[d][%-4d]debug lane count: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(panel)).dp_panel).lane_count);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]debug lane count: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((*(panel)).dp_panel).lane_count);
                    } else {
                        (0 as i32);
                    }
                }
            }
            (*(link_info)).num_lanes = ((*(panel)).dp_panel).lane_count;
        }
        if multi_func {
            (*(link_info)).num_lanes = { let mut __UNIQUE_ID_x__721: u32 = (*(link_info)).num_lanes;
let mut __UNIQUE_ID_y__722: u32 = (((2 as i32)) as u32);
(if ((__UNIQUE_ID_x__721) < (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
        }
        {
            {
                ipc_logging_context__10 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__10, ((b"[d][%-4d]version:%d.%d, rate:%d, lanes:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(panel)).major) as i32), (((*(panel)).minor) as i32), (*(link_info)).rate, (*(link_info)).num_lanes);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]version:%d.%d, rate:%d, lanes:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(panel)).major) as i32), (((*(panel)).minor) as i32), (*(link_info)).rate, (*(link_info)).num_lanes);
                } else {
                    (0 as i32);
                }
            }
        }
        if drm_dp_enhanced_frame_cap(dpcd) {
            { let __lp = ((&raw mut (*(link_info)).capabilities)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u64))); *__lp = __nv; __nv };
        }
        rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((582 as i32)) as u32), (((((&raw mut (temp))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64))) as i32);
        if ((((rlen) == ((1 as i32)))) && ((((((temp) as i32)) & ((32 as i32)))) != 0)) {
            { let __lp = ((&raw mut (*(link_info)).capabilities)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u64))); *__lp = __nv; __nv };
        }
        dfp_count = (((((((*(dpcd).wrapping_offset(((7 as i32)) as isize))) as i32)) & ((7 as i32)))) as u32);
        if ((((((((*(dpcd).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((1 as i32)))) != 0) && ((((((*(dpcd).wrapping_offset(((0 as i32)) as isize))) as i32)) > ((16 as i32))))) {
            rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((128 as i32)) as u32), (((((&raw mut (*(dp_panel)).ds_ports)) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u64))) as i32);
            if ((rlen) < ((16 as i32))) {
                {
                    {
                        ipc_logging_context__11 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__11, ((b"[e][%-4d]ds port status failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]ds port status failed, rlen=%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_dpcd\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        if ((dfp_count) > ((((1 as i32)) as u32))) {
            {
                ipc_logging_context__12 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__12, ((b"[d][%-4d]DS port count %d greater that max (%d) supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dfp_count, (1 as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DS port count %d greater that max (%d) supported\n\0".as_ptr()) as *const u8), (*(get_current())).pid, dfp_count, (1 as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 806
unsafe extern "C" fn dp_panel_set_default_link_params(mut dp_panel: *mut dp_panel) -> i32 {
    let mut link_info: *mut drm_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_link);
    let mut default_bw_code: i32 = (162000 as i32);
    let mut default_num_lanes: i32 = (1 as i32);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_set_default_link_params\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    link_info = (((&raw mut (*(dp_panel)).link_info)) as *mut drm_dp_link);
    (*(link_info)).rate = ((default_bw_code) as u32);
    (*(link_info)).num_lanes = ((default_num_lanes) as u32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]link_rate=%d num_lanes=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(link_info)).rate, (*(link_info)).num_lanes);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]link_rate=%d num_lanes=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(link_info)).rate, (*(link_info)).num_lanes);
            } else {
                (0 as i32);
            }
        }
    }
    return (0 as i32);
}

// source line 825
unsafe extern "C" fn dp_panel_read_edid(mut dp_panel: *mut dp_panel, mut connector: *mut drm_connector) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut edid: *mut edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ret = (0 as i32);
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        sde_get_edid(connector, (((&raw mut (*((*((*(panel)).aux)).drm_aux)).ddc)) as *mut i2c_adapter), (((((&raw mut (*(dp_panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
        if (!(!((*((*(dp_panel)).edid_ctrl)).edid).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]EDID read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]EDID read failed\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            ret = ((67 as i32)).wrapping_neg();
            break '__lbl_end;
        }
    } // label: end
    edid = (*((*(dp_panel)).edid_ctrl)).edid;
    (*(dp_panel)).audio_supported = drm_detect_monitor_audio(((edid) as *const edid));
    return ret;
    0 as i32
}

// source line 857
unsafe extern "C" fn dp_panel_decode_dsc_dpcd(mut dp_panel: *mut dp_panel) {
    if ((*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        ((*(dp_panel)).sink_dsc_caps).dsc_capable = ((1 as i32)) != 0;
        ((*(dp_panel)).sink_dsc_caps).version = (*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        ((*(dp_panel)).sink_dsc_caps).block_pred_en = ((if ((((*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
        ((*(dp_panel)).sink_dsc_caps).color_depth = (*((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)).wrapping_offset(((10 as i32)) as isize));
        if ((((((*(dp_panel)).sink_dsc_caps).version) as i32)) >= ((17 as i32))) {
            (*(dp_panel)).dsc_en = ((1 as i32)) != 0;
        }
    } else {
        ((*(dp_panel)).sink_dsc_caps).dsc_capable = ((0 as i32)) != 0;
        (*(dp_panel)).dsc_en = ((0 as i32)) != 0;
    }
}

// source line 875
unsafe extern "C" fn dp_panel_read_sink_dsc_caps(mut dp_panel: *mut dp_panel) {
    let mut rlen: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut dpcd_rev: i32 = 0 as i32;
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_dsc_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    dpcd_rev = (((*((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    if ((((((*((*(panel)).parser)).dsc_feature_enable) as i32)) != 0) && (((dpcd_rev) >= ((20 as i32))))) {
        rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((96 as i32)) as u32), (((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((16 as i32)) as u64))) as i32);
        if ((rlen) < ((16 as i32))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]dsc dpcd read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dsc dpcd read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return;
        }
        print_hex_dump_debug(((b"[drm-dp] SINK DSC DPCD: \0".as_ptr()) as *const u8), (0 as i32), (8 as i32), (1 as i32), (((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)) as *const core::ffi::c_void), ((rlen) as u64), ((0 as i32)) != 0);
        dp_panel_decode_dsc_dpcd(dp_panel);
    }
}

// source line 905
unsafe extern "C" fn dp_panel_read_sink_fec_caps(mut dp_panel: *mut dp_panel) {
    let mut rlen: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut fec_overhead_fp: i64 = drm_fixp_from_fraction((((1 as i32)) as i64), (((1 as i32)) as i64));
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_fec_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    rlen = ((drm_dp_dpcd_readb((*((*(panel)).aux)).drm_aux, (((144 as i32)) as u32), (((&raw mut (*(dp_panel)).fec_dpcd)) as *mut u8))) as i32);
    if ((rlen) < ((1 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]fec capability read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]fec capability read failed, rlen=%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_fec_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen) };
        }
        return;
    }
    (*(dp_panel)).fec_en = ((((((*(dp_panel)).fec_dpcd) as i32)) & ((1 as i32)))) != 0;
    if (*(dp_panel)).fec_en {
        fec_overhead_fp = drm_fixp_from_fraction((((100000 as i32)) as i64), (((97582 as i32)) as i64));
    }
    (*(dp_panel)).fec_overhead_fp = fec_overhead_fp;
    return;
}

// source line 933
unsafe extern "C" fn dp_panel_read_sink_caps(mut dp_panel: *mut dp_panel, mut connector: *mut drm_connector, mut multi_func: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rlen: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut downstream_ports: i32 = 0 as i32;
    let mut count_len: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_skip_edid: {
            rc = (0 as i32);
            count_len = (1 as i32);
            if (((!(!(dp_panel).is_null()))) || ((!(!(connector).is_null())))) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
            rc = dp_panel_read_dpcd(dp_panel, multi_func);
            if (((((((rc) != 0) || ((!(is_link_rate_valid(((drm_dp_link_rate_to_bw_code(((((*(dp_panel)).link_info).rate) as i32))) as u32))))))) || ((!(is_lane_count_valid(((*(dp_panel)).link_info).num_lanes)))))) || (((((drm_dp_link_rate_to_bw_code(((((*(dp_panel)).link_info).rate) as i32))) as u32)) > ((*(dp_panel)).max_bw_code)))) {
                if ((((rc) == (((110 as i32)).wrapping_neg()))) || (((rc) == (((19 as i32)).wrapping_neg())))) {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]DPCD read failed, return early\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]DPCD read failed, return early\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                    }
                    break '__lbl_end;
                }
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]panel dpcd read failed/incorrect, set default params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]panel dpcd read failed/incorrect, set default params\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                dp_panel_set_default_link_params(dp_panel);
            }
            downstream_ports = (((((*((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((1 as i32)));
            if (downstream_ports) != 0 {
                rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((512 as i32)) as u32), (((((&raw mut (count))) as *mut i32)) as *mut core::ffi::c_void), ((count_len) as u64))) as i32);
                if ((rlen) == (count_len)) {
                    count = ((((((count) & ((128 as i32)))) >> (((1 as i32)) as u32))) | (((count) & ((63 as i32)))));
                    if (!((count) != 0)) {
                        {
                            {
                                ipc_logging_context__3 = get_ipc_log_context();
                                ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]no downstream ports connected\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                            }
                            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]no downstream ports connected\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                        }
                        ((*((*(panel)).link)).sink_count).count = (0 as u32);
                        rc = ((107 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
            if ((((((*((*(panel)).parser)).has_mst) as i32)) != 0) && (((((((*(dp_panel)).read_mst_cap).unwrap_unchecked())(dp_panel)) as i32)) != 0)) {
                break '__lbl_skip_edid;
            }
            rc = dp_panel_read_edid(dp_panel, connector);
            if (rc) != 0 {
                {
                    {
                        ipc_logging_context__4 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]panel edid read failed, set failsafe mode\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]panel edid read failed, set failsafe mode\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return rc;
            }
        } // label: skip_edid
        (*(dp_panel)).widebus_en = (*((*(panel)).parser)).has_widebus;
        (*(dp_panel)).dsc_feature_enable = (*((*(panel)).parser)).dsc_feature_enable;
        (*(dp_panel)).fec_feature_enable = (*((*(panel)).parser)).fec_feature_enable;
        (*(dp_panel)).fec_en = ((0 as i32)) != 0;
        (*(dp_panel)).dsc_en = ((0 as i32)) != 0;
        if (((((((*((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) >= ((20 as i32)))) && (((((*(dp_panel)).fec_feature_enable) as i32)) != 0)) {
            dp_panel_read_sink_fec_caps(dp_panel);
            if ((((((*(dp_panel)).dsc_feature_enable) as i32)) != 0) && (((((*(dp_panel)).fec_en) as i32)) != 0)) {
                dp_panel_read_sink_dsc_caps(dp_panel);
            }
        }
        if ((((((((*(dp_panel)).dsc_en) as i32)) != 0) && (((((*(dp_panel)).widebus_en) as i32)) != 0))) && (((((*((*(panel)).parser)).has_4ppc_enabled) as i32)) != 0)) {
            (*(dp_panel)).pclk_factor = (((4 as i32)) as u32);
        } else {
            if (*(dp_panel)).widebus_en {
                (*(dp_panel)).pclk_factor = (((2 as i32)) as u32);
            } else {
                (*(dp_panel)).pclk_factor = (((1 as i32)) as u32);
            }
        }
        {
            {
                ipc_logging_context__5 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__5, ((b"[i][%-4d]fec_en=%d, dsc_en=%d, widebus_en=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(dp_panel)).fec_en) as i32), (((*(dp_panel)).dsc_en) as i32), (((*(dp_panel)).widebus_en) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]fec_en=%d, dsc_en=%d, widebus_en=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(dp_panel)).fec_en) as i32), (((*(dp_panel)).dsc_en) as i32), (((*(dp_panel)).widebus_en) as i32)) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]fec_en=%d, dsc_en=%d, widebus_en=%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(dp_panel)).fec_en) as i32), (((*(dp_panel)).dsc_en) as i32), (((*(dp_panel)).widebus_en) as i32)) };
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1019
unsafe extern "C" fn dp_panel_get_supported_bpp(mut dp_panel: *mut dp_panel, mut mode_edid_bpp: u32, mut mode_pclk_khz: u32, mut dsc_en: bool) -> u32 {
    let mut link_params: *mut dp_link_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_params);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut max_supported_bpp: u32 = (*(dp_panel)).max_supported_bpp;
    let mut min_supported_bpp: u32 = (((18 as i32)) as u32);
    let mut bpp: u32 = (0 as u32);
    let mut link_bitrate: u32 = (0 as u32);
    let mut mode_bitrate: u32 = 0 as u32;
    let mut rate_fp: i64 = (0 as i64);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    if ((((((*(dp_panel)).mst_state) as i32)) != 0) && (!((*(panel)).base).is_null())) {
        max_supported_bpp = (*((*(panel)).base)).max_supported_bpp;
    }
    if dsc_en {
        min_supported_bpp = (((24 as i32)) as u32);
    }
    bpp = { let mut __UNIQUE_ID_x__723: u32 = mode_edid_bpp;
let mut __UNIQUE_ID_y__724: u32 = max_supported_bpp;
(if ((__UNIQUE_ID_x__723) < (__UNIQUE_ID_y__724)) { __UNIQUE_ID_x__723 } else { __UNIQUE_ID_y__724 }) };
    link_params = (((&raw mut (*((*(panel)).link)).link_params)) as *mut dp_link_params);
    rate_fp = drm_int2fixp(((((((((drm_dp_bw_code_to_link_rate((((*(link_params)).bw_code) as u8))) as u32)).wrapping_mul((*(link_params)).lane_count))).wrapping_mul((((8 as i32)) as u32)))) as i32));
    if (*(dp_panel)).fec_en {
        rate_fp = drm_fixp_div(rate_fp, (*(dp_panel)).fec_overhead_fp);
    }
    link_bitrate = ((drm_fixp2int(rate_fp)) as u32);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bpp; let __nv = __old.wrapping_sub((((6 as i32)) as u32)); bpp = __nv; __nv }; }
            if !(((bpp) > (min_supported_bpp))) { break '__kf_loop_1; }
            if dsc_en {
                if ((((bpp) == ((((30 as i32)) as u32)))) && ((!((((((((*(dp_panel)).sink_dsc_caps).color_depth) as i32)) & ((4 as i32)))) != 0)))) {
                    continue '__kf_loop_1;
                } else {
                    if ((((bpp) == ((((24 as i32)) as u32)))) && ((!((((((((*(dp_panel)).sink_dsc_caps).color_depth) as i32)) & ((2 as i32)))) != 0)))) {
                        continue '__kf_loop_1;
                    }
                }
                mode_bitrate = ((mode_pclk_khz).wrapping_mul((((8 as i32)) as u32)));
            } else {
                mode_bitrate = ((mode_pclk_khz).wrapping_mul(bpp));
            }
            if ((mode_bitrate) <= (link_bitrate)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((bpp) < (min_supported_bpp)) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]bpp %d is below minimum supported bpp %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, bpp, min_supported_bpp);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]bpp %d is below minimum supported bpp %d\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_supported_bpp\0".as_ptr()) as *const u8), (*(get_current())).pid, bpp, min_supported_bpp) };
    }
    if (((((((((dsc_en) as i32)) != 0) && (((bpp) != ((((24 as i32)) as u32)))))) && (((bpp) != ((((30 as i32)) as u32)))))) && (((bpp) != ((((36 as i32)) as u32))))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]bpp %d is not supported when dsc is enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid, bpp);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]bpp %d is not supported when dsc is enabled\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_supported_bpp\0".as_ptr()) as *const u8), (*(get_current())).pid, bpp) };
    }
    return bpp;
}

// source line 1074
unsafe extern "C" fn dp_panel_get_mode_bpp(mut dp_panel: *mut dp_panel, mut mode_edid_bpp: u32, mut mode_pclk_khz: u32, mut dsc_en: bool) -> u32 {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut bpp: u32 = mode_edid_bpp;
    if (((((!(!(dp_panel).is_null()))) || ((!((mode_edid_bpp) != 0))))) || ((!((mode_pclk_khz) != 0)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_mode_bpp\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return (0 as u32);
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    if (*(dp_panel)).video_test {
        bpp = dp_link_bit_depth_to_bpp(((*((*(panel)).link)).test_video).test_bit_depth);
    } else {
        bpp = dp_panel_get_supported_bpp(dp_panel, mode_edid_bpp, mode_pclk_khz, dsc_en);
    }
    return bpp;
}

// source line 1097
unsafe extern "C" fn dp_panel_set_test_mode(mut panel: *mut dp_panel_private, mut mode: *mut dp_display_mode) {
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    let mut test_info: *mut dp_link_test_video = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_link_test_video);
    if (!(!(panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"dp_panel_set_test_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    pinfo = (((&raw mut (*(mode)).timing)) as *mut dp_panel_info);
    test_info = (((&raw mut (*((*(panel)).link)).test_video)) as *mut dp_link_test_video);
    (*(pinfo)).h_active = (*(test_info)).test_h_width;
    (*(pinfo)).h_sync_width = (*(test_info)).test_hsync_width;
    (*(pinfo)).h_back_porch = (((*(test_info)).test_h_start).wrapping_sub((*(test_info)).test_hsync_width));
    (*(pinfo)).h_front_porch = (((*(test_info)).test_h_total).wrapping_sub((((*(test_info)).test_h_start).wrapping_add((*(test_info)).test_h_width))));
    (*(pinfo)).v_active = (*(test_info)).test_v_height;
    (*(pinfo)).v_sync_width = (*(test_info)).test_vsync_width;
    (*(pinfo)).v_back_porch = (((*(test_info)).test_v_start).wrapping_sub((*(test_info)).test_vsync_width));
    (*(pinfo)).v_front_porch = (((*(test_info)).test_v_total).wrapping_sub((((*(test_info)).test_v_start).wrapping_add((*(test_info)).test_v_height))));
    (*(pinfo)).bpp = dp_link_bit_depth_to_bpp((*(test_info)).test_bit_depth);
    (*(pinfo)).h_active_low = (*(test_info)).test_hsync_pol;
    (*(pinfo)).v_active_low = (*(test_info)).test_vsync_pol;
    (*(pinfo)).refresh_rate = (*(test_info)).test_rr_n;
    (*(pinfo)).pixel_clk_khz = (((((*(test_info)).test_h_total).wrapping_mul((*(test_info)).test_v_total))).wrapping_mul((*(pinfo)).refresh_rate));
    if (((*(test_info)).test_rr_d) == ((0 as u32))) {
        { let __lp = ((&raw mut (*(pinfo)).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(pinfo)).pixel_clk_khz)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((1001 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
    }
    if (((*(test_info)).test_h_width) == ((((640 as i32)) as u32))) {
        (*(pinfo)).pixel_clk_khz = (((25170 as i32)) as u32);
    }
}

// source line 1142
unsafe extern "C" fn dp_panel_get_modes(mut dp_panel: *mut dp_panel, mut connector: *mut drm_connector, mut mode: *mut dp_display_mode) -> i32 {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    if (*(dp_panel)).video_test {
        dp_panel_set_test_mode(panel, mode);
        return (1 as i32);
    } else {
        if !((*((*(dp_panel)).edid_ctrl)).edid).is_null() {
            return _sde_edid_update_modes(connector, (((*(dp_panel)).edid_ctrl) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 1164
unsafe extern "C" fn dp_panel_set_lttpr_mode(mut dp_panel: *mut dp_panel, mut is_transparent: bool) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut ret: i64 = (0 as i64);
    let mut val: u8 = (((if (((is_transparent) as i32)) != 0 { (85 as i32) } else { (170 as i32) })) as u8);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_set_lttpr_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    ret = drm_dp_dpcd_writeb((*((*(panel)).aux)).drm_aux, (((983043 as i32)) as u32), val);
    if ((ret) != ((((1 as i32)) as i64))) {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[w][%-4d]failed to set LTTPR mode\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]failed to set LTTPR mode\n\0".as_ptr()) as *const u8), ((b"dp_panel_set_lttpr_mode\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
}

// source line 1184
unsafe extern "C" fn dp_panel_handle_sink_request(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_handle_sink_request\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    if ((((*((*(panel)).link)).sink_request) & ((((4 as i32)) as u32)))) != 0 {
        let mut checksum: u8 = 0 as u8;
        if !((*((*(dp_panel)).edid_ctrl)).edid).is_null() {
            checksum = sde_get_edid_checksum((((*(dp_panel)).edid_ctrl) as *mut core::ffi::c_void));
        } else {
            checksum = (*((*(dp_panel)).connector)).real_edid_checksum;
        }
        (((*((*(panel)).link)).send_edid_checksum).unwrap_unchecked())((*(panel)).link, checksum);
        (((*((*(panel)).link)).send_test_response).unwrap_unchecked())((*(panel)).link);
    }
}

// source line 1208
unsafe extern "C" fn dp_panel_tpg_config(mut dp_panel: *mut dp_panel, mut pattern: u32) {
    let mut hsync_start_x: u32 = 0 as u32;
    let mut hsync_end_x: u32 = 0 as u32;
    let mut hactive: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_tpg_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if (((*(dp_panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_tpg_config\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
        }
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    pinfo = (((&raw mut ((*(panel)).dp_panel).pinfo)) as *mut dp_panel_info);
    if (!((*(panel)).panel_on)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]DP panel not enabled, handle TPG on next panel on\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]DP panel not enabled, handle TPG on next panel on\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return;
    }
    if (!((pattern) != 0)) {
        (((*((*(panel)).catalog)).tpg_config).unwrap_unchecked())(catalog, pattern);
        return;
    }
    hactive = (*(pinfo)).h_active;
    if (*(pinfo)).widebus_en {
        { let __old = hactive; let __nv = (__old >> (((1 as i32)) as u32)); hactive = __nv; __nv };
    }
    (*(catalog)).hsync_period = (((((((*(pinfo)).h_sync_width).wrapping_add((*(pinfo)).h_back_porch))).wrapping_add(hactive))).wrapping_add((*(pinfo)).h_front_porch));
    (*(catalog)).vsync_period = (((((((*(pinfo)).v_sync_width).wrapping_add((*(pinfo)).v_back_porch))).wrapping_add((*(pinfo)).v_active))).wrapping_add((*(pinfo)).v_front_porch));
    (*(catalog)).display_v_start = (((((*(pinfo)).v_sync_width).wrapping_add((*(pinfo)).v_back_porch))).wrapping_mul((*(catalog)).hsync_period));
    (*(catalog)).display_v_end = (((((((*(catalog)).vsync_period).wrapping_sub((*(pinfo)).v_front_porch))).wrapping_mul((*(catalog)).hsync_period))).wrapping_sub((((1 as i32)) as u32)));
    { let __lp = ((&raw mut (*(catalog)).display_v_start)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(pinfo)).h_sync_width).wrapping_add((*(pinfo)).h_back_porch))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(catalog)).display_v_end)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*(pinfo)).h_front_porch); *__lp = __nv; __nv };
    hsync_start_x = (((*(pinfo)).h_back_porch).wrapping_add((*(pinfo)).h_sync_width));
    hsync_end_x = (((((*(catalog)).hsync_period).wrapping_sub((*(pinfo)).h_front_porch))).wrapping_sub((((1 as i32)) as u32)));
    (*(catalog)).v_sync_width = (*(pinfo)).v_sync_width;
    (*(catalog)).hsync_ctl = (((((*(catalog)).hsync_period) << (((16 as i32)) as u32))) | ((*(pinfo)).h_sync_width));
    (*(catalog)).display_hctl = ((((hsync_end_x) << (((16 as i32)) as u32))) | (hsync_start_x));
    (((*((*(panel)).catalog)).tpg_config).unwrap_unchecked())(catalog, pattern);
}

// source line 1269
unsafe extern "C" fn dp_panel_config_timing(mut dp_panel: *mut dp_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut data: u32 = 0 as u32;
    let mut total_ver: u32 = 0 as u32;
    let mut total_hor: u32 = 0 as u32;
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_config_timing\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        catalog = (*(panel)).catalog;
        pinfo = (((&raw mut ((*(panel)).dp_panel).pinfo)) as *mut dp_panel_info);
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]width=%d hporch= %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]width=%d hporch= %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width);
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]height=%d vporch= %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]height=%d vporch= %d %d %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width);
                } else {
                    (0 as i32);
                }
            }
        }
        total_hor = (((((((*(pinfo)).h_active).wrapping_add((*(pinfo)).h_back_porch))).wrapping_add((*(pinfo)).h_front_porch))).wrapping_add((*(pinfo)).h_sync_width));
        total_ver = (((((((*(pinfo)).v_active).wrapping_add((*(pinfo)).v_back_porch))).wrapping_add((*(pinfo)).v_front_porch))).wrapping_add((*(pinfo)).v_sync_width));
        data = total_ver;
        { let __old = data; let __nv = (__old << (((16 as i32)) as u32)); data = __nv; __nv };
        { let __old = data; let __nv = (__old | (total_hor)); data = __nv; __nv };
        (*(catalog)).total = data;
        data = (((*(pinfo)).v_back_porch).wrapping_add((*(pinfo)).v_sync_width));
        { let __old = data; let __nv = (__old << (((16 as i32)) as u32)); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((((*(pinfo)).h_back_porch).wrapping_add((*(pinfo)).h_sync_width)))); data = __nv; __nv };
        (*(catalog)).sync_start = data;
        data = (*(pinfo)).v_sync_width;
        { let __old = data; let __nv = (__old << (((16 as i32)) as u32)); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((((*(pinfo)).v_active_low) << (((31 as i32)) as u32)))); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((*(pinfo)).h_sync_width)); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((((*(pinfo)).h_active_low) << (((15 as i32)) as u32)))); data = __nv; __nv };
        (*(catalog)).width_blanking = data;
        data = (*(pinfo)).v_active;
        { let __old = data; let __nv = (__old << (((16 as i32)) as u32)); data = __nv; __nv };
        { let __old = data; let __nv = (__old | ((*(pinfo)).h_active)); data = __nv; __nv };
        (*(catalog)).dp_active = data;
        (*(catalog)).widebus_en = (*(pinfo)).widebus_en;
        (((*((*(panel)).catalog)).timing_cfg).unwrap_unchecked())(catalog);
        (*(panel)).panel_on = ((1 as i32)) != 0;
    } // label: end
    return rc;
    0 as i32
}

// source line 1335
unsafe extern "C" fn _dp_panel_calc_be_in_lane(mut dp_panel: *mut dp_panel) -> u32 {
    let mut comp_info: *mut msm_compression_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_compression_info);
    let mut htotal: u32 = 0 as u32;
    let mut mod_result: u32 = 0 as u32;
    let mut be_in_lane: u32 = (((10 as i32)) as u32);
    comp_info = (((&raw mut ((*(dp_panel)).pinfo).comp_info)) as *mut msm_compression_info);
    if (!((*(dp_panel)).mst_state)) {
        return be_in_lane;
    }
    htotal = ((((((*(comp_info)).dsc_info).bytes_per_pkt).wrapping_mul(((*(comp_info)).dsc_info).pkt_per_line))) as u32);
    mod_result = { let __a: u32 = htotal; let __b: u32 = (((12 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    if ((mod_result) == ((0 as u32))) {
        be_in_lane = (((8 as i32)) as u32);
    } else {
        if ((mod_result) <= ((((3 as i32)) as u32))) {
            be_in_lane = (((1 as i32)) as u32);
        } else {
            if ((mod_result) <= ((((6 as i32)) as u32))) {
                be_in_lane = (((2 as i32)) as u32);
            } else {
                if ((mod_result) <= ((((9 as i32)) as u32))) {
                    be_in_lane = (((4 as i32)) as u32);
                } else {
                    if ((mod_result) <= ((((11 as i32)) as u32))) {
                        be_in_lane = (((8 as i32)) as u32);
                    } else {
                        be_in_lane = (((10 as i32)) as u32);
                    }
                }
            }
        }
    }
    return be_in_lane;
}

// source line 1365
unsafe extern "C" fn dp_panel_config_dsc(mut dp_panel: *mut dp_panel, mut enable: bool) {
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    let mut comp_info: *mut msm_compression_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_compression_info);
    let mut dsc: *mut dp_dsc_cfg_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_dsc_cfg_data);
    let mut dsc_params: dp_dsc_dto_params = core::mem::zeroed::<dp_dsc_dto_params>();
    let mut rc: i32 = 0 as i32;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    dsc = (((&raw mut (*(catalog)).dsc)) as *mut dp_dsc_cfg_data);
    pinfo = (((&raw mut (*(dp_panel)).pinfo)) as *mut dp_panel_info);
    comp_info = (((&raw mut (*(pinfo)).comp_info)) as *mut msm_compression_info);
    (dsc_params).src_bpp = (*(comp_info)).src_bpp;
    (dsc_params).tgt_bpp = (*(comp_info)).tgt_bpp;
    if (((((*(comp_info)).comp_type) == ((((1 as i32)) as u32)))) && ((((enable) as i32)) != 0)) {
        rc = sde_dsc_create_pps_buf_cmd((((&raw mut (*(comp_info)).dsc_info)) as *mut msm_display_dsc_info), (((&raw mut (*(dsc)).pps)) as *mut u8), (0 as i32), (((128u64)) as u32));
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to create pps cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to create pps cmd %d\n\0".as_ptr()) as *const u8), ((b"dp_panel_config_dsc\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            return;
        }
        (*(dsc)).pps_len = (((88 as i32)) as u32);
        dp_panel_dsc_prepare_pps_packet(dp_panel);
        (*(dsc)).slice_per_pkt = ((((((*(comp_info)).dsc_info).slice_per_pkt).wrapping_sub((1 as i32)))) as u32);
        (*(dsc)).bytes_per_pkt = ((((*(comp_info)).dsc_info).bytes_per_pkt) as u32);
        { let __lp = ((&raw mut (*(dsc)).bytes_per_pkt)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = ((((*(comp_info)).dsc_info).slice_per_pkt) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; *__lp = __nv; __nv };
        (*(dsc)).eol_byte_num = ((((*(comp_info)).dsc_info).eol_byte_num) as u32);
        (*(dsc)).dto_count = ((((*(comp_info)).dsc_info).pclk_per_line) as u32);
        (*(dsc)).be_in_lane = _dp_panel_calc_be_in_lane(dp_panel);
        (*(dsc)).dsc_en = ((1 as i32)) != 0;
        (*(dsc)).dto_en = (((1 as i32)) as u32);
        (*(dsc)).continuous_pps = (*(dp_panel)).dsc_continuous_pps;
        dp_panel_get_dto_params((*(dp_panel)).pclk_factor, (((&raw mut (dsc_params))) as *mut dp_dsc_dto_params));
        (*(dsc)).dto_n = (dsc_params).num;
        (*(dsc)).dto_d = (dsc_params).denom;
    } else {
        (*(dsc)).dsc_en = ((0 as i32)) != 0;
        (*(dsc)).dto_en = (0 as u32);
        (*(dsc)).dto_n = (0 as u32);
        (*(dsc)).dto_d = (0 as u32);
        (*(dsc)).continuous_pps = ((0 as i32)) != 0;
    }
    (*(catalog)).stream_id = (*(dp_panel)).stream_id;
    (((*(catalog)).dsc_cfg).unwrap_unchecked())(catalog);
    if (((((((*(catalog)).dsc).dsc_en) as i32)) != 0) && ((((enable) as i32)) != 0)) {
        (((*(catalog)).pps_flush).unwrap_unchecked())(catalog);
    }
}

// source line 1422
unsafe extern "C" fn dp_panel_edid_register(mut panel: *mut dp_panel_private) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(panel)).dp_panel).edid_ctrl = sde_edid_init();
    if (!(!(((*(panel)).dp_panel).edid_ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]sde edid init for DP failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]sde edid init for DP failed\n\0".as_ptr()) as *const u8), ((b"dp_panel_edid_register\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        rc = ((12 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1435
unsafe extern "C" fn dp_panel_edid_deregister(mut panel: *mut dp_panel_private) {
    sde_edid_deinit((((((&raw mut ((*(panel)).dp_panel).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
}

// source line 1440
unsafe extern "C" fn dp_panel_set_stream_info(mut dp_panel: *mut dp_panel, mut stream_id: u32, mut ch_start_slot: u32, mut ch_tot_slots: u32, mut pbn: u32, mut vcpi: i32) -> i32 {
    if (((!(!(dp_panel).is_null()))) || (((stream_id) > ((((2 as i32)) as u32))))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input. stream_id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input. stream_id: %d\n\0".as_ptr()) as *const u8), ((b"dp_panel_set_stream_info\0".as_ptr()) as *const u8), (*(get_current())).pid, stream_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(dp_panel)).vcpi = vcpi;
    (*(dp_panel)).stream_id = stream_id;
    (*(dp_panel)).channel_start_slot = ch_start_slot;
    (*(dp_panel)).channel_total_slots = ch_tot_slots;
    (*(dp_panel)).pbn = pbn;
    return (0 as i32);
}

// source line 1458
unsafe extern "C" fn dp_panel_init_panel_info(mut dp_panel: *mut dp_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut pinfo: *mut dp_panel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_info);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_init_panel_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        pinfo = (((&raw mut (*(dp_panel)).pinfo)) as *mut dp_panel_info);
        drm_dp_dpcd_writeb((*((*(panel)).aux)).drm_aux, (((1536 as i32)) as u32), (((2 as i32)) as u8));
        usleep_range((((200 as i32)) as u64), (((205 as i32)) as u64));
        drm_dp_dpcd_writeb((*((*(panel)).aux)).drm_aux, (((1536 as i32)) as u32), (((1 as i32)) as u8));
        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 1488
unsafe extern "C" fn dp_panel_deinit_panel_info(mut dp_panel: *mut dp_panel, mut flags: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut hdr_meta: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut dhdr_vsif_sdp: *mut dp_sdp_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sdp_header);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut shdr_if_sdp: *mut dp_sdp_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_sdp_header);
    let mut vsc_colorimetry: *mut dp_catalog_vsc_sdp_colorimetry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_vsc_sdp_colorimetry);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((((flags) as u64)) & ((1 as u64)))) != 0 {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]retain states in src initiated power down request\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]retain states in src initiated power down request\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        return (0 as i32);
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    hdr_meta = (((&raw mut (*((*(panel)).catalog)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
    dhdr_vsif_sdp = (((&raw mut (*((*(panel)).catalog)).dhdr_vsif_sdp)) as *mut dp_sdp_header);
    shdr_if_sdp = (((&raw mut (*((*(panel)).catalog)).shdr_if_sdp)) as *mut dp_sdp_header);
    vsc_colorimetry = (((&raw mut (*((*(panel)).catalog)).vsc_colorimetry)) as *mut dp_catalog_vsc_sdp_colorimetry);
    ((*(dp_panel)).link_info).capabilities = (0 as u64);
    if !((*((*(dp_panel)).edid_ctrl)).edid).is_null() {
        sde_free_edid((((((&raw mut (*(dp_panel)).edid_ctrl)) as *mut *mut sde_edid_ctrl)) as *mut *mut core::ffi::c_void));
    }
    dp_panel_set_stream_info(dp_panel, (((2 as i32)) as u32), (0 as u32), (0 as u32), (0 as u32), (0 as i32));
    memset((((((&raw mut (*(dp_panel)).pinfo)) as *mut dp_panel_info)) as *mut core::ffi::c_void), (0 as i32), (768u64));
    memset(((hdr_meta) as *mut core::ffi::c_void), (0 as i32), (80u64));
    memset(((dhdr_vsif_sdp) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset(((shdr_if_sdp) as *mut core::ffi::c_void), (0 as i32), (4u64));
    memset(((vsc_colorimetry) as *mut core::ffi::c_void), (0 as i32), (36u64));
    (*(panel)).panel_on = ((0 as i32)) != 0;
    connector = (*(dp_panel)).connector;
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    (*(sde_conn)).hdr_eotf = (0 as u32);
    (*(sde_conn)).hdr_metadata_type_one = ((0 as i32)) != 0;
    (*(sde_conn)).hdr_max_luminance = (0 as u32);
    (*(sde_conn)).hdr_avg_luminance = (0 as u32);
    (*(sde_conn)).hdr_min_luminance = (0 as u32);
    (*(sde_conn)).hdr_supported = ((0 as i32)) != 0;
    (*(sde_conn)).hdr_plus_app_ver = (0 as u8);
    (*(sde_conn)).colorspace_updated = ((0 as i32)) != 0;
    memset((((((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata)) as *mut core::ffi::c_void), (0 as i32), (80u64));
    memset((((((&raw mut (*(c_state)).dyn_hdr_meta)) as *mut sde_connector_dyn_hdr_metadata)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (*(dp_panel)).link_bw_code = (0 as u32);
    (*(dp_panel)).lane_count = (0 as u32);
    return rc;
}

// source line 1550
unsafe extern "C" fn dp_panel_hdr_supported(mut dp_panel: *mut dp_panel) -> bool {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_hdr_supported\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((0 as i32)) != 0;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    return (((((((((*(panel)).major) as i32)) >= ((1 as i32)))) && (((((*(panel)).vsc_supported) as i32)) != 0))) && ((((((((*(panel)).minor) as i32)) >= ((4 as i32)))) || (((((*(panel)).vscext_supported) as i32)) != 0))));
}

// source line 1565
unsafe extern "C" fn dp_panel_setup_colorimetry_sdp(mut dp_panel: *mut dp_panel, mut cspace: u32) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut hdr_colorimetry: *mut dp_catalog_vsc_sdp_colorimetry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_vsc_sdp_colorimetry);
    let mut bpc: u8 = 0 as u8;
    let mut colorimetry: u32 = (0 as u32);
    let mut dynamic_range: u32 = (0 as u32);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    hdr_colorimetry = (((&raw mut (*((*(panel)).catalog)).vsc_colorimetry)) as *mut dp_catalog_vsc_sdp_colorimetry);
    core::ptr::write_unaligned(((&raw mut ((*(hdr_colorimetry)).header).HB0)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut ((*(hdr_colorimetry)).header).HB1)) as *mut u8, (((7 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(hdr_colorimetry)).header).HB2)) as *mut u8, (((5 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut ((*(hdr_colorimetry)).header).HB3)) as *mut u8, (((19 as i32)) as u8));
    get_sdp_colorimetry_range(panel, cspace, (((&raw mut (colorimetry))) as *mut u32), (((&raw mut (dynamic_range))) as *mut u32));
    (*((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((16 as i32)) as isize)) = (((((0 as u32)) | (colorimetry))) as u8);
    (*((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((17 as i32)) as isize)) = ((((dynamic_range) << (((7 as i32)) as u32))) as u8);
    bpc = (({ let __a: u32 = ((*(dp_panel)).pinfo).bpp; let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    match ((((bpc) as i32)) as i128) {
        8 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((17 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((17 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((0 as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { let __lp = ((((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((17 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as u8))); *__lp = __nv; __nv };
            break '__kf_sw_1;
        },
    }
    (*((((&raw mut (*(hdr_colorimetry)).data)) as *mut u8)).wrapping_offset(((18 as i32)) as isize)) = (((1 as i32)) as u8);
}

// source line 1609
unsafe extern "C" fn dp_panel_setup_hdr_if(mut panel: *mut dp_panel_private) {
    let mut shdr_if: *mut dp_sdp_header = (((&raw mut (*((*(panel)).catalog)).shdr_if_sdp)) as *mut dp_sdp_header);
    core::ptr::write_unaligned(((&raw mut (*(shdr_if)).HB0)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(shdr_if)).HB1)) as *mut u8, (((135 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(shdr_if)).HB2)) as *mut u8, (((29 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(shdr_if)).HB3)) as *mut u8, (((76 as i32)) as u8));
}

// source line 1621
unsafe extern "C" fn dp_panel_setup_dhdr_vsif(mut panel: *mut dp_panel_private) {
    let mut dhdr_vsif: *mut dp_sdp_header = (((&raw mut (*((*(panel)).catalog)).dhdr_vsif_sdp)) as *mut dp_sdp_header);
    core::ptr::write_unaligned(((&raw mut (*(dhdr_vsif)).HB0)) as *mut u8, (0 as u8));
    core::ptr::write_unaligned(((&raw mut (*(dhdr_vsif)).HB1)) as *mut u8, (((129 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(dhdr_vsif)).HB2)) as *mut u8, (((29 as i32)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(dhdr_vsif)).HB3)) as *mut u8, (((76 as i32)) as u8));
}

// source line 1633
unsafe extern "C" fn dp_panel_setup_misc_colorimetry(mut dp_panel: *mut dp_panel, mut colorspace: u32) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    { let __lp = ((&raw mut (*(catalog)).misc_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((30 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(catalog)).misc_val)) as *mut u32; let __old = *__lp; let __nv = (__old | (((((((get_misc_colorimetry_val(panel, colorspace)) as i32)) << (((1 as i32)) as u32))) as u32))); *__lp = __nv; __nv };
}

// source line 1648
unsafe extern "C" fn dp_panel_set_colorspace(mut dp_panel: *mut dp_panel, mut colorspace: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_panel).is_null())) {
            { {
}
_printk(((b"\x013invalid input\n\0".as_ptr()) as *const u8)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        if (*(panel)).vsc_supported {
            dp_panel_setup_colorimetry_sdp(dp_panel, colorspace);
        } else {
            dp_panel_setup_misc_colorimetry(dp_panel, colorspace);
        }
        if (*(panel)).panel_on {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]panel is ON programming colorspace\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]panel is ON programming colorspace\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            rc = (((*((*(panel)).catalog)).set_colorspace).unwrap_unchecked())((*(panel)).catalog, (*(panel)).vsc_supported);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1684
unsafe extern "C" fn dp_panel_setup_hdr(mut dp_panel: *mut dp_panel, mut hdr_meta: *mut drm_msm_ext_hdr_metadata, mut dhdr_update: bool, mut core_clk_rate: u64, mut flush: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut max_pkts: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut input: dp_tu_dhdr_info = core::mem::zeroed::<dp_tu_dhdr_info>();
    let mut catalog_hdr_meta: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        '__lbl_cached: {
            rc = (0 as i32);
            max_pkts = (0 as i32);
            if (!(!(dp_panel).is_null())) {
                {
                    {
                        ipc_logging_context = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_setup_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
            catalog_hdr_meta = (((&raw mut (*((*(panel)).catalog)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
            if (!(!(hdr_meta).is_null())) {
                if ((*(catalog_hdr_meta)).hdr_state) != 0 {
                    break '__lbl_cached;
                } else {
                    break '__lbl_end;
                }
            }
            (*(panel)).hdr_state = (*(hdr_meta)).hdr_state;
            dp_panel_setup_hdr_if(panel);
            if ((*(panel)).hdr_state) != 0 {
                memcpy(((catalog_hdr_meta) as *mut core::ffi::c_void), ((hdr_meta) as *const core::ffi::c_void), (80u64));
            } else {
                memset(((catalog_hdr_meta) as *mut core::ffi::c_void), (0 as i32), (80u64));
            }
        } // label: cached
        if dhdr_update {
            dp_panel_setup_dhdr_vsif(panel);
            (input).mdp_clk = ((core_clk_rate) as u32);
            (input).lclk = ((drm_dp_bw_code_to_link_rate(((((*((*(panel)).link)).link_params).bw_code) as u8))) as u32);
            (input).nlanes = ((*((*(panel)).link)).link_params).lane_count;
            (input).pclk = ((*(dp_panel)).pinfo).pixel_clk_khz;
            (input).h_active = ((*(dp_panel)).pinfo).h_active;
            (input).mst_target_sc = (*(dp_panel)).mst_target_sc;
            (input).mst_en = (*(dp_panel)).mst_state;
            (input).fec_en = (*(dp_panel)).fec_en;
            max_pkts = ((dp_tu_dhdr_pkt_limit((((&raw mut (input))) as *mut dp_tu_dhdr_info))) as i32);
        }
        if (*(panel)).panel_on {
            (*((*(panel)).catalog)).stream_id = (*(dp_panel)).stream_id;
            (((*((*(panel)).catalog)).config_hdr).unwrap_unchecked())((*(panel)).catalog, ((*(panel)).hdr_state) != 0, ((max_pkts) as u32), flush);
            if dhdr_update {
                (((*((*(panel)).catalog)).dhdr_flush).unwrap_unchecked())((*(panel)).catalog);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1749
unsafe extern "C" fn dp_panel_spd_config(mut dp_panel: *mut dp_panel) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_spd_config\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(dp_panel)).stream_id) >= ((((2 as i32)) as u32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream id:%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_spd_config\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!((*(dp_panel)).spd_enabled)) {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]SPD Infoframe not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]SPD Infoframe not enabled\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            break '__lbl_end;
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        (*((*(panel)).catalog)).spd_vendor_name = (((&raw mut (*(panel)).spd_vendor_name)) as *mut u8);
        (*((*(panel)).catalog)).spd_product_description = (((&raw mut (*(panel)).spd_product_description)) as *mut u8);
        (*((*(panel)).catalog)).stream_id = (*(dp_panel)).stream_id;
        (((*((*(panel)).catalog)).config_spd).unwrap_unchecked())((*(panel)).catalog);
    } // label: end
    return rc;
    0 as i32
}

// source line 1782
unsafe extern "C" fn dp_panel_config_ctrl(mut dp_panel: *mut dp_panel) {
    let mut config: u32 = (0 as u32);
    let mut tbd: u32 = 0 as u32;
    let mut dpcd: *mut u8 = (((&raw mut (*(dp_panel)).dpcd)) as *mut u8);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut comp_info: *mut msm_compression_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_compression_info);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    comp_info = (((&raw mut ((*(dp_panel)).pinfo).comp_info)) as *mut msm_compression_info);
    { let __old = config; let __nv = (__old | ((((16384 as i32)) as u32))); config = __nv; __nv };
    { let __old = config; let __nv = (__old | ((0 as u32))); config = __nv; __nv };
    tbd = (((*((*(panel)).link)).get_test_bits_depth).unwrap_unchecked())((*(panel)).link, ((*(dp_panel)).pinfo).bpp);
    if ((((tbd) == ((4294967295 as u32)))) || (((((*(comp_info)).enabled) as i32)) != 0)) {
        tbd = (((1 as i32)) as u32);
    }
    { let __old = config; let __nv = (__old | (((tbd) << (((8 as i32)) as u32)))); config = __nv; __nv };
    { let __old = config; let __nv = (__old | (((((((*((*(panel)).link)).link_params).lane_count).wrapping_sub((((1 as i32)) as u32)))) << (((4 as i32)) as u32)))); config = __nv; __nv };
    if drm_dp_enhanced_frame_cap(dpcd) {
        { let __old = config; let __nv = (__old | ((((64 as i32)) as u32))); config = __nv; __nv };
    }
    { let __old = config; let __nv = (__old | ((((4 as i32)) as u32))); config = __nv; __nv };
    { let __old = config; let __nv = (__old | ((((3 as i32)) as u32))); config = __nv; __nv };
    (((*(catalog)).config_ctrl).unwrap_unchecked())(catalog, config);
}

// source line 1818
unsafe extern "C" fn dp_panel_config_misc(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut misc_val: u32 = 0 as u32;
    let mut tb: u32 = 0 as u32;
    let mut cc: u32 = 0 as u32;
    let mut colorspace: u32 = 0 as u32;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    connector = (*(dp_panel)).connector;
    cc = (0 as u32);
    tb = (((*((*(panel)).link)).get_test_bits_depth).unwrap_unchecked())((*(panel)).link, ((*(dp_panel)).pinfo).bpp);
    colorspace = (*((*(connector)).state)).colorspace;
    cc = ((((((get_misc_colorimetry_val(panel, colorspace)) as i32)) << (((1 as i32)) as u32))) as u32);
    misc_val = cc;
    { let __old = misc_val; let __nv = (__old | (((tb) << (((5 as i32)) as u32)))); misc_val = __nv; __nv };
    { let __old = misc_val; let __nv = (__old | ((((1 as u64)) as u32))); misc_val = __nv; __nv };
    if (*(panel)).vsc_supported {
        { let __old = misc_val; let __nv = (__old | ((((16384 as u64)) as u32))); misc_val = __nv; __nv };
    }
    (*(catalog)).misc_val = misc_val;
    (((*(catalog)).config_misc).unwrap_unchecked())(catalog);
}

// source line 1849
unsafe extern "C" fn dp_panel_config_msa(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut rate: u32 = 0 as u32;
    let mut stream_rate_khz: u32 = 0 as u32;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    (*(catalog)).widebus_en = (*(dp_panel)).widebus_en;
    (*(catalog)).pclk_factor = (*(dp_panel)).pclk_factor;
    rate = ((drm_dp_bw_code_to_link_rate(((((*((*(panel)).link)).link_params).bw_code) as u8))) as u32);
    stream_rate_khz = ((*(dp_panel)).pinfo).pixel_clk_khz;
    (((*(catalog)).config_msa).unwrap_unchecked())(catalog, rate, stream_rate_khz);
}

// source line 1868
unsafe extern "C" fn dp_panel_resolution_info(mut panel: *mut dp_panel_private) {
    let mut pinfo: *mut dp_panel_info = (((&raw mut ((*(panel)).dp_panel).pinfo)) as *mut dp_panel_info);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]DP RESOLUTION: active(back|front|width|low)\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]DP RESOLUTION: active(back|front|width|low)\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]DP RESOLUTION: active(back|front|width|low)\n\0".as_ptr()) as *const u8), ((b"dp_panel_resolution_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
        }
    }
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[i][%-4d]%d(%d|%d|%d|%d)x%d(%d|%d|%d|%d)@%dfps %dbpp %dKhz %dLR %dLn\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width, (*(pinfo)).h_active_low, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width, (*(pinfo)).v_active_low, (*(pinfo)).refresh_rate, (*(pinfo)).bpp, (*(pinfo)).pixel_clk_khz, ((*((*(panel)).link)).link_params).bw_code, ((*((*(panel)).link)).link_params).lane_count);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                { {
}
_printk(((b"\x016[drm] [msm-dp-info][%-4d]%d(%d|%d|%d|%d)x%d(%d|%d|%d|%d)@%dfps %dbpp %dKhz %dLR %dLn\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width, (*(pinfo)).h_active_low, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width, (*(pinfo)).v_active_low, (*(pinfo)).refresh_rate, (*(pinfo)).bpp, (*(pinfo)).pixel_clk_khz, ((*((*(panel)).link)).link_params).bw_code, ((*((*(panel)).link)).link_params).lane_count) };
            } else {
                { {
}
_printk(((b"\x016[drm:%s][msm-dp-info][%-4d]%d(%d|%d|%d|%d)x%d(%d|%d|%d|%d)@%dfps %dbpp %dKhz %dLR %dLn\n\0".as_ptr()) as *const u8), ((b"dp_panel_resolution_info\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(pinfo)).h_active, (*(pinfo)).h_back_porch, (*(pinfo)).h_front_porch, (*(pinfo)).h_sync_width, (*(pinfo)).h_active_low, (*(pinfo)).v_active, (*(pinfo)).v_back_porch, (*(pinfo)).v_front_porch, (*(pinfo)).v_sync_width, (*(pinfo)).v_active_low, (*(pinfo)).refresh_rate, (*(pinfo)).bpp, (*(pinfo)).pixel_clk_khz, ((*((*(panel)).link)).link_params).bw_code, ((*((*(panel)).link)).link_params).lane_count) };
            }
        }
    }
}

// source line 1887
unsafe extern "C" fn dp_panel_config_sdp(mut dp_panel: *mut dp_panel, mut en: bool) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    (*((*(panel)).catalog)).stream_id = (*(dp_panel)).stream_id;
    (((*((*(panel)).catalog)).config_sdp).unwrap_unchecked())((*(panel)).catalog, en);
}

// source line 1898
unsafe extern "C" fn dp_panel_hw_cfg(mut dp_panel: *mut dp_panel, mut enable: bool) -> i32 {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    if (!(!(dp_panel).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_hw_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dp_panel)).stream_id) >= ((((2 as i32)) as u32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid stream_id: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid stream_id: %d\n\0".as_ptr()) as *const u8), ((b"dp_panel_hw_cfg\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(dp_panel)).stream_id) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    (*((*(panel)).catalog)).stream_id = (*(dp_panel)).stream_id;
    connector = (*(dp_panel)).connector;
    if enable {
        dp_panel_config_ctrl(dp_panel);
        dp_panel_config_misc(dp_panel);
        dp_panel_config_msa(dp_panel);
        if (*(panel)).vsc_supported {
            dp_panel_setup_colorimetry_sdp(dp_panel, (*((*(connector)).state)).colorspace);
            dp_panel_config_sdp(dp_panel, ((1 as i32)) != 0);
        }
        dp_panel_config_dsc(dp_panel, enable);
        dp_panel_config_tr_unit(dp_panel);
        dp_panel_config_timing(dp_panel);
        dp_panel_resolution_info(panel);
    } else {
        dp_panel_config_sdp(dp_panel, ((0 as i32)) != 0);
    }
    (((*((*(panel)).catalog)).config_dto).unwrap_unchecked())((*(panel)).catalog, (!(enable)));
    return (0 as i32);
}

// source line 1939
unsafe extern "C" fn dp_panel_read_sink_sts(mut dp_panel: *mut dp_panel, mut sts: *mut u8, mut size: u32) -> i32 {
    let mut rlen: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    if (((((!(!(dp_panel).is_null()))) || ((!(!(sts).is_null()))))) || ((!((size) != 0)))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_sts\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((8194 as i32)) as u32), ((sts) as *mut core::ffi::c_void), ((size) as u64))) as i32);
    if ((((rlen) as u32)) != (size)) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]dpcd sink sts fail rlen:%d size:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen, size);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dpcd sink sts fail rlen:%d size:%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_sink_sts\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen, size) };
        }
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    return (0 as i32);
}

// source line 1963
unsafe extern "C" fn dp_panel_update_edid(mut dp_panel: *mut dp_panel, mut edid: *mut edid) -> i32 {
    let mut rc: i32 = 0 as i32;
    (*((*(dp_panel)).edid_ctrl)).edid = edid;
    sde_parse_edid((((*(dp_panel)).edid_ctrl) as *mut core::ffi::c_void));
    rc = _sde_edid_update_modes((*(dp_panel)).connector, (((*(dp_panel)).edid_ctrl) as *mut core::ffi::c_void));
    (*(dp_panel)).audio_supported = drm_detect_monitor_audio(((edid) as *const edid));
    return rc;
}

// source line 1976
unsafe extern "C" fn dp_panel_read_mst_cap(mut dp_panel: *mut dp_panel) -> bool {
    let mut rlen: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut dpcd: u8 = 0 as u8;
    let mut mst_cap: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        mst_cap = ((0 as i32)) != 0;
        if (!(!(dp_panel).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_mst_cap\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((0 as i32)) != 0;
        }
        panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
        rlen = ((drm_dp_dpcd_read((*((*(panel)).aux)).drm_aux, (((33 as i32)) as u32), (((((&raw mut (dpcd))) as *mut u8)) as *mut core::ffi::c_void), (((1 as i32)) as u64))) as i32);
        if ((rlen) < ((1 as i32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]dpcd mstm_cap read failed, rlen=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]dpcd mstm_cap read failed, rlen=%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_read_mst_cap\0".as_ptr()) as *const u8), (*(get_current())).pid, rlen) };
            }
            break '__lbl_end;
        }
        mst_cap = ((if (((((dpcd) as i32)) & ((1 as i32)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    } // label: end
    {
        {
            ipc_logging_context__2 = get_ipc_log_context();
            ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]dp mst-cap: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((mst_cap) as i32));
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]dp mst-cap: %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((mst_cap) as i32));
            } else {
                (0 as i32);
            }
        }
    }
    return mst_cap;
    false
}

// source line 2005
unsafe extern "C" fn dp_panel_convert_to_dp_mode(mut dp_panel: *mut dp_panel, mut drm_mode: *const drm_display_mode, mut dp_mode: *mut dp_display_mode) -> i32 {
    let mut num_components: u32 = (((3 as i32)) as u32);
    let mut default_bpp: u32 = (((24 as i32)) as u32);
    let mut comp_info: *mut msm_compression_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_compression_info);
    let mut dsc_en: bool = ((if ((((((*(dp_mode)).capabilities) as u64)) & ((1 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    let mut rc: i32 = (0 as i32);
    ((*(dp_mode)).timing).h_active = (((*(drm_mode)).hdisplay) as u32);
    ((*(dp_mode)).timing).h_back_porch = (((((((*(drm_mode)).htotal) as i32)).wrapping_sub((((*(drm_mode)).hsync_end) as i32)))) as u32);
    ((*(dp_mode)).timing).h_sync_width = (((((*(drm_mode)).htotal) as u32)).wrapping_sub((((((*(drm_mode)).hsync_start) as u32)).wrapping_add(((*(dp_mode)).timing).h_back_porch))));
    ((*(dp_mode)).timing).h_front_porch = (((((((*(drm_mode)).hsync_start) as i32)).wrapping_sub((((*(drm_mode)).hdisplay) as i32)))) as u32);
    ((*(dp_mode)).timing).h_skew = (((*(drm_mode)).hskew) as u32);
    ((*(dp_mode)).timing).v_active = (((*(drm_mode)).vdisplay) as u32);
    ((*(dp_mode)).timing).v_back_porch = (((((((*(drm_mode)).vtotal) as i32)).wrapping_sub((((*(drm_mode)).vsync_end) as i32)))) as u32);
    ((*(dp_mode)).timing).v_sync_width = (((((*(drm_mode)).vtotal) as u32)).wrapping_sub((((((*(drm_mode)).vsync_start) as u32)).wrapping_add(((*(dp_mode)).timing).v_back_porch))));
    ((*(dp_mode)).timing).v_front_porch = (((((((*(drm_mode)).vsync_start) as i32)).wrapping_sub((((*(drm_mode)).vdisplay) as i32)))) as u32);
    ((*(dp_mode)).timing).refresh_rate = ((drm_mode_vrefresh(drm_mode)) as u32);
    ((*(dp_mode)).timing).pixel_clk_khz = (((*(drm_mode)).clock) as u32);
    ((*(dp_mode)).timing).v_active_low = (((!((!(((((*(drm_mode)).flags) & ((((8 as i32)) as u32)))) != 0))))) as u32);
    ((*(dp_mode)).timing).h_active_low = (((!((!(((((*(drm_mode)).flags) & ((((2 as i32)) as u32)))) != 0))))) as u32);
    ((*(dp_mode)).timing).bpp = ((((*((*(dp_panel)).connector)).display_info).bpc).wrapping_mul(num_components));
    if (!((((*(dp_mode)).timing).bpp) != 0)) {
        ((*(dp_mode)).timing).bpp = default_bpp;
    }
    ((*(dp_mode)).timing).widebus_en = (*(dp_panel)).widebus_en;
    ((*(dp_mode)).timing).dsc_overhead_fp = (0 as i64);
    comp_info = (((&raw mut ((*(dp_mode)).timing).comp_info)) as *mut msm_compression_info);
    (*(comp_info)).src_bpp = default_bpp;
    (*(comp_info)).tgt_bpp = default_bpp;
    (*(comp_info)).comp_type = (0 as u32);
    (*(comp_info)).comp_ratio = (((100 as i32)) as u32);
    (*(comp_info)).enabled = ((0 as i32)) != 0;
    (*(dp_mode)).output_format = (0 as u32);
    if drm_mode_is_420_only((((((&raw mut (*((*(dp_panel)).connector)).display_info)) as *mut drm_display_info)) as *const drm_display_info), drm_mode) {
        (*(dp_mode)).output_format = (((1 as i32)) as u32);
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]YCBCR420 was not supported\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]YCBCR420 was not supported\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    ((*(dp_mode)).timing).bpp = dp_panel_get_mode_bpp(dp_panel, ((*(dp_mode)).timing).bpp, ((*(dp_mode)).timing).pixel_clk_khz, dsc_en);
    if dsc_en {
        if (dp_panel_dsc_prepare_basic_params(comp_info, ((dp_mode) as *const dp_display_mode), dp_panel)) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]prepare DSC basic params failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]prepare DSC basic params failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            { let __lp = ((&raw mut (*(dp_mode)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
            (*(comp_info)).enabled = ((0 as i32)) != 0;
            return ((11 as i32)).wrapping_neg();
        }
        rc = sde_dsc_populate_dsc_config((((&raw mut ((*(comp_info)).dsc_info).config)) as *mut drm_dsc_config), (0 as i32), (0 as u64));
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed populating dsc params \n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed populating dsc params \n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            { let __lp = ((&raw mut (*(dp_mode)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
            (*(comp_info)).enabled = ((0 as i32)) != 0;
            return ((11 as i32)).wrapping_neg();
        }
        rc = sde_dsc_populate_dsc_private_params((((&raw mut (*(comp_info)).dsc_info)) as *mut msm_display_dsc_info), ((((*(dp_mode)).timing).h_active) as i32), ((*(dp_mode)).timing).widebus_en);
        if (rc) != 0 {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]failed populating other dsc params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]failed populating other dsc params\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            { let __lp = ((&raw mut (*(dp_mode)).capabilities)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
            (*(comp_info)).enabled = ((0 as i32)) != 0;
            return ((11 as i32)).wrapping_neg();
        }
        dp_panel_dsc_pclk_param_calc(dp_panel, comp_info, dp_mode);
    }
    (*(dp_mode)).fec_overhead_fp = (*(dp_panel)).fec_overhead_fp;
    return rc;
}

// source line 2109
unsafe extern "C" fn dp_panel_update_pps(mut dp_panel: *mut dp_panel, mut pps_cmd: *mut u8) {
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    (*(catalog)).stream_id = (*(dp_panel)).stream_id;
    (((*(catalog)).pps_flush).unwrap_unchecked())(catalog);
}

// source line 2121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_get_src_crc(mut dp_panel: *mut dp_panel, mut crc: *mut u16) -> i32 {
    let mut catalog: *mut dp_catalog_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_catalog_panel);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    catalog = (*(panel)).catalog;
    return (((*(catalog)).get_src_crc).unwrap_unchecked())(catalog, crc);
}

// source line 2132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_get_sink_crc(mut dp_panel: *mut dp_panel, mut crc: *mut u16) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut drm_aux: *mut drm_dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_aux);
    let mut crc_bytes: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    drm_aux = (*((*(panel)).aux)).drm_aux;
    rc = ((drm_dp_dpcd_read(drm_aux, (((576 as i32)) as u32), (((((&raw mut (crc_bytes))) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u64))) as i32);
    if ((rc) != ((6 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read sink CRC, ret:%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read sink CRC, ret:%d\n\0".as_ptr()) as *const u8), ((b"dp_panel_get_sink_crc\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        }
        return ((5 as i32)).wrapping_neg();
    }
    rc = (0 as i32);
    (*(crc).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
    (*(crc).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
    (*(crc).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut (crc_bytes))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u16);
    return rc;
}

// source line 2160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_sink_crc_enable(mut dp_panel: *mut dp_panel, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut drm_aux: *mut drm_dp_aux = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_dp_aux);
    let mut ret: i64 = 0 as i64;
    let mut buf: u8 = 0 as u8;
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    drm_aux = (*((*(panel)).aux)).drm_aux;
    if (((((*(dp_panel)).link_info).capabilities) & ((((2 as i32)) as u64)))) != 0 {
        ret = drm_dp_dpcd_readb(drm_aux, (((624 as i32)) as u32), (((&raw mut (buf))) as *mut u8));
        if ((ret) != ((((1 as i32)) as i64))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to read CRC cap, ret:%zd\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read CRC cap, ret:%zd\n\0".as_ptr()) as *const u8), ((b"dp_panel_sink_crc_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
            }
            return ((5 as i32)).wrapping_neg();
        }
        ret = drm_dp_dpcd_writeb(drm_aux, (((624 as i32)) as u32), ((((((buf) as i32)) | ((1 as i32)))) as u8));
        if ((ret) != ((((1 as i32)) as i64))) {
            {
                {
                    let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]failed to enable Sink CRC, ret:%zd\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ret);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to enable Sink CRC, ret:%zd\n\0".as_ptr()) as *const u8), ((b"dp_panel_sink_crc_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, ret) };
            }
            return ((5 as i32)).wrapping_neg();
        }
        drm_dp_dpcd_readb(drm_aux, (((624 as i32)) as u32), (((&raw mut (buf))) as *mut u8));
    }
    return rc;
}

// source line 2190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_get_panel_on(mut dp_panel: *mut dp_panel) -> bool {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    return (*(panel)).panel_on;
}

// source line 2199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_get(mut r#in: *mut dp_panel_in) -> *mut dp_panel {
    let mut rc: i32 = 0 as i32;
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut dp_panel: *mut dp_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        rc = (0 as i32);
        if (((((((((!(!((*(r#in)).dev).is_null()))) || ((!(!((*(r#in)).catalog).is_null()))))) || ((!(!((*(r#in)).aux).is_null()))))) || ((!(!((*(r#in)).link).is_null()))))) || ((!(!((*(r#in)).connector).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_panel_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        panel = ((devm_kzalloc((*(r#in)).dev, (1280u64), (3264 as u32))) as *mut dp_panel_private);
        if (!(!(panel).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(panel)).dev = (*(r#in)).dev;
        (*(panel)).aux = (*(r#in)).aux;
        (*(panel)).catalog = (*(r#in)).catalog;
        (*(panel)).link = (*(r#in)).link;
        (*(panel)).parser = (*(r#in)).parser;
        dp_panel = (((&raw mut (*(panel)).dp_panel)) as *mut dp_panel);
        (*(dp_panel)).max_bw_code = (((30 as i32)) as u32);
        (*(dp_panel)).spd_enabled = ((1 as i32)) != 0;
        (*(dp_panel)).link_bw_code = (0 as u32);
        (*(dp_panel)).lane_count = (0 as u32);
        (*(dp_panel)).max_supported_bpp = (((30 as i32)) as u32);
        memcpy((((((&raw mut (*(panel)).spd_vendor_name)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (vendor_name))) as *const u8)) as *const core::ffi::c_void), (8 as u64));
        memcpy((((((&raw mut (*(panel)).spd_product_description)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (product_desc))) as *const u8)) as *const core::ffi::c_void), (16 as u64));
        (*(dp_panel)).connector = (*(r#in)).connector;
        (*(dp_panel)).dsc_feature_enable = (*((*(panel)).parser)).dsc_feature_enable;
        (*(dp_panel)).fec_feature_enable = (*((*(panel)).parser)).fec_feature_enable;
        (*(dp_panel)).dsc_continuous_pps = (*((*(panel)).parser)).dsc_continuous_pps;
        (*(dp_panel)).pclk_factor = (((1 as i32)) as u32);
        if !((*(r#in)).base_panel).is_null() {
            (*(panel)).base = (*(r#in)).base_panel;
            memcpy((((((&raw mut (*(dp_panel)).dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(r#in)).base_panel)).dpcd)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            memcpy((((((&raw mut (*(dp_panel)).dsc_dpcd)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((*(r#in)).base_panel)).dsc_dpcd)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u64));
            memcpy((((((&raw mut (*(dp_panel)).link_info)) as *mut drm_dp_link)) as *mut core::ffi::c_void), (((((&raw mut (*((*(r#in)).base_panel)).link_info)) as *mut drm_dp_link)) as *const core::ffi::c_void), (24u64));
            (*(dp_panel)).mst_state = (*((*(r#in)).base_panel)).mst_state;
            (*(dp_panel)).widebus_en = (*((*(r#in)).base_panel)).widebus_en;
            (*(dp_panel)).fec_en = (*((*(r#in)).base_panel)).fec_en;
            (*(dp_panel)).dsc_en = (*((*(r#in)).base_panel)).dsc_en;
            (*(dp_panel)).fec_overhead_fp = (*((*(r#in)).base_panel)).fec_overhead_fp;
            (*(dp_panel)).sink_dsc_caps = (*((*(r#in)).base_panel)).sink_dsc_caps;
            (*(dp_panel)).pclk_factor = (*((*(r#in)).base_panel)).pclk_factor;
        }
        (*(dp_panel)).init = Some(dp_panel_init_panel_info);
        (*(dp_panel)).deinit = Some(dp_panel_deinit_panel_info);
        (*(dp_panel)).hw_cfg = Some(dp_panel_hw_cfg);
        (*(dp_panel)).read_sink_caps = Some(dp_panel_read_sink_caps);
        (*(dp_panel)).get_mode_bpp = Some(dp_panel_get_mode_bpp);
        (*(dp_panel)).get_modes = Some(dp_panel_get_modes);
        (*(dp_panel)).handle_sink_request = Some(dp_panel_handle_sink_request);
        (*(dp_panel)).set_lttpr_mode = Some(dp_panel_set_lttpr_mode);
        (*(dp_panel)).tpg_config = Some(dp_panel_tpg_config);
        (*(dp_panel)).spd_config = Some(dp_panel_spd_config);
        (*(dp_panel)).setup_hdr = Some(dp_panel_setup_hdr);
        (*(dp_panel)).set_colorspace = Some(dp_panel_set_colorspace);
        (*(dp_panel)).hdr_supported = Some(dp_panel_hdr_supported);
        (*(dp_panel)).set_stream_info = Some(dp_panel_set_stream_info);
        (*(dp_panel)).read_sink_status = Some(dp_panel_read_sink_sts);
        (*(dp_panel)).update_edid = Some(dp_panel_update_edid);
        (*(dp_panel)).read_mst_cap = Some(dp_panel_read_mst_cap);
        (*(dp_panel)).convert_to_dp_mode = Some(dp_panel_convert_to_dp_mode);
        (*(dp_panel)).update_pps = Some(dp_panel_update_pps);
        (*(dp_panel)).get_src_crc = Some(dp_panel_get_src_crc);
        (*(dp_panel)).get_sink_crc = Some(dp_panel_get_sink_crc);
        (*(dp_panel)).sink_crc_enable = Some(dp_panel_sink_crc_enable);
        (*(dp_panel)).get_panel_on = Some(dp_panel_get_panel_on);
        sde_conn = { {
}
((((((((*(dp_panel)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        (*(sde_conn)).drv_panel = ((dp_panel) as *mut core::ffi::c_void);
        dp_panel_edid_register(panel);
        return dp_panel;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut dp_panel);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel)
}

// source line 2292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_panel_put(mut dp_panel: *mut dp_panel) {
    let mut panel: *mut dp_panel_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_panel_private);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(dp_panel).is_null())) {
        return;
    }
    panel = { {
}
(((((((dp_panel) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_panel_private) };
    dp_panel_edid_deregister(panel);
    sde_conn = { {
}
((((((((*(dp_panel)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if !(sde_conn).is_null() {
        (*(sde_conn)).drv_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    devm_kfree((*(panel)).dev, ((panel) as *const core::ffi::c_void));
}

