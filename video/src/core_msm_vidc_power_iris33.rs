// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_power_iris33
// Source: qcom/opensource/video-driver/driver/variant/iris33/src/msm_vidc_power_iris33.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 23
unsafe extern "C" fn msm_vidc_get_hier_layer_val(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut hierachical_layer: i32 = (0 as i32);
    if is_encode_session(inst) {
        if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((64 as i32)) as isize))).value) != 0 {
            hierachical_layer = (7 as i32);
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value) == ((0 as i64))) {
                hierachical_layer = (0 as i32);
            } else {
                if ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) == ((0 as i64)))) || (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) == ((((1 as i32)) as i64))))) {
                    hierachical_layer = (1 as i32);
                } else {
                    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((59 as i32)) as isize))).value) == ((((2 as i32)) as i64))) {
                        hierachical_layer = (2 as i32);
                    } else {
                        hierachical_layer = (3 as i32);
                    }
                }
            }
        }
    }
    return hierachical_layer;
}

// source line 48
unsafe extern "C" fn msm_vidc_init_codec_input_freq(mut inst: *mut msm_vidc_inst, mut data_size: u32, mut codec_input: *mut api_calculation_input) -> i32 {
    let mut port: u32 = 0 as u32;
    let mut color_fmt: u32 = 0 as u32;
    let mut tile_rows_columns: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut max_rate: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    if is_encode_session(inst) {
        (*(codec_input)).decoder_or_encoder = (((1 as i32)) as u32);
    } else {
        if is_decode_session(inst) {
            (*(codec_input)).decoder_or_encoder = (((2 as i32)) as u32);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid domain %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_freq\0".as_ptr()) as *const u8), (*(inst)).domain) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(codec_input)).chipset_gen = (((6 as i32)) as u32);
    if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
        (*(codec_input)).codec = (((1 as i32)) as u32);
        (*(codec_input)).lcu_size = (((16 as i32)) as u32);
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
            (*(codec_input)).entropy_coding_mode = (((1 as i32)) as u32);
            (*(codec_input)).codec = (((1 as i32)) as u32);
        } else {
            (*(codec_input)).entropy_coding_mode = (0 as u32);
            (*(codec_input)).codec = (0 as u32);
        }
    } else {
        if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
            (*(codec_input)).codec = (((2 as i32)) as u32);
            (*(codec_input)).lcu_size = (((32 as i32)) as u32);
        } else {
            if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                (*(codec_input)).codec = (((3 as i32)) as u32);
                (*(codec_input)).lcu_size = (((32 as i32)) as u32);
            } else {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    (*(codec_input)).codec = (((4 as i32)) as u32);
                    (*(codec_input)).lcu_size = (((if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((169 as i32)) as isize))).value) != 0 { (128 as i32) } else { (64 as i32) })) as u32);
                } else {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid codec %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_freq\0".as_ptr()) as *const u8), (*(inst)).codec) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    (*(codec_input)).pipe_num = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) as u32);
    (*(codec_input)).frame_rate = (*(inst)).max_rate;
    port = (((if (((is_decode_session(inst)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    (*(codec_input)).frame_width = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32);
    (*(codec_input)).frame_height = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32);
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
        (*(codec_input)).vsp_vpp_mode = (((1 as i32)) as u32);
    } else {
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((2 as i32)) as i64))) {
            (*(codec_input)).vsp_vpp_mode = (((2 as i32)) as u32);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid stage %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_freq\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((156 as i32)) as isize))).value) == ((((524296 as i32)) as i64))) {
        (*(codec_input)).bitdepth = (((8 as i32)) as u32);
    } else {
        (*(codec_input)).bitdepth = (((10 as i32)) as u32);
    }
    (*(codec_input)).hierachical_layer = ((msm_vidc_get_hier_layer_val(inst)) as u32);
    if is_decode_session(inst) {
        color_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_init_codec_input_freq\0".as_ptr()) as *const u8));
    } else {
        color_fmt = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"msm_vidc_init_codec_input_freq\0".as_ptr()) as *const u8));
    }
    (*(codec_input)).linear_opb = ((is_linear_colorformat(color_fmt)) as u32);
    if is_decode_session(inst) {
        (*(codec_input)).bitrate_mbps = { let __a: u32 = (((((*(codec_input)).frame_rate).wrapping_mul(data_size))).wrapping_mul((((8 as i32)) as u32))); let __b: u32 = (((1000000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        frame_rate = ((msm_vidc_get_frame_rate(inst)) as u32);
        max_rate = (*(inst)).max_rate;
        (*(codec_input)).bitrate_mbps = (({ let __a: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        if (((frame_rate) != 0) && (((max_rate) > (frame_rate)))) {
            (*(codec_input)).bitrate_mbps = { let __a: u32 = (((*(codec_input)).bitrate_mbps).wrapping_mul(max_rate)); let __b: u32 = frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
    if (((((*(inst)).codec) == ((((16 as i32)) as u32)))) && ((((*(codec_input)).lcu_size) == ((((128 as i32)) as u32))))) {
        tile_rows_columns = ((((*(inst)).power).fw_av1_tile_rows).wrapping_mul(((*(inst)).power).fw_av1_tile_columns));
        (*(codec_input)).av1d_commer_tile_enable = (((1 as i32)) as u32);
        if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((1920 as i32)) as u32), (((1088 as i32)) as u32)) {
            if ((tile_rows_columns) <= ((((2 as i32)) as u32))) {
                (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
            }
        } else {
            if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((4096 as i32)) as u32), (((2172 as i32)) as u32)) {
                if ((tile_rows_columns) <= ((((4 as i32)) as u32))) {
                    (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
                }
            } else {
                if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((8192 as i32)) as u32), (((4320 as i32)) as u32)) {
                    if ((tile_rows_columns) <= ((((16 as i32)) as u32))) {
                        (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
                    }
                }
            }
        }
    } else {
        (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
    }
    (*(codec_input)).regression_mode = (((1 as i32)) as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    (*(codec_input)).vpu_ver = ((*((*(core)).platform)).data).vpu_ver;
    return (0 as i32);
}

// source line 181
unsafe extern "C" fn msm_vidc_init_codec_input_bus(mut inst: *mut msm_vidc_inst, mut d: *mut vidc_bus_vote_data, mut codec_input: *mut api_calculation_input) -> i32 {
    let mut complexity_factor_int: u32 = (0 as u32);
    let mut complexity_factor_frac: u32 = (0 as u32);
    let mut tile_rows_columns: u32 = (0 as u32);
    let mut opb_compression_enabled: bool = ((0 as i32)) != 0;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (!(!(d).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(d)).domain) == ((((1 as i32)) as u32))) {
        (*(codec_input)).decoder_or_encoder = (((1 as i32)) as u32);
    } else {
        if (((*(d)).domain) == ((((2 as i32)) as u32))) {
            (*(codec_input)).decoder_or_encoder = (((2 as i32)) as u32);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid domain %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_bus\0".as_ptr()) as *const u8), (*(d)).domain) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(codec_input)).chipset_gen = (((6 as i32)) as u32);
    if (((*(d)).codec) == ((((1 as i32)) as u32))) {
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
            (*(codec_input)).entropy_coding_mode = (((1 as i32)) as u32);
            (*(codec_input)).codec = (((1 as i32)) as u32);
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((0 as i64))) {
                (*(codec_input)).entropy_coding_mode = (0 as u32);
                (*(codec_input)).codec = (0 as u32);
            } else {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid entropy %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_bus\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    } else {
        if (((*(d)).codec) == ((((2 as i32)) as u32))) {
            (*(codec_input)).codec = (((2 as i32)) as u32);
        } else {
            if (((*(d)).codec) == ((((4 as i32)) as u32))) {
                (*(codec_input)).codec = (((3 as i32)) as u32);
            } else {
                if (((*(d)).codec) == ((((16 as i32)) as u32))) {
                    (*(codec_input)).codec = (((4 as i32)) as u32);
                } else {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid codec %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_bus\0".as_ptr()) as *const u8), (*(d)).codec) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    (*(codec_input)).lcu_size = (*(d)).lcu_size;
    (*(codec_input)).pipe_num = (*(d)).num_vpp_pipes;
    (*(codec_input)).frame_rate = (*(d)).fps;
    (*(codec_input)).frame_width = (((*(d)).input_width) as u32);
    (*(codec_input)).frame_height = (((*(d)).input_height) as u32);
    if (((*(d)).work_mode) == ((((1 as i32)) as u32))) {
        (*(codec_input)).vsp_vpp_mode = (((1 as i32)) as u32);
    } else {
        if (((*(d)).work_mode) == ((((2 as i32)) as u32))) {
            (*(codec_input)).vsp_vpp_mode = (((2 as i32)) as u32);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid stage %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_bus\0".as_ptr()) as *const u8), (*(d)).work_mode) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(codec_input)).hierachical_layer = ((msm_vidc_get_hier_layer_val(inst)) as u32);
    complexity_factor_int = (((((*(d)).complexity_factor) >> (((16 as i32)) as u32))) as u32);
    complexity_factor_frac = (((((((((*(d)).complexity_factor) & ((65535 as i32)))).wrapping_mul((100 as i32)))) >> (((16 as i32)) as u32))) as u32);
    if ((((complexity_factor_int) < ((((2 as i32)) as u32)))) || (((((complexity_factor_int) == ((((2 as i32)) as u32)))) && (((complexity_factor_frac) == ((0 as u32))))))) {
        (*(codec_input)).complexity_setting = (((1 as i32)) as u32);
        (*(codec_input)).refframe_complexity = (((2 as i32)) as u32);
    } else {
        (*(codec_input)).complexity_setting = (0 as u32);
        (*(codec_input)).refframe_complexity = (((4 as i32)) as u32);
    }
    (*(codec_input)).status_llc_onoff = (((*(d)).use_sys_cache) as u32);
    if ((__bpp((*((((&raw mut (*(d)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))) == ((8 as i32))) {
        (*(codec_input)).bitdepth = (((8 as i32)) as u32);
    } else {
        (*(codec_input)).bitdepth = (((10 as i32)) as u32);
    }
    if (((*(d)).num_formats) == ((1 as i32))) {
        (*(codec_input)).split_opb = (0 as u32);
        (*(codec_input)).linear_opb = (((!(__ubwc((*((((&raw mut (*(d)).color_formats)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)))))) as u32);
    } else {
        if (((*(d)).num_formats) == ((2 as i32))) {
            (*(codec_input)).split_opb = (((1 as i32)) as u32);
            (*(codec_input)).linear_opb = (((!(__ubwc((*((((&raw mut (*(d)).color_formats)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u32);
        } else {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid num_formats %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_codec_input_bus\0".as_ptr()) as *const u8), (*(d)).num_formats) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    (*(codec_input)).linear_ipb = (0 as u32);
    (*(codec_input)).lossy_ipb = (0 as u32);
    (*(codec_input)).encoder_multiref = (0 as u32);
    (*(codec_input)).bitrate_mbps = (({ let __a: i32 = (*(d)).bitrate; let __b: i32 = (1000000 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    opb_compression_enabled = (((((*(d)).num_formats) >= ((2 as i32)))) && ((((__ubwc((*((((&raw mut (*(d)).color_formats)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))) as i32)) != 0));
    if (((*(d)).domain) == ((((2 as i32)) as u32))) {
        (*(codec_input)).cr_dpb = (((((((((*(d)).compression_ratio) >> (((16 as i32)) as u32))).wrapping_mul((100 as i32)))).wrapping_add((((((((*(d)).compression_ratio) & ((65535 as i32)))).wrapping_mul((100 as i32)))) >> (((16 as i32)) as u32))))) as u32);
        (*(codec_input)).cr_opb = (*(codec_input)).cr_dpb;
        if (((*(codec_input)).split_opb) == ((((1 as i32)) as u32))) {
            (*(codec_input)).cr_opb = (((100 as i32)) as u32);
        }
    } else {
        (*(codec_input)).cr_ipb = (((((((((*(d)).input_cr) >> (((16 as i32)) as u32))).wrapping_mul((100 as i32)))).wrapping_add((((((((*(d)).input_cr) & ((65535 as i32)))).wrapping_mul((100 as i32)))) >> (((16 as i32)) as u32))))) as u32);
        (*(codec_input)).cr_rpb = (((((((((*(d)).compression_ratio) >> (((16 as i32)) as u32))).wrapping_mul((100 as i32)))).wrapping_add((((((((*(d)).compression_ratio) & ((65535 as i32)))).wrapping_mul((100 as i32)))) >> (((16 as i32)) as u32))))) as u32);
    }
    (*(codec_input)).lumaonly_decode = (0 as u32);
    (*(codec_input)).regression_mode = (((3 as i32)) as u32);
    if (((((*(inst)).codec) == ((((16 as i32)) as u32)))) && ((((*(codec_input)).lcu_size) == ((((128 as i32)) as u32))))) {
        tile_rows_columns = ((((*(inst)).power).fw_av1_tile_rows).wrapping_mul(((*(inst)).power).fw_av1_tile_columns));
        (*(codec_input)).av1d_commer_tile_enable = (((1 as i32)) as u32);
        if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((1920 as i32)) as u32), (((1088 as i32)) as u32)) {
            if ((tile_rows_columns) <= ((((2 as i32)) as u32))) {
                (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
            }
        } else {
            if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((4096 as i32)) as u32), (((2172 as i32)) as u32)) {
                if ((tile_rows_columns) <= ((((4 as i32)) as u32))) {
                    (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
                }
            } else {
                if res_is_less_than_or_equal_to((*(codec_input)).frame_width, (*(codec_input)).frame_height, (((8192 as i32)) as u32), (((4320 as i32)) as u32)) {
                    if ((tile_rows_columns) <= ((((16 as i32)) as u32))) {
                        (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
                    }
                }
            }
        }
    } else {
        (*(codec_input)).av1d_commer_tile_enable = (0 as u32);
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    (*(codec_input)).vpu_ver = ((*((*(core)).platform)).data).vpu_ver;
    if (((msm_vidc_debug) & ((((32 as i32)) as u32)))) != 0 {
        let mut dump: [dump; 31] = { let mut __init: [dump; 31] = core::mem::zeroed();
__init[0].key = ((b"complexity_factor_int\0".as_ptr()) as *mut u8);
__init[0].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[0].val = ((complexity_factor_int) as u64);
__init[1].key = ((b"complexity_factor_frac\0".as_ptr()) as *mut u8);
__init[1].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[1].val = ((complexity_factor_frac) as u64);
__init[2].key = ((b"refframe_complexity\0".as_ptr()) as *mut u8);
__init[2].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[2].val = (((*(codec_input)).refframe_complexity) as u64);
__init[3].key = ((b"complexity_setting\0".as_ptr()) as *mut u8);
__init[3].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[3].val = (((*(codec_input)).complexity_setting) as u64);
__init[4].key = ((b"cr_dpb\0".as_ptr()) as *mut u8);
__init[4].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[4].val = (((*(codec_input)).cr_dpb) as u64);
__init[5].key = ((b"cr_opb\0".as_ptr()) as *mut u8);
__init[5].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[5].val = (((*(codec_input)).cr_opb) as u64);
__init[6].key = ((b"cr_ipb\0".as_ptr()) as *mut u8);
__init[6].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[6].val = (((*(codec_input)).cr_ipb) as u64);
__init[7].key = ((b"cr_rpb\0".as_ptr()) as *mut u8);
__init[7].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[7].val = (((*(codec_input)).cr_rpb) as u64);
__init[8].key = ((b"lcu size\0".as_ptr()) as *mut u8);
__init[8].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[8].val = (((*(codec_input)).lcu_size) as u64);
__init[9].key = ((b"pipe number\0".as_ptr()) as *mut u8);
__init[9].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[9].val = (((*(codec_input)).pipe_num) as u64);
__init[10].key = ((b"frame_rate\0".as_ptr()) as *mut u8);
__init[10].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[10].val = (((*(codec_input)).frame_rate) as u64);
__init[11].key = ((b"frame_width\0".as_ptr()) as *mut u8);
__init[11].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[11].val = (((*(codec_input)).frame_width) as u64);
__init[12].key = ((b"frame_height\0".as_ptr()) as *mut u8);
__init[12].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[12].val = (((*(codec_input)).frame_height) as u64);
__init[13].key = ((b"work_mode\0".as_ptr()) as *mut u8);
__init[13].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[13].val = (((*(d)).work_mode) as u64);
__init[14].key = ((b"encoder_or_decode\0".as_ptr()) as *mut u8);
__init[14].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[14].val = (((*(inst)).domain) as u64);
__init[15].key = ((b"chipset_gen\0".as_ptr()) as *mut u8);
__init[15].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[15].val = (((*(codec_input)).chipset_gen) as u64);
__init[16].key = ((b"codec_input\0".as_ptr()) as *mut u8);
__init[16].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[16].val = (((*(codec_input)).codec) as u64);
__init[17].key = ((b"entropy_coding_mode\0".as_ptr()) as *mut u8);
__init[17].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[17].val = (((*(codec_input)).entropy_coding_mode) as u64);
__init[18].key = ((b"hierachical_layer\0".as_ptr()) as *mut u8);
__init[18].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[18].val = (((*(codec_input)).hierachical_layer) as u64);
__init[19].key = ((b"status_llc_onoff\0".as_ptr()) as *mut u8);
__init[19].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[19].val = (((*(codec_input)).status_llc_onoff) as u64);
__init[20].key = ((b"bit_depth\0".as_ptr()) as *mut u8);
__init[20].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[20].val = (((*(codec_input)).bitdepth) as u64);
__init[21].key = ((b"split_opb\0".as_ptr()) as *mut u8);
__init[21].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[21].val = (((*(codec_input)).split_opb) as u64);
__init[22].key = ((b"linear_opb\0".as_ptr()) as *mut u8);
__init[22].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[22].val = (((*(codec_input)).linear_opb) as u64);
__init[23].key = ((b"linear_ipb\0".as_ptr()) as *mut u8);
__init[23].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[23].val = (((*(codec_input)).linear_ipb) as u64);
__init[24].key = ((b"lossy_ipb\0".as_ptr()) as *mut u8);
__init[24].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[24].val = (((*(codec_input)).lossy_ipb) as u64);
__init[25].key = ((b"encoder_multiref\0".as_ptr()) as *mut u8);
__init[25].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[25].val = (((*(codec_input)).encoder_multiref) as u64);
__init[26].key = ((b"bitrate_mbps\0".as_ptr()) as *mut u8);
__init[26].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[26].val = (((*(codec_input)).bitrate_mbps) as u64);
__init[27].key = ((b"lumaonly_decode\0".as_ptr()) as *mut u8);
__init[27].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[27].val = (((*(codec_input)).lumaonly_decode) as u64);
__init[28].key = ((b"av1d_commer_tile_enable\0".as_ptr()) as *mut u8);
__init[28].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[28].val = (((*(codec_input)).av1d_commer_tile_enable) as u64);
__init[29].key = ((b"regression_mode\0".as_ptr()) as *mut u8);
__init[29].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[29].val = (((*(codec_input)).regression_mode) as u64);
__init[30].key = ((b"vpu_ver\0".as_ptr()) as *mut u8);
__init[30].format = ((b"%d\0".as_ptr()) as *mut u8);
__init[30].val = (((*(codec_input)).vpu_ver) as u64);
__init };
        __dump((((&raw mut (dump))) as *mut dump), (((31 as u64)) as i32));
    }
    return (0 as i32);
}

// source line 387
unsafe extern "C" fn is_vpp_cycles_close_to_freq_corner(mut core: *mut msm_vidc_core, mut vpp_min_freq: u64) -> bool {
    let mut margin_freq: u64 = (0 as u64);
    let mut closest_freq_upper_corner: u64 = (0 as u64);
    let mut margin_percent: u32 = (0 as u32);
    let mut i: i32 = (0 as i32);
    if (((!(!((*(core)).freq_tbl).is_null()))) || ((!(((*(core)).freq_tbl_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"is_vpp_cycles_close_to_freq_corner\0".as_ptr()) as *const u8)) };
            }
        }
        return ((0 as i32)) != 0;
    }
    vpp_min_freq = ((vpp_min_freq).wrapping_mul((((1000000 as i32)) as u64)));
    closest_freq_upper_corner = ((*((*(core)).freq_tbl).wrapping_offset(((0 as i32)) as isize))).freq;
    if ((vpp_min_freq) > (closest_freq_upper_corner)) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(core)).freq_tbl_count))) { break '__kf_loop_1; }
            if ((vpp_min_freq) <= (((*((*(core)).freq_tbl).wrapping_offset((i) as isize))).freq)) {
                closest_freq_upper_corner = ((*((*(core)).freq_tbl).wrapping_offset((i) as isize))).freq;
            } else {
                break '__kf_loop_1;
            }
        }
    }
    margin_freq = ((closest_freq_upper_corner).wrapping_sub(vpp_min_freq));
    margin_percent = ((div_u64(((margin_freq).wrapping_mul((((100 as i32)) as u64))), ((closest_freq_upper_corner) as u32))) as u32);
    if ((margin_percent) < ((((5 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 429
unsafe extern "C" fn msm_vidc_calc_freq_iris33_new(mut inst: *mut msm_vidc_inst, mut data_size: u32) -> u64 {
    let mut freq: u64 = (0 as u64);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut ret: i32 = (0 as i32);
    let mut codec_input: api_calculation_input = core::mem::zeroed::<api_calculation_input>();
    let mut codec_output: api_calculation_freq_output = core::mem::zeroed::<api_calculation_freq_output>();
    let mut fps: u32 = 0 as u32;
    let mut mbpf: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    mbpf = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    fps = (*(inst)).max_rate;
    memset((((((&raw mut (codec_input))) as *mut api_calculation_input)) as *mut core::ffi::c_void), (0 as i32), (124u64));
    memset((((((&raw mut (codec_output))) as *mut api_calculation_freq_output)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    ret = msm_vidc_init_codec_input_freq(inst, data_size, (((&raw mut (codec_input))) as *mut api_calculation_input));
    if (ret) != 0 {
        return freq;
    }
    ret = msm_vidc_calculate_frequency_iris33(codec_input, (((&raw mut (codec_output))) as *mut api_calculation_freq_output));
    if (ret) != 0 {
        return freq;
    }
    if is_encode_session(inst) {
        if (((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((94 as i32)) as isize))).value) != 0))) && ((((is_vpp_cycles_close_to_freq_corner(core, (((codec_output).vpp_min_freq) as u64))) as i32)) != 0)) {
            { let __lp = ((&raw mut (codec_output).vpp_min_freq)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((div_u64((((((codec_output).vpp_min_freq).wrapping_mul((((5 as i32)) as u32)))) as u64), (((100 as i32)) as u32))) as u32)); *__lp = __nv; __nv };
            (codec_output).hw_min_freq = { let mut __UNIQUE_ID_x__690: u32 = (codec_output).hw_min_freq;
let mut __UNIQUE_ID_y__691: u32 = (codec_output).vpp_min_freq;
{
    {
    }
}
(if ((__UNIQUE_ID_x__690) > (__UNIQUE_ID_y__691)) { __UNIQUE_ID_x__690 } else { __UNIQUE_ID_y__691 }) };
        }
    }
    freq = (((((codec_output).hw_min_freq) as u64)).wrapping_mul((((1000000 as i32)) as u64)));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: filled len %d, required freq %llu, vpp %u, vsp %u, tensilica %u, hw_freq %u, fps %u, mbpf %u\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_calc_freq_iris33_new\0".as_ptr()) as *const u8), data_size, freq, (codec_output).vpp_min_freq, (codec_output).vsp_min_freq, (codec_output).tensilica_min_freq, (codec_output).hw_min_freq, fps, mbpf) };
        }
    }
    if (((((((!(is_realtime_session(inst)))) || ((((*(inst)).codec) == ((((16 as i32)) as u32)))))) || ((((is_lowlatency_session(inst)) as i32)) != 0))) || (((((((*(inst)).iframe) as i32)) != 0) && ((((is_hevc_10bit_decode_session(inst)) as i32)) != 0)))) {
    } else {
        if (((((*(core)).freq_tbl_count) >= ((((2 as i32)) as u32)))) && (((freq) > (((*((*(core)).freq_tbl).wrapping_offset(((1 as i32)) as isize))).freq)))) {
            freq = ((*((*(core)).freq_tbl).wrapping_offset(((1 as i32)) as isize))).freq;
        }
    }
    return freq;
}

// source line 499
unsafe extern "C" fn msm_vidc_calc_bw_iris33_new(mut inst: *mut msm_vidc_inst, mut vidc_data: *mut vidc_bus_vote_data) -> i32 {
    let mut ret: u32 = (0 as u32);
    let mut codec_input: api_calculation_input = core::mem::zeroed::<api_calculation_input>();
    let mut codec_output: api_calculation_bw_output = core::mem::zeroed::<api_calculation_bw_output>();
    memset((((((&raw mut (codec_input))) as *mut api_calculation_input)) as *mut core::ffi::c_void), (0 as i32), (124u64));
    memset((((((&raw mut (codec_output))) as *mut api_calculation_bw_output)) as *mut core::ffi::c_void), (0 as i32), (204u64));
    ret = ((msm_vidc_init_codec_input_bus(inst, vidc_data, (((&raw mut (codec_input))) as *mut api_calculation_input))) as u32);
    if (ret) != 0 {
        return ((ret) as i32);
    }
    ret = ((msm_vidc_calculate_bandwidth_iris33(codec_input, (((&raw mut (codec_output))) as *mut api_calculation_bw_output))) as u32);
    if (ret) != 0 {
        return ((ret) as i32);
    }
    (*(vidc_data)).calc_bw_ddr = (((((((codec_output).ddr_bw_rd).wrapping_add((codec_output).ddr_bw_wr))).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    (*(vidc_data)).calc_bw_llcc = (((((((codec_output).noc_bw_rd).wrapping_add((codec_output).noc_bw_wr))).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: calc_bw_ddr %llu calc_bw_llcc %llu\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_calc_bw_iris33_new\0".as_ptr()) as *const u8), (*(vidc_data)).calc_bw_ddr, (*(vidc_data)).calc_bw_llcc) };
        }
    }
    return ((ret) as i32);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_calc_freq_iris33(mut inst: *mut msm_vidc_inst, mut data_size: u32) -> u64 {
    let mut freq: u64 = (0 as u64);
    freq = msm_vidc_calc_freq_iris33_new(inst, data_size);
    return freq;
}

// source line 537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_calc_freq_iris33_legacy(mut inst: *mut msm_vidc_inst, mut data_size: u32) -> u64 {
    let mut freq: u64 = (0 as u64);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut vsp_cycles: u64 = (0 as u64);
    let mut vpp_cycles: u64 = (0 as u64);
    let mut fw_cycles: u64 = (0 as u64);
    let mut fw_vpp_cycles: u64 = (0 as u64);
    let mut bitrate: u64 = (0 as u64);
    let mut vpp_cycles_per_mb: u32 = 0 as u32;
    let mut mbs_per_second: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    let mut vsp_factor_num: u32 = (((1 as i32)) as u32);
    let mut vsp_factor_den: u32 = (((1 as i32)) as u32);
    let mut base_cycles: u32 = (0 as u32);
    let mut fps: u32 = 0 as u32;
    let mut mbpf: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(!((*(core)).freq_tbl).is_null()))) || ((!(((*(core)).freq_tbl_count) != 0)))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_calc_freq_iris33_legacy\0".as_ptr()) as *const u8)) };
            }
        }
        return freq;
    }
    mbpf = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    fps = (*(inst)).max_rate;
    mbs_per_second = ((mbpf).wrapping_mul(fps));
    fw_cycles = ((((((fps) as i64)).wrapping_mul(((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((92 as i32)) as isize))).value))) as u64);
    fw_vpp_cycles = ((((((fps) as i64)).wrapping_mul(((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((93 as i32)) as isize))).value))) as u64);
    if is_encode_session(inst) {
        vpp_cycles_per_mb = (((if (((is_low_power_session(inst)) as i32)) != 0 { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((91 as i32)) as isize))).value } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((90 as i32)) as isize))).value })) as u32);
        vpp_cycles = (({ let __a: i64 = ((((mbs_per_second).wrapping_mul(vpp_cycles_per_mb))) as i64); let __b: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value) > ((((1 as i32)) as i64))) {
            { let __old = vpp_cycles; let __nv = __old.wrapping_add((({ let __a: u64 = vpp_cycles; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u64 = vpp_cycles; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))); vpp_cycles = __nv; __nv };
        } else {
            if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((63 as i32)) as isize))).value) != 0 {
                { let __old = vpp_cycles; let __nv = __old.wrapping_add({ let __a: u64 = vpp_cycles; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }); vpp_cycles = __nv; __nv };
            }
        }
        { let __old = vpp_cycles; let __nv = __old.wrapping_add({ let mut __UNIQUE_ID_x__693: u64 = div_u64(vpp_cycles, (((20 as i32)) as u32));
let mut __UNIQUE_ID_y__694: u64 = fw_vpp_cycles;
{
    {
    }
}
(if ((__UNIQUE_ID_x__693) > (__UNIQUE_ID_y__694)) { __UNIQUE_ID_x__693 } else { __UNIQUE_ID_y__694 }) }); vpp_cycles = __nv; __nv };
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) > ((((1 as i32)) as i64))) {
            { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(vpp_cycles, (((100 as i32)) as u32))); vpp_cycles = __nv; __nv };
        }
        if ((fps) == ((((480 as i32)) as u32))) {
            { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((2 as i32)) as u64))), (((100 as i32)) as u32))); vpp_cycles = __nv; __nv };
        }
        if ((fps) == ((((960 as i32)) as u32))) {
            { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((5 as i32)) as u64))), (((100 as i32)) as u32))); vpp_cycles = __nv; __nv };
        }
        if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((68 as i32)) as isize))).value) != 0 {
            vpp_cycles = ((vpp_cycles).wrapping_add({ let __a: u64 = vpp_cycles; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
        }
        operating_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        if ((((((operating_rate) as i64)) > (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))))) && ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) != 0)) {
            vsp_factor_num = operating_rate;
            vsp_factor_den = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
        }
        vsp_cycles = div_u64(((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u64)).wrapping_mul(((vsp_factor_num) as u64))), vsp_factor_den);
        base_cycles = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((89 as i32)) as isize))).value) as u32);
        if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
            vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((170 as i32)) as u64))), (((100 as i32)) as u32));
        } else {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
                vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((135 as i32)) as u64))), (((100 as i32)) as u32));
            } else {
                base_cycles = (0 as u32);
                vsp_cycles = div_u64(vsp_cycles, (((2 as i32)) as u32));
            }
        }
        vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((21 as i32)) as u64))), (((20 as i32)) as u32));
        if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
            vsp_cycles = ((vsp_cycles).wrapping_mul((((3 as i32)) as u64)));
        }
        { let __old = vsp_cycles; let __nv = __old.wrapping_add(((((mbs_per_second).wrapping_mul(base_cycles))) as u64)); vsp_cycles = __nv; __nv };
    } else {
        if is_decode_session(inst) {
            vpp_cycles = (({ let __a: i64 = ((((mbs_per_second) as i64)).wrapping_mul(((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((90 as i32)) as isize))).value)); let __b: i64 = ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value; if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
            { let __old = vpp_cycles; let __nv = __old.wrapping_add({ let mut __UNIQUE_ID_x__696: u64 = { let __a: u64 = vpp_cycles; let __b: u64 = (((20 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut __UNIQUE_ID_y__697: u64 = fw_vpp_cycles;
{
    {
    }
}
(if ((__UNIQUE_ID_x__696) > (__UNIQUE_ID_y__697)) { __UNIQUE_ID_x__696 } else { __UNIQUE_ID_y__697 }) }); vpp_cycles = __nv; __nv };
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) > ((((1 as i32)) as i64))) {
                if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((169 as i32)) as isize))).value) != 0 {
                        { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((1464 as i32)) as u64))), (((1000 as i32)) as u32))); vpp_cycles = __nv; __nv };
                    } else {
                        { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((410 as i32)) as u64))), (((1000 as i32)) as u32))); vpp_cycles = __nv; __nv };
                    }
                } else {
                    { let __old = vpp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((59 as i32)) as u64))), (((1000 as i32)) as u32))); vpp_cycles = __nv; __nv };
                }
            }
            if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                let mut decoder_vsp_fw_overhead: u32 = (((105 as i32)) as u32);
                let mut fw_sw_vsp_offset: u32 = (((1055 as i32)) as u32);
                let mut vsp_hw_min_frequency: u64 = (0 as u64);
                let mut input_bitrate_mbps: u32 = (0 as u32);
                let mut bitrate_2stage: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((130 as i32)) as u32);
__init[1] = (((120 as i32)) as u32);
__init };
                let mut bitrate_1stage: u32 = (((100 as i32)) as u32);
                let mut width: u32 = 0 as u32;
                let mut height: u32 = 0 as u32;
                let mut bitrate_entry: u32 = 0 as u32;
                let mut freq_entry: u32 = 0 as u32;
                let mut freq_tbl_value: u32 = 0 as u32;
                let mut freq_tbl: *mut frequency_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut frequency_table);
                let mut out_f: *mut v4l2_format = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
                width = core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).width)) as *const u32);
                height = core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).height)) as *const u32);
                bitrate_entry = (((1 as i32)) as u32);
                if ((((((width).wrapping_mul(height))).wrapping_mul(fps))) >= ((((1990656000 as i32)) as u32))) {
                    bitrate_entry = (0 as u32);
                }
                freq_entry = bitrate_entry;
                freq_tbl = (*(core)).freq_tbl;
                freq_tbl_value = (({ let __a: u64 = ((*(freq_tbl).wrapping_offset((freq_entry) as isize))).freq; let __b: u64 = (((1000000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                input_bitrate_mbps = { let __a: u32 = ((((fps).wrapping_mul(data_size))).wrapping_mul((((8 as i32)) as u32))); let __b: u32 = (((1048576 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                vsp_hw_min_frequency = ((((((freq_tbl_value).wrapping_mul((((1000 as i32)) as u32)))).wrapping_mul(input_bitrate_mbps))) as u64);
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((2 as i32)) as i64))) {
                    { let __old = vsp_hw_min_frequency; let __nv = __old.wrapping_add((((((((*((((&raw mut (bitrate_2stage))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))) as u64)); vsp_hw_min_frequency = __nv; __nv };
                    vsp_hw_min_frequency = div_u64(vsp_hw_min_frequency, (((*((((&raw mut (bitrate_2stage))) as *mut u32)).wrapping_offset((bitrate_entry) as isize))).wrapping_mul(fw_sw_vsp_offset)));
                    vsp_hw_min_frequency = div_u64(((((vsp_hw_min_frequency).wrapping_mul(((decoder_vsp_fw_overhead) as u64)))).wrapping_add((((99 as i32)) as u64))), (((100 as i32)) as u32));
                } else {
                    { let __old = vsp_hw_min_frequency; let __nv = __old.wrapping_add(((((((bitrate_1stage).wrapping_mul(fw_sw_vsp_offset))).wrapping_sub((((1 as i32)) as u32)))) as u64)); vsp_hw_min_frequency = __nv; __nv };
                    vsp_hw_min_frequency = div_u64(vsp_hw_min_frequency, ((bitrate_1stage).wrapping_mul(fw_sw_vsp_offset)));
                }
                vsp_cycles = ((vsp_hw_min_frequency).wrapping_mul((((1000000 as i32)) as u64)));
            } else {
                base_cycles = (((if ((((*(inst)).has_bframe) as i32)) != 0 { (((80 as i32)) as i64) } else { ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((89 as i32)) as isize))).value })) as u32);
                bitrate = ((((((fps).wrapping_mul(data_size))).wrapping_mul((((8 as i32)) as u32)))) as u64);
                vsp_cycles = bitrate;
                if (((*(inst)).codec) == ((((4 as i32)) as u32))) {
                    vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((170 as i32)) as u64))), (((100 as i32)) as u32));
                } else {
                    if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
                        vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((135 as i32)) as u64))), (((100 as i32)) as u32));
                    } else {
                        base_cycles = (0 as u32);
                        vsp_cycles = div_u64(vsp_cycles, (((2 as i32)) as u32));
                    }
                }
                vsp_cycles = div_u64(((vsp_cycles).wrapping_mul((((21 as i32)) as u64))), (((20 as i32)) as u32));
                if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((1 as i32)) as i64))) {
                    vsp_cycles = ((vsp_cycles).wrapping_mul((((3 as i32)) as u64)));
                }
                { let __old = vsp_cycles; let __nv = __old.wrapping_add(((((mbs_per_second).wrapping_mul(base_cycles))) as u64)); vsp_cycles = __nv; __nv };
                if ((fps) >= ((((960 as i32)) as u32))) {
                    { let __old = vsp_cycles; let __nv = __old.wrapping_add(div_u64(((vpp_cycles).wrapping_mul((((25 as i32)) as u64))), (((100 as i32)) as u32))); vsp_cycles = __nv; __nv };
                }
                if ((((((*(inst)).iframe) as i32)) != 0) && ((((is_hevc_10bit_decode_session(inst)) as i32)) != 0)) {
                    { let __old = vsp_cycles; let __nv = __old.wrapping_add(div_u64(((vsp_cycles).wrapping_mul((((25 as i32)) as u64))), (((100 as i32)) as u32))); vsp_cycles = __nv; __nv };
                }
                if (((((((((*(inst)).codec) == ((((4 as i32)) as u32)))) && (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((43 as i32)) as isize))).value) == ((((2 as i32)) as i64)))))) && (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((152 as i32)) as isize))).value) == ((((4 as i32)) as i64)))))) && (((bitrate) > ((((90000000 as i32)) as u64))))) {
                    vsp_cycles = msm_vidc_max_freq(inst);
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Unknown session type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_calc_freq_iris33_legacy\0".as_ptr()) as *const u8)) };
                }
            }
            return msm_vidc_max_freq(inst);
        }
    }
    freq = { let mut __UNIQUE_ID_x__699: u64 = vpp_cycles;
let mut __UNIQUE_ID_y__700: u64 = vsp_cycles;
{
    {
    }
}
(if ((__UNIQUE_ID_x__699) > (__UNIQUE_ID_y__700)) { __UNIQUE_ID_x__699 } else { __UNIQUE_ID_y__700 }) };
    freq = { let mut __UNIQUE_ID_x__702: u64 = freq;
let mut __UNIQUE_ID_y__703: u64 = fw_cycles;
{
    {
    }
}
(if ((__UNIQUE_ID_x__702) > (__UNIQUE_ID_y__703)) { __UNIQUE_ID_x__702 } else { __UNIQUE_ID_y__703 }) };
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((8 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: filled len %d, required freq %llu, vpp %llu, vsp %llu, fw_cycles %llu, fps %u, mbpf %u\n\0".as_ptr()) as *const u8), ((b"perf\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_calc_freq_iris33_legacy\0".as_ptr()) as *const u8), data_size, freq, vpp_cycles, vsp_cycles, fw_cycles, fps, mbpf) };
        }
    }
    if (((((((*(inst)).codec) == ((((16 as i32)) as u32)))) || (((((((*(inst)).iframe) as i32)) != 0) && ((((is_hevc_10bit_decode_session(inst)) as i32)) != 0))))) || ((!(is_realtime_session(inst))))) {
    } else {
        if (((((*(core)).freq_tbl_count) >= ((((2 as i32)) as u32)))) && (((freq) > (((*((*(core)).freq_tbl).wrapping_offset(((1 as i32)) as isize))).freq)))) {
            freq = ((*((*(core)).freq_tbl).wrapping_offset(((1 as i32)) as isize))).freq;
        }
    }
    return freq;
}

// source line 1318
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_calc_bw_iris33(mut inst: *mut msm_vidc_inst, mut vidc_data: *mut vidc_bus_vote_data) -> i32 {
    let mut value: i32 = (0 as i32);
    if (!(!(vidc_data).is_null())) {
        return value;
    }
    value = msm_vidc_calc_bw_iris33_new(inst, vidc_data);
    return value;
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ring_buf_count_iris33(mut inst: *mut msm_vidc_inst, mut data_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut codec_input: api_calculation_input = core::mem::zeroed::<api_calculation_input>();
    let mut codec_output: api_calculation_freq_output = core::mem::zeroed::<api_calculation_freq_output>();
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(!((*(core)).freq_tbl).is_null()))) || ((!(((*(core)).freq_tbl_count) != 0)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid frequency table\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ring_buf_count_iris33\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (codec_input))) as *mut api_calculation_input)) as *mut core::ffi::c_void), (0 as i32), (124u64));
    memset((((((&raw mut (codec_output))) as *mut api_calculation_freq_output)) as *mut core::ffi::c_void), (0 as i32), (28u64));
    rc = msm_vidc_init_codec_input_freq(inst, data_size, (((&raw mut (codec_input))) as *mut api_calculation_input));
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_calculate_frequency_iris33(codec_input, (((&raw mut (codec_output))) as *mut api_calculation_freq_output));
    if (rc) != 0 {
        return rc;
    }
    if is_vpp_cycles_close_to_freq_corner(core, (((codec_output).vpp_min_freq) as u64)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vpp_min_freq %d, ring_buffer_count %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ring_buf_count_iris33\0".as_ptr()) as *const u8), (codec_output).vpp_min_freq, (5 as i32)) };
            }
        }
        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((94 as i32)) as isize))).value = (((5 as i32)) as i64);
    } else {
        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((94 as i32)) as isize))).value = (0 as i64);
    }
    return (0 as i32);
}

