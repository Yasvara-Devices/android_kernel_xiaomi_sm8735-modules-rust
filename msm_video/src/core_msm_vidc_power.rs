// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_power
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_power.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t25_trace_msm_vidc_perf_power_scale"]
    fn trace_msm_vidc_perf_power_scale(inst: *mut msm_vidc_inst, clk_freq: u64, bw_ddr: u64, bw_llcc: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static LUT: [lut; 12] = unsafe { { let mut __init: [lut; 12] = core::mem::zeroed();
__init[0].frame_size = (921600 as i32);
__init[0].frame_rate = (30 as i32);
__init[0].bitrate = (((14 as i32)) as u64);
__init[0].compression_ratio[0].bpp = (8 as i32);
__init[0].compression_ratio[0].ratio = (83886 as u64);
__init[0].compression_ratio[1].bpp = (10 as i32);
__init[0].compression_ratio[1].ratio = (80609 as u64);
__init[1].frame_size = (921600 as i32);
__init[1].frame_rate = (60 as i32);
__init[1].bitrate = (((22 as i32)) as u64);
__init[1].compression_ratio[0].bpp = (8 as i32);
__init[1].compression_ratio[0].ratio = (83886 as u64);
__init[1].compression_ratio[1].bpp = (10 as i32);
__init[1].compression_ratio[1].ratio = (80609 as u64);
__init[2].frame_size = (2088960 as i32);
__init[2].frame_rate = (30 as i32);
__init[2].bitrate = (((40 as i32)) as u64);
__init[2].compression_ratio[0].bpp = (8 as i32);
__init[2].compression_ratio[0].ratio = (83886 as u64);
__init[2].compression_ratio[1].bpp = (10 as i32);
__init[2].compression_ratio[1].ratio = (80609 as u64);
__init[3].frame_size = (2088960 as i32);
__init[3].frame_rate = (60 as i32);
__init[3].bitrate = (((64 as i32)) as u64);
__init[3].compression_ratio[0].bpp = (8 as i32);
__init[3].compression_ratio[0].ratio = (83886 as u64);
__init[3].compression_ratio[1].bpp = (10 as i32);
__init[3].compression_ratio[1].ratio = (80609 as u64);
__init[4].frame_size = (3686400 as i32);
__init[4].frame_rate = (30 as i32);
__init[4].bitrate = (((64 as i32)) as u64);
__init[4].compression_ratio[0].bpp = (8 as i32);
__init[4].compression_ratio[0].ratio = (82575 as u64);
__init[4].compression_ratio[1].bpp = (10 as i32);
__init[4].compression_ratio[1].ratio = (79953 as u64);
__init[5].frame_size = (3686400 as i32);
__init[5].frame_rate = (60 as i32);
__init[5].bitrate = (((102 as i32)) as u64);
__init[5].compression_ratio[0].bpp = (8 as i32);
__init[5].compression_ratio[0].ratio = (82575 as u64);
__init[5].compression_ratio[1].bpp = (10 as i32);
__init[5].compression_ratio[1].ratio = (79953 as u64);
__init[6].frame_size = (8294400 as i32);
__init[6].frame_rate = (30 as i32);
__init[6].bitrate = (((84 as i32)) as u64);
__init[6].compression_ratio[0].bpp = (8 as i32);
__init[6].compression_ratio[0].ratio = (82575 as u64);
__init[6].compression_ratio[1].bpp = (10 as i32);
__init[6].compression_ratio[1].ratio = (79953 as u64);
__init[7].frame_size = (8294400 as i32);
__init[7].frame_rate = (60 as i32);
__init[7].bitrate = (((134 as i32)) as u64);
__init[7].compression_ratio[0].bpp = (8 as i32);
__init[7].compression_ratio[0].ratio = (82575 as u64);
__init[7].compression_ratio[1].bpp = (10 as i32);
__init[7].compression_ratio[1].ratio = (79953 as u64);
__init[8].frame_size = (8847360 as i32);
__init[8].frame_rate = (30 as i32);
__init[8].bitrate = (((88 as i32)) as u64);
__init[8].compression_ratio[0].bpp = (8 as i32);
__init[8].compression_ratio[0].ratio = (82575 as u64);
__init[8].compression_ratio[1].bpp = (10 as i32);
__init[8].compression_ratio[1].ratio = (79953 as u64);
__init[9].frame_size = (8847360 as i32);
__init[9].frame_rate = (60 as i32);
__init[9].bitrate = (((141 as i32)) as u64);
__init[9].compression_ratio[0].bpp = (8 as i32);
__init[9].compression_ratio[0].ratio = (82575 as u64);
__init[9].compression_ratio[1].bpp = (10 as i32);
__init[9].compression_ratio[1].ratio = (79953 as u64);
__init[10].frame_size = (9437184 as i32);
__init[10].frame_rate = (30 as i32);
__init[10].bitrate = (((96 as i32)) as u64);
__init[10].compression_ratio[0].bpp = (8 as i32);
__init[10].compression_ratio[0].ratio = (82575 as u64);
__init[10].compression_ratio[1].bpp = (10 as i32);
__init[10].compression_ratio[1].ratio = (79953 as u64);
__init[11].frame_size = (9437184 as i32);
__init[11].frame_rate = (60 as i32);
__init[11].bitrate = (((154 as i32)) as u64);
__init[11].compression_ratio[0].bpp = (8 as i32);
__init[11].compression_ratio[0].ratio = (82575 as u64);
__init[11].compression_ratio[1].bpp = (10 as i32);
__init[11].compression_ratio[1].ratio = (79953 as u64);
__init } };
}
use __globals::LUT;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __lut(mut width: i32, mut height: i32, mut fps: i32) -> *const lut {
    let mut frame_size: i32 = ((height).wrapping_mul(width));
    let mut c: i32 = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if ((((((*((((&raw const (LUT))) as *const lut)).wrapping_offset((c) as isize))).frame_size) >= (frame_size))) && (((((*((((&raw const (LUT))) as *const lut)).wrapping_offset((c) as isize))).frame_rate) >= (fps)))) {
                return (((((((&raw const (LUT))) as *const lut)).wrapping_offset((c) as isize))) as *const lut);
            }
        }
        if !((((({ let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }) as u64)) < ((12 as u64)))) { break '__kf_loop_1; }
    }
    return (((((((&raw const (LUT))) as *const lut)).wrapping_offset(((11 as u64)) as isize))) as *const lut);
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __compression_ratio(mut entry: *const lut, mut bpp: i32) -> u64 {
    let mut c: i32 = (0 as i32);
    {
        c = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((c) < ((5 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (*(entry)).compression_ratio)) as *const __anon_rec_88c995b27854)).wrapping_offset((c) as isize))).bpp) == (bpp)) {
                return ((*((((&raw const (*(entry)).compression_ratio)) as *const __anon_rec_88c995b27854)).wrapping_offset((c) as isize))).ratio;
            }
        }
    }
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Shouldn't be here, LUT possibly corrupted?\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_video_msm_vidc_power_4();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (0 as u64);
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __dump(mut dump: *mut dump, mut len: i32) {
    let mut c: i32 = (0 as i32);
    {
        c = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = c; let __nv = (__old).wrapping_add(1); c = __nv; __nv }; }
            if !(((c) < (len))) { break '__kf_loop_1; }
            let mut format_line: [u8; 128] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            let mut formatted_line: [u8; 128] = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            if ((((*(dump).wrapping_offset((c) as isize))).val) == ((((3735928559 as u32)) as u64))) {
                snprintf((((&raw mut (formatted_line))) as *mut u8), (128u64), ((b"%s\n\0".as_ptr()) as *const u8), ((*(dump).wrapping_offset((c) as isize))).key);
            } else {
                let mut fp_format: bool = (!((strcmp(((((*(dump).wrapping_offset((c) as isize))).format) as *const u8), ((b"%FP\0".as_ptr()) as *const u8))) != 0));
                if (!(fp_format)) {
                    snprintf((((&raw mut (format_line))) as *mut u8), (128u64), ((b"    %-35s: %s\n\0".as_ptr()) as *const u8), ((*(dump).wrapping_offset((c) as isize))).key, ((*(dump).wrapping_offset((c) as isize))).format);
                    snprintf((((&raw mut (formatted_line))) as *mut u8), (128u64), (((((&raw mut (format_line))) as *mut u8)) as *const u8), ((*(dump).wrapping_offset((c) as isize))).val);
                } else {
                    let mut integer_part: u64 = 0 as u64;
                    let mut fractional_part: u64 = 0 as u64;
                    integer_part = fp_int(((*(dump).wrapping_offset((c) as isize))).val);
                    fractional_part = fp_frac(((*(dump).wrapping_offset((c) as isize))).val);
                    snprintf((((&raw mut (formatted_line))) as *mut u8), (128u64), ((b"    %-35s: %zd + %zd/%zd\n\0".as_ptr()) as *const u8), ((*(dump).wrapping_offset((c) as isize))).key, integer_part, fractional_part, fp_frac_base());
                }
            }
            {
                if (((msm_vidc_debug) & ((((32 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s\0".as_ptr()) as *const u8), ((b"bus \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (((&raw mut (formatted_line))) as *mut u8)) };
                }
            }
        }
    }
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_max_freq(mut inst: *mut msm_vidc_inst) -> u64 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut freq_tbl: *mut frequency_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frequency_table);
    let mut freq: u64 = (0 as u64);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(!((*(core)).freq_tbl).is_null()))) || ((!(((*(core)).freq_tbl_count) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid frequency table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_max_freq\0".as_ptr()) as *const u8)) };
            }
        }
        return freq;
    }
    freq_tbl = (*(core)).freq_tbl;
    freq = ((*(freq_tbl).wrapping_offset(((0 as i32)) as isize))).freq;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: rate = %llu\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_max_freq\0".as_ptr()) as *const u8), freq) };
        }
    }
    return freq;
}

// source line 111
unsafe extern "C" fn fill_dynamic_stats(mut inst: *mut msm_vidc_inst, mut vote_data: *mut vidc_bus_vote_data) -> i32 {
    let mut temp: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut next: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut cf: u32 = (((262144 as i32)) as u32);
    let mut cr: u32 = (((65536 as i32)) as u32);
    let mut input_cr: u32 = (((327680 as i32)) as u32);
    let mut frame_size: u32 = 0 as u32;
    if (((*(inst)).power).fw_cr) != 0 {
        cr = ((*(inst)).power).fw_cr;
    }
    if (((*(inst)).power).fw_cf) != 0 {
        cf = ((*(inst)).power).fw_cf;
        frame_size = (({ let __a: i32 = (({ let __a: i32 = msm_vidc_get_mbs_per_frame(inst); let __b: i32 = (256 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((3 as i32))); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if (frame_size) != 0 {
            cf = { let __a: u32 = cf; let __b: u32 = frame_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
    {
        { { let __v: *mut msm_vidc_input_cr_data = { {
}
((((((((*((((&raw mut (*(inst)).enc_input_crs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; temp = __v; __v }; { let __v: *mut msm_vidc_input_cr_data = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_input_cr_data = next; temp = __v; __v }; { let __v: *mut msm_vidc_input_cr_data = { {
}
(((((((((*(next)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).enc_input_crs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            input_cr = { let mut __UNIQUE_ID_x__712: u32 = input_cr;
let mut __UNIQUE_ID_y__713: u32 = (*(temp)).input_cr;
{
    {
    }
}
(if ((__UNIQUE_ID_x__712) < (__UNIQUE_ID_y__713)) { __UNIQUE_ID_x__712 } else { __UNIQUE_ID_y__713 }) };
        }
    }
    (*(vote_data)).compression_ratio = ((cr) as i32);
    (*(vote_data)).complexity_factor = ((cf) as i32);
    (*(vote_data)).input_cr = ((input_cr) as i32);
    cf = { let mut __UNIQUE_ID_v__715: u32 = cf;
let mut __UNIQUE_ID_l__716: u32 = (((65536 as i32)) as u32);
let mut __UNIQUE_ID_h__717: u32 = (((262144 as i32)) as u32);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__715) >= (__UNIQUE_ID_h__717)) { __UNIQUE_ID_h__717 } else { (if ((__UNIQUE_ID_v__715) <= (__UNIQUE_ID_l__716)) { __UNIQUE_ID_l__716 } else { __UNIQUE_ID_v__715 }) }) };
    cr = { let mut __UNIQUE_ID_v__720: u32 = cr;
let mut __UNIQUE_ID_l__721: u32 = (((65536 as i32)) as u32);
let mut __UNIQUE_ID_h__722: u32 = (((327680 as i32)) as u32);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__720) >= (__UNIQUE_ID_h__722)) { __UNIQUE_ID_h__722 } else { (if ((__UNIQUE_ID_v__720) <= (__UNIQUE_ID_l__721)) { __UNIQUE_ID_l__721 } else { __UNIQUE_ID_v__720 }) }) };
    input_cr = { let mut __UNIQUE_ID_v__725: u32 = input_cr;
let mut __UNIQUE_ID_l__726: u32 = (((65536 as i32)) as u32);
let mut __UNIQUE_ID_h__727: u32 = (((327680 as i32)) as u32);
{
    {
    }
}
{
    {
    }
}
(if ((__UNIQUE_ID_v__725) >= (__UNIQUE_ID_h__727)) { __UNIQUE_ID_h__727 } else { (if ((__UNIQUE_ID_v__725) <= (__UNIQUE_ID_l__726)) { __UNIQUE_ID_l__726 } else { __UNIQUE_ID_v__725 }) }) };
    if ((input_cr) == ((((65536 as i32)) as u32))) {
        input_cr = (0 as u32);
    }
    (*(vote_data)).compression_ratio = ((cr) as i32);
    (*(vote_data)).complexity_factor = ((cf) as i32);
    (*(vote_data)).input_cr = ((input_cr) as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Input CR = %d Recon CR = %d Complexity Factor = %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(vote_data)).input_cr, (*(vote_data)).compression_ratio, (*(vote_data)).complexity_factor) };
        }
    }
    return (0 as i32);
}

// source line 167
unsafe extern "C" fn msm_vidc_set_buses(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut total_bw_ddr: u64 = (0 as u64);
    let mut total_bw_llcc: u64 = (0 as u64);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        temp = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(temp)).max_input_data_size) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((*(temp)).active)) {
                continue '__kf_loop_1;
            }
            if ((((*(temp)).power).power_mode) == ((((2 as i32)) as u32))) {
                total_bw_ddr = { let __v: u64 = (((((2147483647 as u32)) as i32)) as u64); total_bw_llcc = __v; __v };
                break '__kf_loop_1;
            }
            { let __old = total_bw_ddr; let __nv = __old.wrapping_add(((((*(temp)).power).ddr_bw) as u64)); total_bw_ddr = __nv; __nv };
            { let __old = total_bw_llcc; let __nv = __old.wrapping_add(((((*(temp)).power).sys_cache_bw) as u64)); total_bw_llcc = __nv; __nv };
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    if (!((total_bw_ddr) != 0)) {
        total_bw_ddr = (((1000 as i32)) as u64);
    }
    if (msm_vidc_ddr_bw) != 0 {
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: msm_vidc_ddr_bw %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), msm_vidc_ddr_bw) };
            }
        }
        total_bw_ddr = ((msm_vidc_ddr_bw) as u64);
    }
    if (msm_vidc_llc_bw) != 0 {
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: msm_vidc_llc_bw %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), msm_vidc_llc_bw) };
            }
        }
        total_bw_llcc = ((msm_vidc_llc_bw) as u64);
    }
    rc = venus_hfi_scale_buses(inst, total_bw_ddr, total_bw_llcc);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_scale_buses(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut vote_data: *mut vidc_bus_vote_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vidc_bus_vote_data);
    let mut out_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut inp_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut operating_rate: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut color_format: u32 = 0 as u32;
    '__lbl_set_buses: {
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        vote_data = (((&raw mut (*(inst)).bus_data)) as *mut vidc_bus_vote_data);
        (*(vote_data)).power_mode = (0 as u32);
        if ((((((*(inst)).power).buffer_counter) < ((((16 as i32)) as u32)))) || ((((is_image_session(inst)) as i32)) != 0)) {
            (*(vote_data)).power_mode = (((2 as i32)) as u32);
        }
        if (((*(vote_data)).power_mode) == ((((2 as i32)) as u32))) {
            break '__lbl_set_buses;
        }
        out_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        inp_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        (*(vote_data)).codec = (*(inst)).codec;
        (*(vote_data)).input_width = ((core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).width)) as *const u32)) as i32);
        (*(vote_data)).input_height = ((core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).height)) as *const u32)) as i32);
        (*(vote_data)).output_width = ((core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).width)) as *const u32)) as i32);
        (*(vote_data)).output_height = ((core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).height)) as *const u32)) as i32);
        (*(vote_data)).lcu_size = (((if (((((*(inst)).codec) == ((((2 as i32)) as u32)))) || ((((*(inst)).codec) == ((((4 as i32)) as u32))))) { (32 as i32) } else { (16 as i32) })) as u32);
        if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
            (*(vote_data)).lcu_size = (((if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((169 as i32)) as isize))).value) != 0 { (128 as i32) } else { (64 as i32) })) as u32);
        }
        (*(vote_data)).fps = (*(inst)).max_rate;
        if is_encode_session(inst) {
            (*(vote_data)).domain = (((1 as i32)) as u32);
            (*(vote_data)).bitrate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as i32);
            (*(vote_data)).rotation = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((103 as i32)) as isize))).value) as i32);
            (*(vote_data)).b_frames_enabled = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value) > ((0 as i64)));
            frame_rate = ((msm_vidc_get_frame_rate(inst)) as u32);
            operating_rate = (*(inst)).max_rate;
            if (((((frame_rate) != 0) && ((operating_rate) != 0))) && (((operating_rate) > (frame_rate)))) {
                (*(vote_data)).bitrate = (((({ let __a: u32 = (((*(vote_data)).bitrate) as u32); let __b: u32 = frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(operating_rate))) as i32);
            }
            (*(vote_data)).num_formats = (1 as i32);
            (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_scale_buses\0".as_ptr()) as *const u8));
            (*(vote_data)).vpss_preprocessing_enabled = (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((68 as i32)) as isize))).value) != 0;
        } else {
            if is_decode_session(inst) {
                (*(vote_data)).domain = (((2 as i32)) as u32);
                (*(vote_data)).bitrate = (((((((*(inst)).max_input_data_size).wrapping_mul((*(vote_data)).fps))).wrapping_mul((((8 as i32)) as u32)))) as i32);
                color_format = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_scale_buses\0".as_ptr()) as *const u8));
                if is_linear_colorformat(color_format) {
                    (*(vote_data)).num_formats = (2 as i32);
                    if is_10bit_colorformat(color_format) {
                        (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (8 as u32);
                    } else {
                        (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (2 as u32);
                    }
                    (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = color_format;
                } else {
                    if (((((*(inst)).codec) == ((((16 as i32)) as u32)))) && ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((168 as i32)) as isize))).value) != 0)) {
                        (*(vote_data)).num_formats = (2 as i32);
                        (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = { let __lp = ((((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __v: u32 = color_format; *__lp = __v; __v };
                    } else {
                        (*(vote_data)).num_formats = (1 as i32);
                        (*((((&raw mut (*(vote_data)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = color_format;
                    }
                }
            }
        }
        (*(vote_data)).work_mode = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) as u32);
        if (*(core)).is_subcache_set_to_fw {
            (*(vote_data)).use_sys_cache = ((1 as i32)) != 0;
        }
        (*(vote_data)).num_vpp_pipes = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((21 as i32)) as isize))).value) as u32);
        fill_dynamic_stats(inst, vote_data);
        (if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).calc_bw).is_some())) { (((*((*(core)).session_ops)).calc_bw).unwrap_unchecked())(inst, vote_data) } else { (0 as i32) });
        ((*(inst)).power).ddr_bw = (((*(vote_data)).calc_bw_ddr) as u32);
        ((*(inst)).power).sys_cache_bw = (((*(vote_data)).calc_bw_llcc) as u32);
        if (!((((*(inst)).stats).avg_bw_llcc) != 0)) {
            ((*(inst)).stats).avg_bw_llcc = ((*(inst)).power).sys_cache_bw;
        } else {
            ((*(inst)).stats).avg_bw_llcc = { let __a: u32 = ((((*(inst)).stats).avg_bw_llcc).wrapping_add(((*(inst)).power).sys_cache_bw)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if (!((((*(inst)).stats).avg_bw_ddr) != 0)) {
            ((*(inst)).stats).avg_bw_ddr = ((*(inst)).power).ddr_bw;
        } else {
            ((*(inst)).stats).avg_bw_ddr = { let __a: u32 = ((((*(inst)).stats).avg_bw_ddr).wrapping_add(((*(inst)).power).ddr_bw)); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    } // label: set_buses
    ((*(inst)).power).power_mode = (*(vote_data)).power_mode;
    rc = msm_vidc_set_buses(inst);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
    0 as i32
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_clocks(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut freq: u64 = 0 as u64;
    let mut rate: u64 = (0 as u64);
    let mut increment: bool = false;
    let mut decrement: bool = false;
    let mut i: i32 = (0 as i32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(!((*(core)).freq_tbl).is_null()))) || ((!(((*(core)).freq_tbl_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid frequency table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_set_clocks\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    increment = ((0 as i32)) != 0;
    decrement = ((1 as i32)) != 0;
    freq = (0 as u64);
    {
        temp = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((*(temp)).max_input_data_size) != 0)) {
                continue '__kf_loop_1;
            }
            if (!((*(temp)).active)) {
                continue '__kf_loop_1;
            }
            { let __old = freq; let __nv = __old.wrapping_add(((*(temp)).power).min_freq); freq = __nv; __nv };
            if (msm_vidc_clock_voting) != 0 {
                {
                    if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: msm_vidc_clock_voting %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), msm_vidc_clock_voting) };
                    }
                }
                freq = ((msm_vidc_clock_voting) as u64);
                decrement = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
            if (((((*(temp)).power).dcvs_flags) & ((((1 as i32)) as u32)))) != 0 {
                increment = ((1 as i32)) != 0;
            }
            if (!((((((*(temp)).power).dcvs_flags) & ((((2 as i32)) as u32)))) != 0)) {
                decrement = ((0 as i32)) != 0;
            }
        }
    }
    {
        i = (((((*(core)).freq_tbl_count).wrapping_sub((((1 as i32)) as u32)))) as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            rate = ((*((*(core)).freq_tbl).wrapping_offset((i) as isize))).freq;
            if ((rate) >= (freq)) {
                break '__kf_loop_2;
            }
        }
    }
    if ((i) < ((0 as i32))) {
        i = (0 as i32);
    }
    if increment {
        if ((i) > ((0 as i32))) {
            rate = ((*((*(core)).freq_tbl).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).freq;
        }
    } else {
        if decrement {
            if ((i) < (((((((*((*(core)).platform)).data).freq_tbl_size).wrapping_sub((((1 as i32)) as u32)))) as i32))) {
                rate = ((*((*(core)).freq_tbl).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).freq;
            }
        }
    }
    ((*(core)).power).clk_freq = ((((rate) as u32)) as u64);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: clock rate %llu requested %llu increment %d decrement %d\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_clocks\0".as_ptr()) as *const u8), rate, freq, ((increment) as i32), ((decrement) as i32)) };
        }
    }
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    rc = venus_hfi_scale_clocks(inst, rate);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 411
unsafe extern "C" fn msm_vidc_apply_dcvs(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bufs_with_fw: i32 = 0 as i32;
    let mut power: *mut msm_vidc_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_power);
    '__lbl_exit: {
        rc = (0 as i32);
        bufs_with_fw = (0 as i32);
        if (!(((*(inst)).power).dcvs_mode)) {
            return (0 as i32);
        }
        power = (((&raw mut (*(inst)).power)) as *mut msm_vidc_power);
        if is_decode_session(inst) {
            bufs_with_fw = msm_vidc_num_buffers(inst, (((2 as i32)) as u32), (((8 as i32)) as u32));
        } else {
            bufs_with_fw = msm_vidc_num_buffers(inst, (((1 as i32)) as u32), (((8 as i32)) as u32));
        }
        { let __old = bufs_with_fw; let __nv = __old.wrapping_add((1 as i32)); bufs_with_fw = __nv; __nv };
        if ((((bufs_with_fw) as u32)) >= ((*(power)).max_threshold)) {
            (*(power)).dcvs_flags = (((1 as i32)) as u32);
            break '__lbl_exit;
        } else {
            if ((((bufs_with_fw) as u32)) < ((*(power)).min_threshold)) {
                (*(power)).dcvs_flags = (((2 as i32)) as u32);
                break '__lbl_exit;
            }
        }
        if is_encode_session(inst) {
            (*(power)).dcvs_flags = (0 as u32);
            break '__lbl_exit;
        }
        if ((((((((*(power)).dcvs_flags) & ((((2 as i32)) as u32)))) != 0) && (((((bufs_with_fw) as u32)) >= ((*(power)).nom_threshold))))) || (((((((*(power)).dcvs_flags) & ((((1 as i32)) as u32)))) != 0) && (((((bufs_with_fw) as u32)) <= ((*(power)).nom_threshold)))))) {
            (*(power)).dcvs_flags = (0 as u32);
        }
    } // label: exit
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: dcvs: bufs_with_fw %d th[%d %d %d] flags %#x\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), bufs_with_fw, (*(power)).min_threshold, (*(power)).nom_threshold, (*(power)).max_threshold, (*(power)).dcvs_flags) };
        }
    }
    return rc;
    0 as i32
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_scale_clocks(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if ((((((((((*(inst)).power).buffer_counter) < ((((16 as i32)) as u32)))) || ((((is_image_session(inst)) as i32)) != 0))) || ((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0))) || ((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0)) {
        ((*(inst)).power).min_freq = msm_vidc_max_freq(inst);
        ((*(inst)).power).dcvs_flags = (0 as u32);
    } else {
        if (msm_vidc_clock_voting) != 0 {
            ((*(inst)).power).min_freq = ((msm_vidc_clock_voting) as u64);
            ((*(inst)).power).dcvs_flags = (0 as u32);
        } else {
            ((*(inst)).power).min_freq = (if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).calc_freq).is_some())) { (((*((*(core)).session_ops)).calc_freq).unwrap_unchecked())(inst, (*(inst)).max_input_data_size) } else { (0 as u64) });
            msm_vidc_apply_dcvs(inst);
        }
    }
    ((*(inst)).power).curr_freq = ((*(inst)).power).min_freq;
    msm_vidc_set_clocks(inst);
    return (0 as i32);
}

// source line 509
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_scale_power(mut inst: *mut msm_vidc_inst, mut scale_buses: bool) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut vbuf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut data_size: u32 = (0 as u32);
    let mut cnt: u32 = (0 as u32);
    let mut fps: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    let mut timestamp_rate: u32 = (0 as u32);
    let mut input_rate: u32 = (0 as u32);
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut curr_time_ns: u64 = 0 as u64;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    curr_time_ns = ktime_get_ns();
    if (!((*(inst)).active)) {
        scale_buses = ((1 as i32)) != 0;
        (*(inst)).active = ((1 as i32)) != 0;
    }
    if ((*(inst)).decode_batch).enable {
        {
            vbuf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).input).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(vbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; vbuf = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(vbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).input).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((((((*(vbuf)).attr) & ((((1 as i32)) as u32)))) != 0) || (((((*(vbuf)).attr) & ((((8 as i32)) as u32)))) != 0)) {
                    { let __old = data_size; let __nv = __old.wrapping_add((*(vbuf)).data_size); data_size = __nv; __nv };
                    { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                }
            }
        }
        if (cnt) != 0 {
            { let __old = data_size; let __nv = { let __b: u32 = cnt; if __b == 0 { core::hint::unreachable_unchecked() } __old / __b }; data_size = __nv; __nv };
        }
    } else {
        {
            vbuf = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).input).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(vbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; vbuf = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(vbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).input).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                data_size = { let mut __UNIQUE_ID_x__730: u32 = data_size;
let mut __UNIQUE_ID_y__731: u32 = (*(vbuf)).data_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__730) > (__UNIQUE_ID_y__731)) { __UNIQUE_ID_x__730 } else { __UNIQUE_ID_y__731 }) };
            }
        }
    }
    (*(inst)).max_input_data_size = data_size;
    frame_rate = ((msm_vidc_get_frame_rate(inst)) as u32);
    operating_rate = ((msm_vidc_get_operating_rate(inst)) as u32);
    fps = { let mut __UNIQUE_ID_x__733: u32 = frame_rate;
let mut __UNIQUE_ID_y__734: u32 = operating_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__733) > (__UNIQUE_ID_y__734)) { __UNIQUE_ID_x__733 } else { __UNIQUE_ID_y__734 }) };
    if (((((is_decode_session(inst)) as i32)) != 0) || ((((((is_encode_session(inst)) as i32)) != 0) && ((!(is_realtime_session(inst))))))) {
        timestamp_rate = ((msm_vidc_get_timestamp_rate(inst)) as u32);
        input_rate = ((msm_vidc_get_input_rate(inst)) as u32);
        if ((timestamp_rate) > (((fps).wrapping_add({ let __a: u32 = fps; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })))) {
            fps = timestamp_rate;
        }
        if ((input_rate) > (fps)) {
            fps = input_rate;
            if (!(is_realtime_session(inst))) {
                fps = ((fps).wrapping_add({ let __a: u32 = fps; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
            }
        }
    }
    (*(inst)).max_rate = fps;
    (*(inst)).last_active_time_ns = curr_time_ns;
    if (!(((*(inst)).max_input_data_size) != 0)) {
        return (0 as i32);
    }
    core_lock(core, ((b"msm_vidc_scale_power\0".as_ptr()) as *const u8));
    {
        temp = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(temp)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if ((temp) == (inst)) {
                continue '__kf_loop_3;
            }
            if (!(is_active_session((*(temp)).last_active_time_ns, curr_time_ns))) {
                (*(temp)).active = ((0 as i32)) != 0;
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_scale_power\0".as_ptr()) as *const u8));
    if (msm_vidc_scale_clocks(inst)) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: failed to scale clock\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
        }
    }
    if scale_buses {
        if (msm_vidc_scale_buses(inst)) != 0 {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: failed to scale bus\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((10 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: power: inst: clk %lld ddr %d llcc %d dcvs flags %#x fps %u (%u %u %u %u) core: clk %lld ddr %lld llcc %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).power).curr_freq, ((*(inst)).power).ddr_bw, ((*(inst)).power).sys_cache_bw, ((*(inst)).power).dcvs_flags, (*(inst)).max_rate, frame_rate, operating_rate, timestamp_rate, input_rate, ((*(core)).power).clk_freq, ((*(core)).power).bw_ddr, ((*(core)).power).bw_llcc) };
        }
    }
    trace_msm_vidc_perf_power_scale(inst, ((*(core)).power).clk_freq, ((*(core)).power).bw_ddr, ((*(core)).power).bw_llcc);
    return (0 as i32);
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_dcvs_data_reset(mut inst: *mut msm_vidc_inst) {
    let mut dcvs: *mut msm_vidc_power = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_power);
    let mut min_count: u32 = 0 as u32;
    let mut actual_count: u32 = 0 as u32;
    let mut max_count: u32 = 0 as u32;
    dcvs = (((&raw mut (*(inst)).power)) as *mut msm_vidc_power);
    if is_encode_session(inst) {
        min_count = (((*(inst)).buffers).input).min_count;
        actual_count = (((*(inst)).buffers).input).actual_count;
        max_count = { let mut __UNIQUE_ID_x__736: u32 = ((min_count).wrapping_add((((4 as i32)) as u32)));
let mut __UNIQUE_ID_y__737: u32 = actual_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__736) < (__UNIQUE_ID_y__737)) { __UNIQUE_ID_x__736 } else { __UNIQUE_ID_y__737 }) };
    } else {
        if is_decode_session(inst) {
            min_count = (((*(inst)).buffers).output).min_count;
            actual_count = (((*(inst)).buffers).output).actual_count;
            max_count = { let mut __UNIQUE_ID_x__739: u32 = ((min_count).wrapping_add((((4 as i32)) as u32)));
let mut __UNIQUE_ID_y__740: u32 = actual_count;
{
    {
    }
}
(if ((__UNIQUE_ID_x__739) < (__UNIQUE_ID_y__740)) { __UNIQUE_ID_x__739 } else { __UNIQUE_ID_y__740 }) };
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dcvs_data_reset\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
            return;
        }
    }
    (*(dcvs)).min_threshold = min_count;
    (*(dcvs)).max_threshold = max_count;
    (*(dcvs)).dcvs_window = (if ((min_count) < (max_count)) { ((max_count).wrapping_sub(min_count)) } else { (0 as u32) });
    (*(dcvs)).nom_threshold = (((*(dcvs)).min_threshold).wrapping_add({ let __a: u32 = (*(dcvs)).dcvs_window; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    (*(dcvs)).dcvs_flags = (0 as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dcvs: thresholds [%d %d %d] flags %#x\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dcvs_data_reset\0".as_ptr()) as *const u8), (*(dcvs)).min_threshold, (*(dcvs)).nom_threshold, (*(dcvs)).max_threshold, (*(dcvs)).dcvs_flags) };
        }
    }
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_power_data_reset(mut inst: *mut msm_vidc_inst) {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((10 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_power_data_reset\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_dcvs_data_reset(inst);
    ((*(inst)).power).buffer_counter = (0 as u32);
    ((*(inst)).power).fw_cr = (0 as u32);
    ((*(inst)).power).fw_cf = (((((2147483647 as u32)) as i32)) as u32);
    ((*(inst)).power).fw_av1_tile_rows = (((1 as i32)) as u32);
    ((*(inst)).power).fw_av1_tile_columns = (((1 as i32)) as u32);
    rc = msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to scale power\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_power_data_reset\0".as_ptr()) as *const u8)) };
        }
    }
}

