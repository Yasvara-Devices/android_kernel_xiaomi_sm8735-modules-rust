// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_driver
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_driver.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t21_trace_msm_v4l2_vidc_buffer_event_log"]
    fn trace_msm_v4l2_vidc_buffer_event_log(inst: *mut msm_vidc_inst, str: *const u8, buf_type: *const u8, vbuf: *mut msm_vidc_buffer, inode: u64, ref_count: i64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cap_name_arr: [*const u8; 183] = unsafe { { let mut __init: [*const u8; 183] = core::mem::zeroed();
__init[0] = ((b"INST_CAP_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"META_SEQ_HDR_NAL\0".as_ptr()) as *const u8);
__init[2] = ((b"META_BITSTREAM_RESOLUTION\0".as_ptr()) as *const u8);
__init[3] = ((b"META_CROP_OFFSETS\0".as_ptr()) as *const u8);
__init[4] = ((b"META_DPB_MISR\0".as_ptr()) as *const u8);
__init[5] = ((b"META_OPB_MISR\0".as_ptr()) as *const u8);
__init[6] = ((b"META_INTERLACE\0".as_ptr()) as *const u8);
__init[7] = ((b"META_OUTBUF_FENCE\0".as_ptr()) as *const u8);
__init[8] = ((b"META_LTR_MARK_USE\0".as_ptr()) as *const u8);
__init[9] = ((b"META_TIMESTAMP\0".as_ptr()) as *const u8);
__init[10] = ((b"META_CONCEALED_MB_CNT\0".as_ptr()) as *const u8);
__init[11] = ((b"META_HIST_INFO\0".as_ptr()) as *const u8);
__init[12] = ((b"META_PICTURE_TYPE\0".as_ptr()) as *const u8);
__init[13] = ((b"META_SEI_MASTERING_DISP\0".as_ptr()) as *const u8);
__init[14] = ((b"META_SEI_CLL\0".as_ptr()) as *const u8);
__init[15] = ((b"META_HDR10PLUS\0".as_ptr()) as *const u8);
__init[16] = ((b"META_BUF_TAG\0".as_ptr()) as *const u8);
__init[17] = ((b"META_DPB_TAG_LIST\0".as_ptr()) as *const u8);
__init[18] = ((b"META_SUBFRAME_OUTPUT\0".as_ptr()) as *const u8);
__init[19] = ((b"META_ENC_QP_METADATA\0".as_ptr()) as *const u8);
__init[20] = ((b"META_DEC_QP_METADATA\0".as_ptr()) as *const u8);
__init[21] = ((b"META_MAX_NUM_REORDER_FRAMES\0".as_ptr()) as *const u8);
__init[22] = ((b"META_EVA_STATS\0".as_ptr()) as *const u8);
__init[23] = ((b"META_ROI_INFO\0".as_ptr()) as *const u8);
__init[24] = ((b"META_SALIENCY_INFO\0".as_ptr()) as *const u8);
__init[25] = ((b"META_TRANSCODING_STAT_INFO\0".as_ptr()) as *const u8);
__init[26] = ((b"META_DOLBY_RPU\0".as_ptr()) as *const u8);
__init[27] = ((b"META_HDR10_MAX_RGB_INFO\0".as_ptr()) as *const u8);
__init[28] = ((b"META_VIEW_ID\0".as_ptr()) as *const u8);
__init[29] = ((b"META_VIEW_PAIR\0".as_ptr()) as *const u8);
__init[30] = ((b"META_THREE_DIMENSIONAL_REF_DISP_INFO\0".as_ptr()) as *const u8);
__init[31] = ((b"DRV_VERSION\0".as_ptr()) as *const u8);
__init[32] = ((b"MIN_FRAME_QP\0".as_ptr()) as *const u8);
__init[33] = ((b"MAX_FRAME_QP\0".as_ptr()) as *const u8);
__init[34] = ((b"I_FRAME_QP\0".as_ptr()) as *const u8);
__init[35] = ((b"P_FRAME_QP\0".as_ptr()) as *const u8);
__init[36] = ((b"B_FRAME_QP\0".as_ptr()) as *const u8);
__init[37] = ((b"TIME_DELTA_BASED_RC\0".as_ptr()) as *const u8);
__init[38] = ((b"CONSTANT_QUALITY\0".as_ptr()) as *const u8);
__init[39] = ((b"VBV_DELAY\0".as_ptr()) as *const u8);
__init[40] = ((b"PEAK_BITRATE\0".as_ptr()) as *const u8);
__init[41] = ((b"ENTROPY_MODE\0".as_ptr()) as *const u8);
__init[42] = ((b"TRANSFORM_8X8\0".as_ptr()) as *const u8);
__init[43] = ((b"STAGE\0".as_ptr()) as *const u8);
__init[44] = ((b"LTR_COUNT\0".as_ptr()) as *const u8);
__init[45] = ((b"IR_PERIOD\0".as_ptr()) as *const u8);
__init[46] = ((b"BITRATE_BOOST\0".as_ptr()) as *const u8);
__init[47] = ((b"BLUR_RESOLUTION\0".as_ptr()) as *const u8);
__init[48] = ((b"OUTPUT_ORDER\0".as_ptr()) as *const u8);
__init[49] = ((b"INPUT_BUF_HOST_MAX_COUNT\0".as_ptr()) as *const u8);
__init[50] = ((b"OUTPUT_BUF_HOST_MAX_COUNT\0".as_ptr()) as *const u8);
__init[51] = ((b"DELIVERY_MODE\0".as_ptr()) as *const u8);
__init[52] = ((b"VUI_TIMING_INFO\0".as_ptr()) as *const u8);
__init[53] = ((b"SLICE_DECODE\0".as_ptr()) as *const u8);
__init[54] = ((b"INBUF_FENCE_TYPE\0".as_ptr()) as *const u8);
__init[55] = ((b"OUTBUF_FENCE_TYPE\0".as_ptr()) as *const u8);
__init[56] = ((b"INBUF_FENCE_DIRECTION\0".as_ptr()) as *const u8);
__init[57] = ((b"OUTBUF_FENCE_DIRECTION\0".as_ptr()) as *const u8);
__init[58] = ((b"PROFILE\0".as_ptr()) as *const u8);
__init[59] = ((b"ENH_LAYER_COUNT\0".as_ptr()) as *const u8);
__init[60] = ((b"BIT_RATE\0".as_ptr()) as *const u8);
__init[61] = ((b"LOWLATENCY_MODE\0".as_ptr()) as *const u8);
__init[62] = ((b"GOP_SIZE\0".as_ptr()) as *const u8);
__init[63] = ((b"B_FRAME\0".as_ptr()) as *const u8);
__init[64] = ((b"ALL_INTRA\0".as_ptr()) as *const u8);
__init[65] = ((b"MIN_QUALITY\0".as_ptr()) as *const u8);
__init[66] = ((b"CONTENT_ADAPTIVE_CODING\0".as_ptr()) as *const u8);
__init[67] = ((b"BLUR_TYPES\0".as_ptr()) as *const u8);
__init[68] = ((b"REQUEST_PREPROCESS\0".as_ptr()) as *const u8);
__init[69] = ((b"SLICE_MODE\0".as_ptr()) as *const u8);
__init[70] = ((b"FRAME_WIDTH\0".as_ptr()) as *const u8);
__init[71] = ((b"LOSSLESS_FRAME_WIDTH\0".as_ptr()) as *const u8);
__init[72] = ((b"SECURE_FRAME_WIDTH\0".as_ptr()) as *const u8);
__init[73] = ((b"FRAME_HEIGHT\0".as_ptr()) as *const u8);
__init[74] = ((b"LOSSLESS_FRAME_HEIGHT\0".as_ptr()) as *const u8);
__init[75] = ((b"SECURE_FRAME_HEIGHT\0".as_ptr()) as *const u8);
__init[76] = ((b"PIX_FMTS\0".as_ptr()) as *const u8);
__init[77] = ((b"MIN_BUFFERS_INPUT\0".as_ptr()) as *const u8);
__init[78] = ((b"MIN_BUFFERS_OUTPUT\0".as_ptr()) as *const u8);
__init[79] = ((b"MBPF\0".as_ptr()) as *const u8);
__init[80] = ((b"BATCH_MBPF\0".as_ptr()) as *const u8);
__init[81] = ((b"BATCH_FPS\0".as_ptr()) as *const u8);
__init[82] = ((b"LOSSLESS_MBPF\0".as_ptr()) as *const u8);
__init[83] = ((b"SECURE_MBPF\0".as_ptr()) as *const u8);
__init[84] = ((b"FRAME_RATE\0".as_ptr()) as *const u8);
__init[85] = ((b"OPERATING_RATE\0".as_ptr()) as *const u8);
__init[86] = ((b"INPUT_RATE\0".as_ptr()) as *const u8);
__init[87] = ((b"TIMESTAMP_RATE\0".as_ptr()) as *const u8);
__init[88] = ((b"SCALE_FACTOR\0".as_ptr()) as *const u8);
__init[89] = ((b"MB_CYCLES_VSP\0".as_ptr()) as *const u8);
__init[90] = ((b"MB_CYCLES_VPP\0".as_ptr()) as *const u8);
__init[91] = ((b"MB_CYCLES_LP\0".as_ptr()) as *const u8);
__init[92] = ((b"MB_CYCLES_FW\0".as_ptr()) as *const u8);
__init[93] = ((b"MB_CYCLES_FW_VPP\0".as_ptr()) as *const u8);
__init[94] = ((b"ENC_RING_BUFFER_COUNT\0".as_ptr()) as *const u8);
__init[95] = ((b"CLIENT_ID\0".as_ptr()) as *const u8);
__init[96] = ((b"SECURE_MODE\0".as_ptr()) as *const u8);
__init[97] = ((b"FENCE_ID\0".as_ptr()) as *const u8);
__init[98] = ((b"FENCE_FD\0".as_ptr()) as *const u8);
__init[99] = ((b"FENCE_ERROR_DATA_CORRUPT\0".as_ptr()) as *const u8);
__init[100] = ((b"TS_REORDER\0".as_ptr()) as *const u8);
__init[101] = ((b"HFLIP\0".as_ptr()) as *const u8);
__init[102] = ((b"VFLIP\0".as_ptr()) as *const u8);
__init[103] = ((b"ROTATION\0".as_ptr()) as *const u8);
__init[104] = ((b"SUPER_FRAME\0".as_ptr()) as *const u8);
__init[105] = ((b"HEADER_MODE\0".as_ptr()) as *const u8);
__init[106] = ((b"PREPEND_SPSPPS_TO_IDR\0".as_ptr()) as *const u8);
__init[107] = ((b"WITHOUT_STARTCODE\0".as_ptr()) as *const u8);
__init[108] = ((b"NAL_LENGTH_FIELD\0".as_ptr()) as *const u8);
__init[109] = ((b"REQUEST_I_FRAME\0".as_ptr()) as *const u8);
__init[110] = ((b"BITRATE_MODE\0".as_ptr()) as *const u8);
__init[111] = ((b"LOSSLESS\0".as_ptr()) as *const u8);
__init[112] = ((b"FRAME_SKIP_MODE\0".as_ptr()) as *const u8);
__init[113] = ((b"FRAME_RC_ENABLE\0".as_ptr()) as *const u8);
__init[114] = ((b"GOP_CLOSURE\0".as_ptr()) as *const u8);
__init[115] = ((b"CSC\0".as_ptr()) as *const u8);
__init[116] = ((b"CSC_CUSTOM_MATRIX\0".as_ptr()) as *const u8);
__init[117] = ((b"USE_LTR\0".as_ptr()) as *const u8);
__init[118] = ((b"MARK_LTR\0".as_ptr()) as *const u8);
__init[119] = ((b"BASELAYER_PRIORITY\0".as_ptr()) as *const u8);
__init[120] = ((b"IR_TYPE\0".as_ptr()) as *const u8);
__init[121] = ((b"AU_DELIMITER\0".as_ptr()) as *const u8);
__init[122] = ((b"GRID_ENABLE\0".as_ptr()) as *const u8);
__init[123] = ((b"GRID_SIZE\0".as_ptr()) as *const u8);
__init[124] = ((b"I_FRAME_MIN_QP\0".as_ptr()) as *const u8);
__init[125] = ((b"P_FRAME_MIN_QP\0".as_ptr()) as *const u8);
__init[126] = ((b"B_FRAME_MIN_QP\0".as_ptr()) as *const u8);
__init[127] = ((b"I_FRAME_MAX_QP\0".as_ptr()) as *const u8);
__init[128] = ((b"P_FRAME_MAX_QP\0".as_ptr()) as *const u8);
__init[129] = ((b"B_FRAME_MAX_QP\0".as_ptr()) as *const u8);
__init[130] = ((b"LAYER_TYPE\0".as_ptr()) as *const u8);
__init[131] = ((b"LAYER_ENABLE\0".as_ptr()) as *const u8);
__init[132] = ((b"L0_BR\0".as_ptr()) as *const u8);
__init[133] = ((b"L1_BR\0".as_ptr()) as *const u8);
__init[134] = ((b"L2_BR\0".as_ptr()) as *const u8);
__init[135] = ((b"L3_BR\0".as_ptr()) as *const u8);
__init[136] = ((b"L4_BR\0".as_ptr()) as *const u8);
__init[137] = ((b"L5_BR\0".as_ptr()) as *const u8);
__init[138] = ((b"LEVEL\0".as_ptr()) as *const u8);
__init[139] = ((b"HEVC_TIER\0".as_ptr()) as *const u8);
__init[140] = ((b"AV1_TIER\0".as_ptr()) as *const u8);
__init[141] = ((b"DISPLAY_DELAY_ENABLE\0".as_ptr()) as *const u8);
__init[142] = ((b"DISPLAY_DELAY\0".as_ptr()) as *const u8);
__init[143] = ((b"CONCEAL_COLOR_8BIT\0".as_ptr()) as *const u8);
__init[144] = ((b"CONCEAL_COLOR_10BIT\0".as_ptr()) as *const u8);
__init[145] = ((b"LF_MODE\0".as_ptr()) as *const u8);
__init[146] = ((b"LF_ALPHA\0".as_ptr()) as *const u8);
__init[147] = ((b"LF_BETA\0".as_ptr()) as *const u8);
__init[148] = ((b"SLICE_MAX_BYTES\0".as_ptr()) as *const u8);
__init[149] = ((b"SLICE_MAX_MB\0".as_ptr()) as *const u8);
__init[150] = ((b"MB_RC\0".as_ptr()) as *const u8);
__init[151] = ((b"CHROMA_QP_INDEX_OFFSET\0".as_ptr()) as *const u8);
__init[152] = ((b"PIPE\0".as_ptr()) as *const u8);
__init[153] = ((b"POC\0".as_ptr()) as *const u8);
__init[154] = ((b"MAX_NUM_REORDER_FRAMES\0".as_ptr()) as *const u8);
__init[155] = ((b"CODED_FRAMES\0".as_ptr()) as *const u8);
__init[156] = ((b"BIT_DEPTH\0".as_ptr()) as *const u8);
__init[157] = ((b"CODEC_CONFIG\0".as_ptr()) as *const u8);
__init[158] = ((b"BITSTREAM_SIZE_OVERWRITE\0".as_ptr()) as *const u8);
__init[159] = ((b"THUMBNAIL_MODE\0".as_ptr()) as *const u8);
__init[160] = ((b"DEFAULT_HEADER\0".as_ptr()) as *const u8);
__init[161] = ((b"RAP_FRAME\0".as_ptr()) as *const u8);
__init[162] = ((b"SEQ_CHANGE_AT_SYNC_FRAME\0".as_ptr()) as *const u8);
__init[163] = ((b"QUALITY_MODE\0".as_ptr()) as *const u8);
__init[164] = ((b"PRIORITY\0".as_ptr()) as *const u8);
__init[165] = ((b"FIRMWARE_PRIORITY_OFFSET\0".as_ptr()) as *const u8);
__init[166] = ((b"CRITICAL_PRIORITY\0".as_ptr()) as *const u8);
__init[167] = ((b"RESERVE_DURATION\0".as_ptr()) as *const u8);
__init[168] = ((b"FILM_GRAIN\0".as_ptr()) as *const u8);
__init[169] = ((b"SUPER_BLOCK\0".as_ptr()) as *const u8);
__init[170] = ((b"DRAP\0".as_ptr()) as *const u8);
__init[171] = ((b"ENC_IP_CR\0".as_ptr()) as *const u8);
__init[172] = ((b"COMPLEXITY\0".as_ptr()) as *const u8);
__init[173] = ((b"CABAC_MAX_BITRATE\0".as_ptr()) as *const u8);
__init[174] = ((b"CAVLC_MAX_BITRATE\0".as_ptr()) as *const u8);
__init[175] = ((b"ALLINTRA_MAX_BITRATE\0".as_ptr()) as *const u8);
__init[176] = ((b"LOWLATENCY_MAX_BITRATE\0".as_ptr()) as *const u8);
__init[177] = ((b"LAST_FLAG_EVENT_ENABLE\0".as_ptr()) as *const u8);
__init[178] = ((b"NUM_COMV\0".as_ptr()) as *const u8);
__init[179] = ((b"SIGNAL_COLOR_INFO\0".as_ptr()) as *const u8);
__init[180] = ((b"OPEN_GOP\0".as_ptr()) as *const u8);
__init[181] = ((b"CAPTURE_DATA_OFFSET\0".as_ptr()) as *const u8);
__init[182] = ((b"INST_CAP_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut buf_type_name_arr: [*const u8; 16] = unsafe { { let mut __init: [*const u8; 16] = core::mem::zeroed();
__init[0] = ((b"NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"INPUT\0".as_ptr()) as *const u8);
__init[2] = ((b"OUTPUT\0".as_ptr()) as *const u8);
__init[3] = ((b"INPUT_META\0".as_ptr()) as *const u8);
__init[4] = ((b"OUTPUT_META\0".as_ptr()) as *const u8);
__init[5] = ((b"READ_ONLY\0".as_ptr()) as *const u8);
__init[6] = ((b"INTERFACE_QUEUE\0".as_ptr()) as *const u8);
__init[7] = ((b"BIN\0".as_ptr()) as *const u8);
__init[8] = ((b"ARP\0".as_ptr()) as *const u8);
__init[9] = ((b"COMV\0".as_ptr()) as *const u8);
__init[10] = ((b"NON_COMV\0".as_ptr()) as *const u8);
__init[11] = ((b"LINE\0".as_ptr()) as *const u8);
__init[12] = ((b"DPB\0".as_ptr()) as *const u8);
__init[13] = ((b"PERSIST\0".as_ptr()) as *const u8);
__init[14] = ((b"VPSS\0".as_ptr()) as *const u8);
__init[15] = ((b"PARTIAL_DATA\0".as_ptr()) as *const u8);
__init } };
    pub static mut buf_region_name_arr: [*const u8; 7] = unsafe { { let mut __init: [*const u8; 7] = core::mem::zeroed();
__init[0] = ((b"REGION_NONE\0".as_ptr()) as *const u8);
__init[1] = ((b"NON_SECURE\0".as_ptr()) as *const u8);
__init[2] = ((b"NON_SECURE_PIXEL\0".as_ptr()) as *const u8);
__init[3] = ((b"SECURE_PIXEL\0".as_ptr()) as *const u8);
__init[4] = ((b"SECURE_NONPIXEL\0".as_ptr()) as *const u8);
__init[5] = ((b"SECURE_BITSTREAM\0".as_ptr()) as *const u8);
__init[6] = ((b"REGION_MAX\0".as_ptr()) as *const u8);
__init } };
    pub static mut inst_allow_name_arr: [*const u8; 5] = unsafe { { let mut __init: [*const u8; 5] = core::mem::zeroed();
__init[0] = ((b"MSM_VIDC_DISALLOW\0".as_ptr()) as *const u8);
__init[1] = ((b"MSM_VIDC_ALLOW\0".as_ptr()) as *const u8);
__init[2] = ((b"MSM_VIDC_DEFER\0".as_ptr()) as *const u8);
__init[3] = ((b"MSM_VIDC_DISCARD\0".as_ptr()) as *const u8);
__init[4] = ((b"MSM_VIDC_IGNORE\0".as_ptr()) as *const u8);
__init } };
}
use __globals::cap_name_arr;
use __globals::buf_type_name_arr;
use __globals::buf_region_name_arr;
use __globals::inst_allow_name_arr;

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cap_name(mut cap_id: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN CAP\0".as_ptr()) as *const u8);
        if ((((cap_id) as u64)) >= ((183 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (cap_name_arr))) as *const *const u8)).wrapping_offset((cap_id) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn buf_name(mut r#type: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN BUF\0".as_ptr()) as *const u8);
        if ((((r#type) as u64)) >= ((16 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (buf_type_name_arr))) as *const *const u8)).wrapping_offset((r#type) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn buf_region_name(mut region: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN REGION\0".as_ptr()) as *const u8);
        if ((((region) as u64)) >= ((7 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (buf_region_name_arr))) as *const *const u8)).wrapping_offset((region) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn allow_name(mut allow: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN\0".as_ptr()) as *const u8);
        if ((((allow) as u64)) >= ((5 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (inst_allow_name_arr))) as *const *const u8)).wrapping_offset((allow) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_type_name(mut port: u32) -> *const u8 {
    match ((port) as i128) {
        10 => '__kf_sw_1: {
            return ((b"INPUT\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"OUTPUT\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"INPUT_META\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"OUTPUT_META\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_pixelfmt_name(mut inst: *mut msm_vidc_inst, mut pixfmt: u32) -> *const u8 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut codec_info: *const codec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const codec_info);
    let mut color_format_info: *const color_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const color_format_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    codec_info = (((*(((*((*(core)).platform)).data).format_data)).codec_info) as *const codec_info);
    size = (*(((*((*(core)).platform)).data).format_data)).codec_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(codec_info).wrapping_offset((i) as isize))).v4l2_codec) == (pixfmt)) {
                return ((*(codec_info).wrapping_offset((i) as isize))).pixfmt_name;
            }
        }
    }
    color_format_info = (((*(((*((*(core)).platform)).data).format_data)).color_format_info) as *const color_format_info);
    size = (*(((*((*(core)).platform)).data).format_data)).color_format_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_2; }
            if ((((*(color_format_info).wrapping_offset((i) as isize))).v4l2_color_format) == (pixfmt)) {
                return ((*(color_format_info).wrapping_offset((i) as isize))).pixfmt_name;
            }
        }
    }
    return ((b"UNKNOWN\0".as_ptr()) as *const u8);
}

// source line 157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_vidc_buffer(mut tag: u32, mut tag_str: *const u8, mut str: *const u8, mut inst: *mut msm_vidc_inst, mut vbuf: *mut msm_vidc_buffer) {
    let mut dbuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut f_inode: *mut inode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inode);
    let mut inode_num: u64 = (0 as u64);
    let mut ref_count: i64 = ((((1 as i32)).wrapping_neg()) as i64);
    if (((((!(!(vbuf).is_null()))) || ((!(!(tag_str).is_null()))))) || ((!(!(str).is_null())))) {
        return;
    }
    dbuf = (((*(vbuf)).dmabuf) as *mut dma_buf);
    if ((!(dbuf).is_null()) && (!((*(dbuf)).file).is_null())) {
        f_inode = file_inode((((*(dbuf)).file) as *const file));
        if !(f_inode).is_null() {
            inode_num = (*(f_inode)).i_ino;
            ref_count = ((file_ref_read((((&raw mut (*((*(dbuf)).file)).f_ref)) as *mut file_ref_t))) as i64);
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & (tag))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s: idx %2d fd %3d off %d daddr %#llx inode %8lu ref %2ld size %8d filled %8d flags %#x ts %8lld attr %#x dbuf_get %d attach %d map %d counts(etb ebd ftb fbd) %4llu %4llu %4llu %4llu\n\0".as_ptr()) as *const u8), tag_str, (((&raw mut (*(inst)).debug_str)) as *mut u8), str, buf_name((*(vbuf)).r#type), (*(vbuf)).index, (*(vbuf)).fd, (*(vbuf)).data_offset, (*(vbuf)).device_addr, inode_num, ref_count, (*(vbuf)).buffer_size, (*(vbuf)).data_size, (*(vbuf)).flags, (*(vbuf)).timestamp, (*(vbuf)).attr, ((msm_vidc_buffer::__bf_get_dbuf_get(((vbuf) as *const msm_vidc_buffer))) as i32), (if !((*(vbuf)).attach).is_null() { (1 as i32) } else { (0 as i32) }), (if !((*(vbuf)).sg_table).is_null() { (1 as i32) } else { (0 as i32) }), ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd) };
        }
    }
    trace_msm_v4l2_vidc_buffer_event_log(inst, str, buf_name((*(vbuf)).r#type), vbuf, inode_num, ref_count);
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_vb2_buffer(mut str: *const u8, mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) {
    if (((((*(vb2)).r#type) == ((((10 as i32)) as u32)))) || ((((*(vb2)).r#type) == ((((9 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s: idx %2d fd %d off %d size %d filled %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), str, (if (((*(vb2)).r#type) == ((((10 as i32)) as u32))) { ((b"INPUT\0".as_ptr()) as *mut u8) } else { ((b"OUTPUT\0".as_ptr()) as *mut u8) }), (*(vb2)).index, (((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).m).fd, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).length, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused) };
            }
        }
    } else {
        if (((((*(vb2)).r#type) == ((((14 as i32)) as u32)))) || ((((*(vb2)).r#type) == ((((13 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s: idx %2d fd %d off %d size %d filled %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), str, (if (((*(vb2)).r#type) == ((((10 as i32)) as u32))) { ((b"INPUT_META\0".as_ptr()) as *mut u8) } else { ((b"OUTPUT_META\0".as_ptr()) as *mut u8) }), (*(vb2)).index, (((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).m).fd, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).length, ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused) };
                }
            }
        }
    }
}

// source line 211
unsafe extern "C" fn print_buffer_stats(mut tag: u32, mut tag_str: *const u8, mut inst: *mut msm_vidc_inst, mut stats: *mut msm_vidc_buffer_stats) {
    if (((!(!(tag_str).is_null()))) || ((!(!(stats).is_null())))) {
        return;
    }
    if (((((((!(((*(stats)).etb_time_ms) != 0))) || ((!(((*(stats)).ebd_time_ms) != 0))))) || ((!(((*(stats)).ftb_time_ms) != 0))))) || ((!(((*(stats)).fbd_time_ms) != 0)))) {
        return;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & (tag))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: f.no %4u ts %16llu (etb ebd ftb fbd)ms %6u %6u %6u %6u (ebd-etb fbd-etb etb-ftb)ms %4d %4d %4d size %8u attr %#x\n\0".as_ptr()) as *const u8), tag_str, (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(stats)).frame_num, (*(stats)).timestamp, (*(stats)).etb_time_ms, (*(stats)).ebd_time_ms, (*(stats)).ftb_time_ms, (*(stats)).fbd_time_ms, (((*(stats)).ebd_time_ms).wrapping_sub((*(stats)).etb_time_ms)), (((*(stats)).fbd_time_ms).wrapping_sub((*(stats)).etb_time_ms)), (((*(stats)).etb_time_ms).wrapping_sub((*(stats)).ftb_time_ms)), (*(stats)).data_size, (*(stats)).flags) };
        }
    }
}

// source line 230
unsafe extern "C" fn msm_vidc_get_buffer_stats_flag(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut flags: u32 = (0 as u32);
    if (((*(inst)).hfi_frame_info).data_corrupt) != 0 {
        { let __old = flags; let __nv = (__old | ((((1 as i32)) as u32))); flags = __nv; __nv };
    }
    if (((*(inst)).hfi_frame_info).overflow) != 0 {
        { let __old = flags; let __nv = (__old | ((((2 as i32)) as u32))); flags = __nv; __nv };
    }
    if (((*(inst)).hfi_frame_info).no_output) != 0 {
        { let __old = flags; let __nv = (__old | ((((4 as i32)) as u32))); flags = __nv; __nv };
    }
    if (((*(inst)).hfi_frame_info).subframe_input) != 0 {
        { let __old = flags; let __nv = (__old | ((((8 as i32)) as u32))); flags = __nv; __nv };
    }
    return flags;
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_suspend(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_suspend(core);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_add_buffer_stats(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer, mut timestamp: u64) -> i32 {
    let mut stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    if (!((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (((!(is_input_buffer((*(buf)).r#type)))) && ((!(is_output_buffer((*(buf)).r#type))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf)).start_time_ms = (({ let __a: u64 = (({ let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((*(inst)).initial_time_us)); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if (!(is_input_buffer((*(buf)).r#type))) {
        return (0 as i32);
    }
    stats = ((msm_vidc_pool_alloc(inst, (((6 as i32)) as u32))) as *mut msm_vidc_buffer_stats);
    if (!(!(stats).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(stats)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(stats)).list)) as *mut list_head), (((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head));
    (*(stats)).frame_num = ((((*(inst)).debug_count).etb) as u32);
    (*(stats)).timestamp = timestamp;
    (*(stats)).ts_offset = (0 as u32);
    (*(stats)).etb_time_ms = (*(buf)).start_time_ms;
    if is_decode_session(inst) {
        (*(stats)).data_size = (*(buf)).data_size;
    }
    return (0 as i32);
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_remove_buffer_stats(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer, mut timestamp: u64) -> i32 {
    let mut stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut dummy_stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut prev_stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut remove_stat: bool = ((0 as i32)) != 0;
    let mut is_first_stat: bool = ((0 as i32)) != 0;
    if (!((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (((!(is_input_buffer((*(buf)).r#type)))) && ((!(is_output_buffer((*(buf)).r#type))))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf)).end_time_ms = (({ let __a: u64 = (({ let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((*(inst)).initial_time_us)); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    {
        { { let __v: *mut msm_vidc_buffer_stats = { {
}
((((((((*((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer_stats = dummy_stats; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(dummy_stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(stats)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(stats)).timestamp).wrapping_sub((((*(stats)).ts_offset) as u64)))) != (timestamp)) {
                continue '__kf_loop_1;
            }
            remove_stat = ((0 as i32)) != 0;
            if is_input_buffer((*(buf)).r#type) {
                if ((*(stats)).ebd_time_ms) != 0 {
                    continue '__kf_loop_1;
                }
                (*(stats)).ebd_time_ms = (*(buf)).end_time_ms;
                { let __lp = ((&raw mut (*(stats)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (msm_vidc_get_buffer_stats_flag(inst))); *__lp = __nv; __nv };
                is_first_stat = (list_is_first((((((&raw mut (*(stats)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head)) as *const list_head))) != 0;
                if (!(is_first_stat)) {
                    prev_stats = { {
}
(((((((((*(stats)).list).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) };
                    if ((((*(prev_stats)).flags) & ((((8 as i32)) as u32)))) != 0 {
                        (*(stats)).ts_offset = (((((*(stats)).timestamp).wrapping_sub((*(prev_stats)).timestamp))) as u32);
                    }
                }
                remove_stat = (!((!(((((*(stats)).flags) & ((((4 as i32)) as u32)))) != 0))));
                { let __old = remove_stat; let __nv = (__old | (((((*(stats)).ebd_time_ms) != 0) && (((*(stats)).fbd_time_ms) != 0)))); remove_stat = __nv; __nv };
            } else {
                if is_output_buffer((*(buf)).r#type) {
                    if ((*(stats)).fbd_time_ms) != 0 {
                        continue '__kf_loop_1;
                    }
                    (*(stats)).ftb_time_ms = (*(buf)).start_time_ms;
                    (*(stats)).fbd_time_ms = (*(buf)).end_time_ms;
                    { let __lp = ((&raw mut (*(stats)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | (msm_vidc_get_buffer_stats_flag(inst))); *__lp = __nv; __nv };
                    if is_encode_session(inst) {
                        (*(stats)).data_size = (*(buf)).data_size;
                    }
                    { let __old = remove_stat; let __nv = (__old | (((((*(stats)).ebd_time_ms) != 0) && (((*(stats)).fbd_time_ms) != 0)))); remove_stat = __nv; __nv };
                }
            }
            if remove_stat {
                list_del_init((((&raw mut (*(stats)).list)) as *mut list_head));
                print_buffer_stats((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), inst, stats);
                msm_vidc_pool_free(inst, ((stats) as *mut core::ffi::c_void));
            }
        }
    }
    return (0 as i32);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_flush_buffer_stats(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut dummy_stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: flush buffer_stats list\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_flush_buffer_stats\0".as_ptr()) as *const u8)) };
        }
    }
    {
        { { let __v: *mut msm_vidc_buffer_stats = { {
}
((((((((*((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer_stats = dummy_stats; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(dummy_stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(stats)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(stats)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((stats) as *mut core::ffi::c_void));
        }
    }
    (*(inst)).initial_time_us = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    return (0 as i32);
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_type_to_driver(mut r#type: u32, mut func: *const u8) -> u32 {
    let mut buffer_type: u32 = (0 as u32);
    match ((r#type) as i128) {
        10 => '__kf_sw_1: {
            buffer_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            buffer_type = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            buffer_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            buffer_type = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid v4l2 buffer type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, r#type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return buffer_type;
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_type_from_driver(mut buffer_type: u32, mut func: *const u8) -> u32 {
    let mut r#type: u32 = (0 as u32);
    match ((buffer_type) as i128) {
        1 => '__kf_sw_1: {
            r#type = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            r#type = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            r#type = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            r#type = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid driver buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, buffer_type) };
                }
            }
            break '__kf_sw_1;
        },
    }
    return r#type;
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_codec_to_driver(mut inst: *mut msm_vidc_inst, mut v4l2_codec: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut codec_info: *const codec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const codec_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut codec: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    codec_info = (((*(((*((*(core)).platform)).data).format_data)).codec_info) as *const codec_info);
    size = (*(((*((*(core)).platform)).data).format_data)).codec_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(codec_info).wrapping_offset((i) as isize))).v4l2_codec) == (v4l2_codec)) {
                return ((*(codec_info).wrapping_offset((i) as isize))).vidc_codec;
            }
        }
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid v4l2 codec %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, v4l2_codec) };
        }
    }
    return codec;
}

// source line 451
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_codec_from_driver(mut inst: *mut msm_vidc_inst, mut codec: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut codec_info: *const codec_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const codec_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut v4l2_codec: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    codec_info = (((*(((*((*(core)).platform)).data).format_data)).codec_info) as *const codec_info);
    size = (*(((*((*(core)).platform)).data).format_data)).codec_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(codec_info).wrapping_offset((i) as isize))).vidc_codec) == (codec)) {
                return ((*(codec_info).wrapping_offset((i) as isize))).v4l2_codec;
            }
        }
    }
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid driver codec %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, codec) };
        }
    }
    return v4l2_codec;
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_colorformat_to_driver(mut inst: *mut msm_vidc_inst, mut v4l2_colorformat: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut color_format_info: *const color_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const color_format_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut colorformat: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    color_format_info = (((*(((*((*(core)).platform)).data).format_data)).color_format_info) as *const color_format_info);
    size = (*(((*((*(core)).platform)).data).format_data)).color_format_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(color_format_info).wrapping_offset((i) as isize))).v4l2_color_format) == (v4l2_colorformat)) {
                return ((*(color_format_info).wrapping_offset((i) as isize))).vidc_color_format;
            }
        }
    }
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid v4l2 color format %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, v4l2_colorformat) };
        }
    }
    return colorformat;
}

// source line 494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_colorformat_from_driver(mut inst: *mut msm_vidc_inst, mut colorformat: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut color_format_info: *const color_format_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const color_format_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut v4l2_colorformat: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    color_format_info = (((*(((*((*(core)).platform)).data).format_data)).color_format_info) as *const color_format_info);
    size = (*(((*((*(core)).platform)).data).format_data)).color_format_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(color_format_info).wrapping_offset((i) as isize))).vidc_color_format) == (colorformat)) {
                return ((*(color_format_info).wrapping_offset((i) as isize))).v4l2_color_format;
            }
        }
    }
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid driver color format %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, colorformat) };
        }
    }
    return v4l2_colorformat;
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_color_primaries_to_driver(mut inst: *mut msm_vidc_inst, mut v4l2_primaries: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut color_prim_info: *const color_primaries_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const color_primaries_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut vidc_color_primaries: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    color_prim_info = (((*(((*((*(core)).platform)).data).format_data)).color_prim_info) as *const color_primaries_info);
    size = (*(((*((*(core)).platform)).data).format_data)).color_prim_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(color_prim_info).wrapping_offset((i) as isize))).v4l2_color_primaries) == (v4l2_primaries)) {
                return ((*(color_prim_info).wrapping_offset((i) as isize))).vidc_color_primaries;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid v4l2 color primaries %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, v4l2_primaries) };
        }
    }
    return vidc_color_primaries;
}

// source line 539
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_color_primaries_from_driver(mut inst: *mut msm_vidc_inst, mut vidc_color_primaries: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut color_prim_info: *const color_primaries_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const color_primaries_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut v4l2_primaries: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    color_prim_info = (((*(((*((*(core)).platform)).data).format_data)).color_prim_info) as *const color_primaries_info);
    size = (*(((*((*(core)).platform)).data).format_data)).color_prim_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(color_prim_info).wrapping_offset((i) as isize))).vidc_color_primaries) == (vidc_color_primaries)) {
                return ((*(color_prim_info).wrapping_offset((i) as isize))).v4l2_color_primaries;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hfi color primaries %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, vidc_color_primaries) };
        }
    }
    return v4l2_primaries;
}

// source line 562
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_transfer_char_to_driver(mut inst: *mut msm_vidc_inst, mut v4l2_transfer_char: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut transfer_char_info: *const transfer_char_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const transfer_char_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut vidc_transfer_char: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    transfer_char_info = (((*(((*((*(core)).platform)).data).format_data)).transfer_char_info) as *const transfer_char_info);
    size = (*(((*((*(core)).platform)).data).format_data)).transfer_char_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(transfer_char_info).wrapping_offset((i) as isize))).v4l2_transfer_char) == (v4l2_transfer_char)) {
                return ((*(transfer_char_info).wrapping_offset((i) as isize))).vidc_transfer_char;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid v4l2 transfer char %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, v4l2_transfer_char) };
        }
    }
    return vidc_transfer_char;
}

// source line 585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_transfer_char_from_driver(mut inst: *mut msm_vidc_inst, mut vidc_transfer_char: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut transfer_char_info: *const transfer_char_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const transfer_char_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut v4l2_transfer_char: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    transfer_char_info = (((*(((*((*(core)).platform)).data).format_data)).transfer_char_info) as *const transfer_char_info);
    size = (*(((*((*(core)).platform)).data).format_data)).transfer_char_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(transfer_char_info).wrapping_offset((i) as isize))).vidc_transfer_char) == (vidc_transfer_char)) {
                return ((*(transfer_char_info).wrapping_offset((i) as isize))).v4l2_transfer_char;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hfi transfer char %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, vidc_transfer_char) };
        }
    }
    return v4l2_transfer_char;
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_matrix_coeff_to_driver(mut inst: *mut msm_vidc_inst, mut v4l2_matrix_coeff: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut matrix_coeff_info: *const matrix_coeff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const matrix_coeff_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut vidc_matrix_coeff: u32 = (((3 as i32)) as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    matrix_coeff_info = (((*(((*((*(core)).platform)).data).format_data)).matrix_coeff_info) as *const matrix_coeff_info);
    size = (*(((*((*(core)).platform)).data).format_data)).matrix_coeff_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(matrix_coeff_info).wrapping_offset((i) as isize))).v4l2_matrix_coeff) == (v4l2_matrix_coeff)) {
                return ((*(matrix_coeff_info).wrapping_offset((i) as isize))).vidc_matrix_coeff;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid v4l2 matrix coeff %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, v4l2_matrix_coeff) };
        }
    }
    return vidc_matrix_coeff;
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_matrix_coeff_from_driver(mut inst: *mut msm_vidc_inst, mut vidc_matrix_coeff: u32, mut func: *const u8) -> u32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut matrix_coeff_info: *const matrix_coeff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const matrix_coeff_info);
    let mut i: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut v4l2_matrix_coeff: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    matrix_coeff_info = (((*(((*((*(core)).platform)).data).format_data)).matrix_coeff_info) as *const matrix_coeff_info);
    size = (*(((*((*(core)).platform)).data).format_data)).matrix_coeff_info_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (size))) { break '__kf_loop_1; }
            if ((((*(matrix_coeff_info).wrapping_offset((i) as isize))).vidc_matrix_coeff) == (vidc_matrix_coeff)) {
                return ((*(matrix_coeff_info).wrapping_offset((i) as isize))).v4l2_matrix_coeff;
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid hfi matrix coeff %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, vidc_matrix_coeff) };
        }
    }
    return v4l2_matrix_coeff;
}

// source line 654
#[unsafe(no_mangle)]
pub unsafe extern "C" fn v4l2_type_to_driver_port(mut inst: *mut msm_vidc_inst, mut r#type: u32, mut func: *const u8) -> i32 {
    let mut port: i32 = 0 as i32;
    if ((r#type) == ((((10 as i32)) as u32))) {
        port = (0 as i32);
    } else {
        if ((r#type) == ((((14 as i32)) as u32))) {
            port = (2 as i32);
        } else {
            if ((r#type) == ((((9 as i32)) as u32))) {
                port = (1 as i32);
            } else {
                if ((r#type) == ((((13 as i32)) as u32))) {
                    port = (3 as i32);
                } else {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: port not found for v4l2 type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, r#type) };
                        }
                    }
                    port = ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return port;
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32, mut func: *const u8) -> *mut msm_vidc_buffers {
    match ((buffer_type) as i128) {
        1 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).input)) as *mut msm_vidc_buffers);
        },
        3 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).input_meta)) as *mut msm_vidc_buffers);
        },
        2 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).output)) as *mut msm_vidc_buffers);
        },
        4 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).output_meta)) as *mut msm_vidc_buffers);
        },
        5 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).read_only)) as *mut msm_vidc_buffers);
        },
        7 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).bin)) as *mut msm_vidc_buffers);
        },
        8 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).arp)) as *mut msm_vidc_buffers);
        },
        9 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).comv)) as *mut msm_vidc_buffers);
        },
        10 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).non_comv)) as *mut msm_vidc_buffers);
        },
        11 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).line)) as *mut msm_vidc_buffers);
        },
        12 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).dpb)) as *mut msm_vidc_buffers);
        },
        13 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).persist)) as *mut msm_vidc_buffers);
        },
        14 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).vpss)) as *mut msm_vidc_buffers);
        },
        15 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).buffers).partial_data)) as *mut msm_vidc_buffers);
        },
        6 => '__kf_sw_1: {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid driver buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, buffer_type) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers)
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_mem_info(mut inst: *mut msm_vidc_inst, mut buffer_type: u32, mut func: *const u8) -> *mut msm_vidc_mem_list {
    match ((buffer_type) as i128) {
        7 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).bin)) as *mut msm_vidc_mem_list);
        },
        8 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).arp)) as *mut msm_vidc_mem_list);
        },
        9 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).comv)) as *mut msm_vidc_mem_list);
        },
        10 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).non_comv)) as *mut msm_vidc_mem_list);
        },
        11 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).line)) as *mut msm_vidc_mem_list);
        },
        12 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).dpb)) as *mut msm_vidc_mem_list);
        },
        13 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).persist)) as *mut msm_vidc_mem_list);
        },
        14 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).vpss)) as *mut msm_vidc_mem_list);
        },
        15 => '__kf_sw_1: {
            return (((&raw mut ((*(inst)).mem_info).partial_data)) as *mut msm_vidc_mem_list);
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid driver buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, buffer_type) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem_list);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem_list)
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn res_is_greater_than(mut width: u32, mut height: u32, mut ref_width: u32, mut ref_height: u32) -> bool {
    let mut num_mbs: u32 = (({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    let mut max_side: u32 = { let mut __UNIQUE_ID_x__712: u32 = ref_width;
let mut __UNIQUE_ID_y__713: u32 = ref_height;
{
    {
    }
}
(if ((__UNIQUE_ID_x__712) > (__UNIQUE_ID_y__713)) { __UNIQUE_ID_x__712 } else { __UNIQUE_ID_y__713 }) };
    if ((((((num_mbs) > ((({ let __a: u32 = ((((ref_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((ref_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) || (((width) > (max_side))))) || (((height) > (max_side)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn res_is_greater_than_or_equal_to(mut width: u32, mut height: u32, mut ref_width: u32, mut ref_height: u32) -> bool {
    let mut num_mbs: u32 = (({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    let mut max_side: u32 = { let mut __UNIQUE_ID_x__715: u32 = ref_width;
let mut __UNIQUE_ID_y__716: u32 = ref_height;
{
    {
    }
}
(if ((__UNIQUE_ID_x__715) > (__UNIQUE_ID_y__716)) { __UNIQUE_ID_x__715 } else { __UNIQUE_ID_y__716 }) };
    if ((((((num_mbs) >= ((({ let __a: u32 = ((((ref_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((ref_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) || (((width) >= (max_side))))) || (((height) >= (max_side)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn res_is_less_than(mut width: u32, mut height: u32, mut ref_width: u32, mut ref_height: u32) -> bool {
    let mut num_mbs: u32 = (({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    let mut max_side: u32 = { let mut __UNIQUE_ID_x__718: u32 = ref_width;
let mut __UNIQUE_ID_y__719: u32 = ref_height;
{
    {
    }
}
(if ((__UNIQUE_ID_x__718) > (__UNIQUE_ID_y__719)) { __UNIQUE_ID_x__718 } else { __UNIQUE_ID_y__719 }) };
    if ((((((num_mbs) < ((({ let __a: u32 = ((((ref_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((ref_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) && (((width) < (max_side))))) && (((height) < (max_side)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn res_is_less_than_or_equal_to(mut width: u32, mut height: u32, mut ref_width: u32, mut ref_height: u32) -> bool {
    let mut num_mbs: u32 = (({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    let mut max_side: u32 = { let mut __UNIQUE_ID_x__721: u32 = ref_width;
let mut __UNIQUE_ID_y__722: u32 = ref_height;
{
    {
    }
}
(if ((__UNIQUE_ID_x__721) > (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
    if ((((((num_mbs) <= ((({ let __a: u32 = ((((ref_height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((ref_width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))))) && (((width) <= (max_side))))) && (((height) <= (max_side)))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 804
#[unsafe(no_mangle)]
pub unsafe extern "C" fn signal_session_msg_receipt(mut inst: *mut msm_vidc_inst, mut cmd: u32) -> i32 {
    if ((cmd) < ((((3 as i32)) as u32))) {
        complete((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((cmd) as isize))) as *mut completion));
    }
    return (0 as i32);
}

// source line 812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_metadata_delivery(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut port: u32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_metadata_subscription(mut inst: *mut msm_vidc_inst, mut cap_id: u32, mut port: u32) -> bool {
    let mut is_allowed: bool = ((1 as i32)) != 0;
    if ((port) == ((0 as u32))) {
        match ((cap_id) as i128) {
            16 | 2 | 3 | 13 | 14 | 15 => '__kf_sw_1: {
                if (!(is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap: %24s not allowed as output buffer fence is disabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_metadata_subscription\0".as_ptr()) as *const u8), cap_name(cap_id)) };
                        }
                    }
                    is_allowed = ((0 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            17 => '__kf_sw_1: {
                if (!(is_ubwc_colorformat(((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((76 as i32)) as isize))).value) as u32)))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap: %24s not allowed for split mode\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_metadata_subscription\0".as_ptr()) as *const u8), cap_name(cap_id)) };
                        }
                    }
                    is_allowed = ((0 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                is_allowed = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            is_allowed = ((1 as i32)) != 0;
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_metadata_subscription\0".as_ptr()) as *const u8), port) };
                }
            }
            is_allowed = ((0 as i32)) != 0;
        }
    }
    return is_allowed;
}

// source line 860
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_property(mut inst: *mut msm_vidc_inst, mut hfi_id: u32) -> bool {
    let mut is_allowed: bool = ((1 as i32)) != 0;
    match ((hfi_id) as i128) {
        50332039 | 50332055 => '__kf_sw_1: {
            if (((*(inst)).codec) == ((((16 as i32)) as u32))) {
                is_allowed = ((1 as i32)) != 0;
            } else {
                is_allowed = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        50332043 => '__kf_sw_1: {
            if (!(is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32)))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap: %24s not enabled, hence not allowed to subscribe\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_property\0".as_ptr()) as *const u8), cap_name((((7 as i32)) as u32))) };
                    }
                }
                is_allowed = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            is_allowed = ((1 as i32)) != 0;
            break '__kf_sw_1;
        },
    }
    return is_allowed;
}

// source line 888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_input_psc(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut allow: u32 = (((1 as i32)) as u32);
    if is_sub_state(inst, (((2 as i32)) as u32)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not allowed in sub state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_input_psc\0".as_ptr()) as *const u8), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
            }
        }
        return (0 as u32);
    }
    return allow;
}

// source line 905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_drain_last_flag(mut inst: *mut msm_vidc_inst) -> bool {
    if (((((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((16 as i32)) as u32))) as i32)) != 0))) && ((!(is_sub_state(inst, (((4 as i32)) as u32)))))) {
        return ((1 as i32)) != 0;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not allowed in sub state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_drain_last_flag\0".as_ptr()) as *const u8), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_psc_last_flag(mut inst: *mut msm_vidc_inst) -> bool {
    if (((((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((16 as i32)) as u32))) as i32)) != 0))) && ((!(is_sub_state(inst, (((8 as i32)) as u32)))))) {
        return ((1 as i32)) != 0;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not allowed in sub state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_psc_last_flag\0".as_ptr()) as *const u8), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
        }
    }
    return ((0 as i32)) != 0;
}

// source line 938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_pm_suspend(mut core: *mut msm_vidc_core) -> u32 {
    if (!(core_in_valid_state(core))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_allow_pm_suspend\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
            }
        }
        return (0 as u32);
    }
    if (!(is_core_sub_state(core, (((1 as i32)) as u32)))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Power already disabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_allow_pm_suspend\0".as_ptr()) as *const u8)) };
            }
        }
        return (((4 as i32)) as u32);
    }
    return (((1 as i32)) as u32);
}

// source line 956
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_hevc_10bit_decode_session(mut inst: *mut msm_vidc_inst) -> bool {
    let mut is10bit: bool = ((0 as i32)) != 0;
    let mut colorformat: u32 = 0 as u32;
    if (!(is_decode_session(inst))) {
        return ((0 as i32)) != 0;
    }
    colorformat = v4l2_colorformat_to_driver(inst, core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))).fmt).pix_mp).pixelformat)) as *const u32), ((b"is_hevc_10bit_decode_session\0".as_ptr()) as *const u8));
    if ((((colorformat) == ((8 as u32)))) || (((colorformat) == ((16 as u32))))) {
        is10bit = ((1 as i32)) != 0;
    }
    return (((((((is_decode_session(inst)) as i32)) != 0) && ((((*(inst)).codec) == ((((2 as i32)) as u32)))))) && ((((is10bit) as i32)) != 0));
}

// source line 976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_state_change_streamon(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut new_state: u32 = (((5 as i32)) as u32);
    if ((((port) == ((((2 as i32)) as u32)))) || (((port) == ((((3 as i32)) as u32))))) {
        return (0 as i32);
    }
    if ((port) == ((0 as u32))) {
        if is_state(inst, (0 as u32)) {
            new_state = (((1 as i32)) as u32);
        } else {
            if is_state(inst, (((2 as i32)) as u32)) {
                new_state = (((3 as i32)) as u32);
            }
        }
    } else {
        if ((port) == ((((1 as i32)) as u32))) {
            if is_state(inst, (0 as u32)) {
                new_state = (((2 as i32)) as u32);
            } else {
                if is_state(inst, (((1 as i32)) as u32)) {
                    new_state = (((3 as i32)) as u32);
                }
            }
        }
    }
    rc = msm_vidc_change_state(inst, new_state, ((b"msm_vidc_state_change_streamon\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_state_change_streamoff(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut new_state: u32 = 0 as u32;
    '__lbl_exit: {
        rc = (0 as i32);
        new_state = (((5 as i32)) as u32);
        if ((((port) == ((((2 as i32)) as u32)))) || (((port) == ((((3 as i32)) as u32))))) {
            return (0 as i32);
        }
        if ((port) == ((0 as u32))) {
            if is_state(inst, (((1 as i32)) as u32)) {
                new_state = (0 as u32);
            } else {
                if is_state(inst, (((3 as i32)) as u32)) {
                    new_state = (((2 as i32)) as u32);
                }
            }
        } else {
            if ((port) == ((((1 as i32)) as u32))) {
                if is_state(inst, (((2 as i32)) as u32)) {
                    new_state = (0 as u32);
                } else {
                    if is_state(inst, (((3 as i32)) as u32)) {
                        new_state = (((1 as i32)) as u32);
                    }
                }
            }
        }
        rc = msm_vidc_change_state(inst, new_state, ((b"msm_vidc_state_change_streamoff\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_drain(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_session_drain(inst, (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_change_sub_state(inst, (0 as u32), (((1 as i32)) as u32), ((b"msm_vidc_process_drain\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    return rc;
}

// source line 1048
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_resume(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clear_sub_state: u32 = (0 as u32);
    let mut drain_pending: bool = ((0 as i32)) != 0;
    msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    if (((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((8 as i32)) as u32))) as i32)) != 0)) {
        clear_sub_state = (((10 as i32)) as u32);
        drain_pending = (((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((4 as i32)) as u32))) as i32)) != 0));
        if (!(drain_pending)) {
            if is_sub_state(inst, (((16 as i32)) as u32)) {
                rc = venus_hfi_session_resume(inst, (0 as u32), (((16777228 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                { let __old = clear_sub_state; let __nv = (__old | ((((16 as i32)) as u32))); clear_sub_state = __nv; __nv };
            }
            if (((((is_sub_state(inst, (((32 as i32)) as u32))) as i32)) != 0) && ((!(is_encode_session(inst))))) {
                rc = venus_hfi_session_resume(inst, (((1 as i32)) as u32), (((16777228 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                { let __old = clear_sub_state; let __nv = (__old | ((((32 as i32)) as u32))); clear_sub_state = __nv; __nv };
            }
        }
    } else {
        if (((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((4 as i32)) as u32))) as i32)) != 0)) {
            clear_sub_state = (((5 as i32)) as u32);
            if is_sub_state(inst, (((16 as i32)) as u32)) {
                rc = venus_hfi_session_resume(inst, (0 as u32), (((16777223 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                { let __old = clear_sub_state; let __nv = (__old | ((((16 as i32)) as u32))); clear_sub_state = __nv; __nv };
            }
            if (((((is_sub_state(inst, (((32 as i32)) as u32))) as i32)) != 0) && ((!(is_encode_session(inst))))) {
                rc = venus_hfi_session_resume(inst, (((1 as i32)) as u32), (((16777223 as i32)) as u32));
                if (rc) != 0 {
                    return rc;
                }
                { let __old = clear_sub_state; let __nv = (__old | ((((32 as i32)) as u32))); clear_sub_state = __nv; __nv };
            }
        }
    }
    rc = msm_vidc_change_sub_state(inst, clear_sub_state, (0 as u32), ((b"msm_vidc_process_resume\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_streamon_input(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clear_sub_state: u32 = (0 as u32);
    let mut set_sub_state: u32 = (0 as u32);
    msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    rc = venus_hfi_start(inst, (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    if is_sub_state(inst, (((16 as i32)) as u32)) {
        rc = msm_vidc_change_sub_state(inst, (((16 as i32)) as u32), (0 as u32), ((b"msm_vidc_process_streamon_input\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
    }
    if (((((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) || ((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0))) || ((((is_sub_state(inst, (((64 as i32)) as u32))) as i32)) != 0)) {
        if (!(is_sub_state(inst, (((16 as i32)) as u32)))) {
            rc = venus_hfi_session_pause(inst, (0 as u32));
            if (rc) != 0 {
                return rc;
            }
            set_sub_state = (((16 as i32)) as u32);
        }
    }
    rc = msm_vidc_state_change_streamon(inst, (0 as u32));
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_change_sub_state(inst, clear_sub_state, set_sub_state, ((b"msm_vidc_process_streamon_input\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_streamon_output(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut clear_sub_state: u32 = (0 as u32);
    let mut set_sub_state: u32 = (0 as u32);
    let mut drain_pending: bool = ((0 as i32)) != 0;
    msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    if (((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((8 as i32)) as u32))) as i32)) != 0)) {
        clear_sub_state = (((10 as i32)) as u32);
    }
    if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_sub_state(inst, (((16 as i32)) as u32))) as i32)) != 0)) {
        rc = msm_vidc_alloc_and_queue_input_internal_buffers(inst);
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_set_stage(((inst) as *mut core::ffi::c_void), (((43 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        rc = msm_vidc_set_pipe(((inst) as *mut core::ffi::c_void), (((152 as i32)) as u32));
        if (rc) != 0 {
            return rc;
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reset input port subscribe metadata\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_streamon_output\0".as_ptr()) as *const u8)) };
            }
        }
        rc = msm_vdec_subscribe_metadata(inst, (0 as u32));
        if (rc) != 0 {
            return rc;
        }
    }
    drain_pending = (((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((4 as i32)) as u32))) as i32)) != 0));
    if (((!(drain_pending))) && ((((is_state(inst, (((1 as i32)) as u32))) as i32)) != 0)) {
        if is_sub_state(inst, (((16 as i32)) as u32)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: resume input port\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_streamon_output\0".as_ptr()) as *const u8)) };
                }
            }
            rc = venus_hfi_session_resume(inst, (0 as u32), (((16777228 as i32)) as u32));
            if (rc) != 0 {
                return rc;
            }
            { let __old = clear_sub_state; let __nv = (__old | ((((16 as i32)) as u32))); clear_sub_state = __nv; __nv };
        }
    }
    if is_sub_state(inst, (((64 as i32)) as u32)) {
        { let __old = clear_sub_state; let __nv = (__old | ((((64 as i32)) as u32))); clear_sub_state = __nv; __nv };
    }
    rc = venus_hfi_start(inst, (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    if is_sub_state(inst, (((32 as i32)) as u32)) {
        rc = msm_vidc_change_sub_state(inst, (((32 as i32)) as u32), (0 as u32), ((b"msm_vidc_process_streamon_output\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
    }
    rc = msm_vidc_state_change_streamon(inst, (((1 as i32)) as u32));
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vidc_change_sub_state(inst, clear_sub_state, set_sub_state, ((b"msm_vidc_process_streamon_output\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_stop_done(mut inst: *mut msm_vidc_inst, mut signal_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set_sub_state: u32 = (0 as u32);
    if ((signal_type) == ((0 as u32))) {
        set_sub_state = (((16 as i32)) as u32);
        if (((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((!(is_sub_state(inst, (((8 as i32)) as u32)))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: drc last flag pkt not received\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_stop_done\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vidc_process_stop_done\0".as_ptr()) as *const u8));
        }
        if (((((((is_decode_session(inst)) as i32)) != 0) && ((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0))) && ((!(is_sub_state(inst, (((4 as i32)) as u32)))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: drain last flag pkt not received\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_stop_done\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vidc_process_stop_done\0".as_ptr()) as *const u8));
        }
    } else {
        if ((signal_type) == ((((1 as i32)) as u32))) {
            set_sub_state = (((32 as i32)) as u32);
        }
    }
    rc = msm_vidc_change_sub_state(inst, (0 as u32), set_sub_state, ((b"msm_vidc_process_stop_done\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    signal_session_msg_receipt(inst, signal_type);
    return rc;
}

// source line 1288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_drain_done(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_sub_state(inst, (((1 as i32)) as u32)) {
        rc = msm_vidc_change_sub_state(inst, (0 as u32), (((16 as i32)) as u32), ((b"msm_vidc_process_drain_done\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            return rc;
        }
    } else {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected drain done\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_drain_done\0".as_ptr()) as *const u8)) };
            }
        }
    }
    return rc;
}

// source line 1303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_drain_last_flag(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut event: v4l2_event = { let mut __init: v4l2_event = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    rc = msm_vidc_state_change_drain_last_flag(inst);
    if (rc) != 0 {
        return rc;
    }
    if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((177 as i32)) as isize))).value) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: last flag event not enabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_drain_last_flag\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    (event).r#type = (((2 as i32)) as u32);
    v4l2_event_queue_fh((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), (((((&raw mut (event))) as *mut v4l2_event)) as *const v4l2_event));
    return rc;
}

// source line 1323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_psc_last_flag(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut event: v4l2_event = { let mut __init: v4l2_event = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    rc = msm_vidc_state_change_psc_last_flag(inst);
    if (rc) != 0 {
        return rc;
    }
    if (!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((177 as i32)) as isize))).value) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: last flag event not enabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_process_psc_last_flag\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    (event).r#type = (((2 as i32)) as u32);
    v4l2_event_queue_fh((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), (((((&raw mut (event))) as *mut v4l2_event)) as *const v4l2_event));
    return rc;
}

// source line 1343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_state_change_input_psc(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set_sub_state: u32 = (0 as u32);
    if (((((is_state(inst, (((1 as i32)) as u32))) as i32)) != 0) || ((((is_state(inst, (0 as u32))) as i32)) != 0)) {
        set_sub_state = (((80 as i32)) as u32);
    } else {
        set_sub_state = (((18 as i32)) as u32);
    }
    rc = msm_vidc_change_sub_state(inst, (0 as u32), set_sub_state, ((b"msm_vidc_state_change_input_psc\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_state_change_drain_last_flag(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set_sub_state: u32 = (0 as u32);
    set_sub_state = (((36 as i32)) as u32);
    rc = msm_vidc_change_sub_state(inst, (0 as u32), set_sub_state, ((b"msm_vidc_state_change_drain_last_flag\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1379
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_state_change_psc_last_flag(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut set_sub_state: u32 = (0 as u32);
    set_sub_state = (((40 as i32)) as u32);
    rc = msm_vidc_change_sub_state(inst, (0 as u32), set_sub_state, ((b"msm_vidc_state_change_psc_last_flag\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 1392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_fence_fd(mut inst: *mut msm_vidc_inst, mut fence_fd: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut dummy_fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut found: bool = false;
    '__lbl_exit: {
        rc = (0 as i32);
        found = ((0 as i32)) != 0;
        (*(fence_fd)) = ((1 as i32)).wrapping_neg();
        core = (((*(inst)).core) as *mut msm_vidc_core);
        {
            { { let __v: *mut msm_vidc_fence = { {
}
((((((((*((((&raw mut (*(inst)).fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_fence = dummy_fence; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(dummy_fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(fence)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(fence)).fence_id) == (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((97 as i32)) as isize))).value) as u64))) {
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(found)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: could not find matching fence for fence id: %lld\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_fence_fd\0".as_ptr()) as *const u8), ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((97 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
        if (((*(fence)).fd) == (((1 as i32)).wrapping_neg())) {
            rc = (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_create_fd).is_some())) { (((*((*(core)).fence_ops)).fence_create_fd).unwrap_unchecked())(inst, fence) } else { (0 as i32) });
            if (rc) != 0 {
                break '__lbl_exit;
            }
        }
        (*(fence_fd)) = (*(fence)).fd;
    } // label: exit
    return rc;
    0 as i32
}

// source line 1428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_control(mut inst: *mut msm_vidc_inst, mut ctrl: *mut v4l2_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cap_id: u32 = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
    if (!(is_valid_cap_id(cap_id))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: could not find cap_id for ctrl %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).name) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((cap_id) as i128) {
        78 => '__kf_sw_1: {
            (*(ctrl)).val = (((((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count))) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: g_min: output buffers %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        77 => '__kf_sw_1: {
            (*(ctrl)).val = (((((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count))) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: g_min: input buffers %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        168 => '__kf_sw_1: {
            (*(ctrl)).val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((168 as i32)) as isize))).value) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: film grain present: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        98 => '__kf_sw_1: {
            rc = msm_vidc_get_fence_fd(inst, (((&raw mut (*(ctrl)).val)) as *mut i32));
            if (!((rc) != 0)) {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence fd: %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        154 => '__kf_sw_1: {
            (*(ctrl)).val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((154 as i32)) as isize))).value) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: max num reorder frames: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        155 => '__kf_sw_1: {
            (*(ctrl)).val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((155 as i32)) as isize))).value) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: coded frames: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        138 => '__kf_sw_1: {
            (*(ctrl)).val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((138 as i32)) as isize))).value) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: level: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        139 => '__kf_sw_1: {
            (*(ctrl)).val = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((139 as i32)) as isize))).value) as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: hevc_tier: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_control\0".as_ptr()) as *const u8), (*(ctrl)).val) };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: invalid ctrl %s id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(ctrl)).name, (*(ctrl)).id) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 1488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_mbs_per_frame(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut height: i32 = (0 as i32);
    let mut width: i32 = (0 as i32);
    let mut inp_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    if is_decode_session(inst) {
        inp_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        width = (({ let mut __UNIQUE_ID_x__724: u32 = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).width)) as *const u32);
let mut __UNIQUE_ID_y__725: u32 = ((*(inst)).crop).width;
{
    {
    }
}
(if ((__UNIQUE_ID_x__724) > (__UNIQUE_ID_y__725)) { __UNIQUE_ID_x__724 } else { __UNIQUE_ID_y__725 }) }) as i32);
        height = (({ let mut __UNIQUE_ID_x__727: u32 = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).height)) as *const u32);
let mut __UNIQUE_ID_y__728: u32 = ((*(inst)).crop).height;
{
    {
    }
}
(if ((__UNIQUE_ID_x__727) > (__UNIQUE_ID_y__728)) { __UNIQUE_ID_x__727 } else { __UNIQUE_ID_y__728 }) }) as i32);
    } else {
        if is_encode_session(inst) {
            width = ((((*(inst)).crop).width) as i32);
            height = ((((*(inst)).crop).height) as i32);
        }
    }
    return (({ let __a: i32 = ((((height).wrapping_add((15 as i32)))) & ((!((15 as i32))))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: i32 = ((((width).wrapping_add((15 as i32)))) & ((!((15 as i32))))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }));
}

// source line 1505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_fps(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut fps: i32 = 0 as i32;
    let mut frame_rate: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    frame_rate = ((msm_vidc_get_frame_rate(inst)) as u32);
    operating_rate = ((msm_vidc_get_operating_rate(inst)) as u32);
    if ((operating_rate) > (frame_rate)) {
        fps = (((if (operating_rate) != 0 { operating_rate } else { (((1 as i32)) as u32) })) as i32);
    } else {
        fps = ((frame_rate) as i32);
    }
    return fps;
}

// source line 1521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_num_buffers(mut inst: *mut msm_vidc_inst, mut r#type: u32, mut attr: u32) -> i32 {
    let mut count: i32 = (0 as i32);
    let mut vbuf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    if is_output_buffer(r#type) {
        buffers = (((&raw mut ((*(inst)).buffers).output)) as *mut msm_vidc_buffers);
    } else {
        if is_input_buffer(r#type) {
            buffers = (((&raw mut ((*(inst)).buffers).input)) as *mut msm_vidc_buffers);
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_num_buffers\0".as_ptr()) as *const u8), r#type) };
                }
            }
            return count;
        }
    }
    {
        vbuf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(vbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; vbuf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(vbuf)).r#type) != (r#type)) {
                continue '__kf_loop_1;
            }
            if (!(((((*(vbuf)).attr) & (attr))) != 0)) {
                continue '__kf_loop_1;
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    return count;
}

// source line 1549
#[unsafe(no_mangle)]
pub unsafe extern "C" fn vb2_buffer_to_driver(mut vb2: *mut vb2_buffer, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut vbuf: *mut vb2_v4l2_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_v4l2_buffer);
    if (((!(!(vb2).is_null()))) || ((!(!(buf).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"vb2_buffer_to_driver\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    vbuf = { {
}
(((((((vb2) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_v4l2_buffer) };
    (*(buf)).fd = (((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).m).fd;
    (*(buf)).data_offset = ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset;
    (*(buf)).data_size = ((((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused).wrapping_sub(((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset));
    (*(buf)).buffer_size = ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).length;
    (*(buf)).timestamp = (*(vb2)).timestamp;
    (*(buf)).flags = (*(vbuf)).flags;
    (*(buf)).attr = (0 as u32);
    (*(buf)).fence_id = (0 as u64);
    return rc;
}

// source line 1573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_process_readonly_buffers(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(is_decode_session(inst)))) || ((!(is_output_buffer((*(buf)).r#type))))) {
        return (0 as i32);
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ro_buf)).device_addr) != ((*(buf)).device_addr)) {
                continue '__kf_loop_1;
            }
            if ((((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0) && ((!(((((*(ro_buf)).attr) & ((((4 as i32)) as u32)))) != 0)))) {
                { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(ro_buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                break '__kf_loop_1;
            }
        }
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if ((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0 {
                continue '__kf_loop_2;
            }
            print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"ro buf removed\0".as_ptr()) as *const u8), inst, ro_buf);
            if ((!((*(ro_buf)).sg_table).is_null()) && (!((*(ro_buf)).attach).is_null())) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(ro_buf)).attach, (*(ro_buf)).sg_table) } else { (0 as i32) });
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (((*(ro_buf)).dmabuf) as *mut dma_buf), (*(ro_buf)).attach) } else { (0 as i32) });
                (*(ro_buf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                (*(ro_buf)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            }
            if (msm_vidc_buffer::__bf_get_dbuf_get(((ro_buf) as *const msm_vidc_buffer))) != 0 {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(ro_buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
                (*(ro_buf)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                msm_vidc_buffer::__bf_set_dbuf_get(((ro_buf) as *mut msm_vidc_buffer), (0 as u32));
            }
            list_del_init((((&raw mut (*(ro_buf)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ro_buf) as *mut core::ffi::c_void));
        }
    }
    return rc;
}

// source line 1636
unsafe extern "C" fn msm_vidc_max_enc_mbps(mut core: *mut msm_vidc_core) -> u64 {
    return (({ let __kf_elvis = ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((19 as i32)) as isize))).value; if (__kf_elvis) != 0 { __kf_elvis } else { ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value } }) as u64);
}

// source line 1648
unsafe extern "C" fn msm_vidc_auto_framerate_max(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    let mut declared: u64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) as u64);
    let mut max: u64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max) as u64);
    let mut mbpf: u32 = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    if (((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).flags) & ((((16 as i32)) as u32)))) != 0 {
        max = ((declared).wrapping_add({ let __a: u64 = declared; let __b: u64 = (((8 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    }
    if (mbpf) != 0 {
        max = { let mut __UNIQUE_ID_x__730: u64 = max;
let mut __UNIQUE_ID_y__731: u64 = ((div_u64(msm_vidc_max_enc_mbps(core), mbpf)) << (((16 as i32)) as u32));
(if ((__UNIQUE_ID_x__730) < (__UNIQUE_ID_y__731)) { __UNIQUE_ID_x__730 } else { __UNIQUE_ID_y__731 }) };
    }
    return (({ let mut __UNIQUE_ID_x__732: u64 = max;
let mut __UNIQUE_ID_y__733: u64 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max) as u64);
(if ((__UNIQUE_ID_x__732) < (__UNIQUE_ID_y__733)) { __UNIQUE_ID_x__732 } else { __UNIQUE_ID_y__733 }) }) as u32);
}

// source line 1664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_auto_framerate(mut inst: *mut msm_vidc_inst, mut timestamp: u64) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut prev: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut counter: u32 = 0 as u32;
    let mut prev_fr: u32 = 0 as u32;
    let mut curr_fr: u32 = 0 as u32;
    let mut max_fr: u32 = 0 as u32;
    let mut time_us: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut _tmp: u64 = 0 as u64;
    '__lbl_exit: {
        prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
        counter = (0 as u32);
        prev_fr = (0 as u32);
        curr_fr = (0 as u32);
        time_us = (0 as u64);
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        if (((((((!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((40 as i32)) as isize))).value) != 0))) || ((((is_image_session(inst)) as i32)) != 0))) || ((((msm_vidc_is_super_buffer(inst)) as i32)) != 0))) || ((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((37 as i32)) as isize))).value) != 0)))) {
            break '__lbl_exit;
        }
        rc = msm_vidc_update_timestamp_rate(inst, timestamp);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        max_fr = msm_vidc_auto_framerate_max(inst);
        {
            ts = { {
}
((((((((*((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; }
                if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if !(prev).is_null() {
                    time_us = ((((((*(ts)).sort).val).wrapping_sub(((*(prev)).sort).val))) as u64);
                    prev_fr = curr_fr;
                    curr_fr = (((if (time_us) != 0 { (({ let mut _tmp: u64 = time_us;
div64_u64((((((1000000 as i64)) as u64)).wrapping_add({ let __a: u64 = _tmp; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })), _tmp) }) << (((16 as i32)) as u32)) } else { (((*(inst)).auto_framerate) as u64) })) as u32);
                    if ((curr_fr) > (max_fr)) {
                        curr_fr = max_fr;
                    }
                    if ((((curr_fr) as i64)) < (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).min)) {
                        curr_fr = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).min) as u32);
                    }
                }
                prev = ts;
                { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old };
            }
        }
        if ((counter) < ((((3 as i32)) as u32))) {
            break '__lbl_exit;
        }
        if ((((curr_fr) == (prev_fr))) && (((curr_fr) != ((*(inst)).auto_framerate)))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: updated fps:  %u -> %u\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_auto_framerate\0".as_ptr()) as *const u8), (((*(inst)).auto_framerate) >> (((16 as i32)) as u32)), ((curr_fr) >> (((16 as i32)) as u32))) };
                }
            }
            rc = venus_hfi_session_property(inst, (((50331916 as i32)) as u32), (0 as u32), (((1 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (curr_fr))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            if (rc) != 0 {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set auto frame rate failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_set_auto_framerate\0".as_ptr()) as *const u8)) };
                    }
                }
                break '__lbl_exit;
            }
            (*(inst)).auto_framerate = curr_fr;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 1724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_input_rate(mut inst: *mut msm_vidc_inst, mut time_us: u64) -> i32 {
    let mut input_timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut prev_timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut counter: u64 = (0 as u64);
    let mut input_timer_sum_us: u64 = (0 as u64);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    input_timer = ((msm_vidc_pool_alloc(inst, (((5 as i32)) as u32))) as *mut msm_vidc_input_timer);
    if (!(!(input_timer).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(input_timer)).time_us = time_us;
    INIT_LIST_HEAD((((&raw mut (*(input_timer)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(input_timer)).list)) as *mut list_head), (((&raw mut (*(inst)).input_timer_list)) as *mut list_head));
    {
        input_timer = { {
}
((((((((*((((&raw mut (*(inst)).input_timer_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_input_timer = { {
}
(((((((((*(input_timer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; input_timer = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(input_timer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).input_timer_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if !(prev_timer).is_null() {
                { let __old = input_timer_sum_us; let __nv = __old.wrapping_add((((*(input_timer)).time_us).wrapping_sub((*(prev_timer)).time_us))); input_timer_sum_us = __nv; __nv };
                { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old };
            }
            prev_timer = input_timer;
        }
    }
    if (((input_timer_sum_us) != 0) && (((counter) >= ((((30 as i32)) as u64))))) {
        ((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((86 as i32)) as isize))).value = (((((({ let mut _tmp: u64 = input_timer_sum_us;
div64_u64(((((counter).wrapping_mul((((1000000 as i32)) as u64)))).wrapping_add({ let __a: u64 = _tmp; let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })), _tmp) }) << (((16 as i32)) as u32))) as i32)) as i64);
    }
    if ((counter) >= ((((30 as i32)) as u64))) {
        input_timer = { {
}
((((((((*((((&raw mut (*(inst)).input_timer_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) };
        list_del_init((((&raw mut (*(input_timer)).list)) as *mut list_head));
        msm_vidc_pool_free(inst, ((input_timer) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 1765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_flush_input_timer(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut input_timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut dummy_timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: flush input_timer list\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_flush_input_timer\0".as_ptr()) as *const u8)) };
        }
    }
    {
        { { let __v: *mut msm_vidc_input_timer = { {
}
((((((((*((((&raw mut (*(inst)).input_timer_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; input_timer = __v; __v }; { let __v: *mut msm_vidc_input_timer = { {
}
(((((((((*(input_timer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; dummy_timer = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_input_timer = dummy_timer; input_timer = __v; __v }; { let __v: *mut msm_vidc_input_timer = { {
}
(((((((((*(dummy_timer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; dummy_timer = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(input_timer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).input_timer_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(input_timer)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((input_timer) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 1780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_input_rate(mut inst: *mut msm_vidc_inst) -> i32 {
    return ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((86 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as i32);
}

// source line 1785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_timestamp_rate(mut inst: *mut msm_vidc_inst) -> i32 {
    return ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((87 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as i32);
}

// source line 1790
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_frame_rate(mut inst: *mut msm_vidc_inst) -> i32 {
    return ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as i32);
}

// source line 1795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_operating_rate(mut inst: *mut msm_vidc_inst) -> i32 {
    return ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as i32);
}

// source line 1800
unsafe extern "C" fn msm_vidc_insert_sort(mut head: *mut list_head, mut entry: *mut msm_vidc_sort) -> i32 {
    let mut first: *mut msm_vidc_sort = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_sort);
    let mut node: *mut msm_vidc_sort = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_sort);
    let mut prev: *mut msm_vidc_sort = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_sort);
    let mut is_inserted: bool = ((0 as i32)) != 0;
    if (((!(!(head).is_null()))) || ((!(!(entry).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_insert_sort\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (list_empty(((head) as *const list_head))) != 0 {
        list_add((((&raw mut (*(entry)).list)) as *mut list_head), head);
        return (0 as i32);
    }
    first = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_sort) };
    if (((*(entry)).val) < ((*(first)).val)) {
        list_add((((&raw mut (*(entry)).list)) as *mut list_head), head);
        return (0 as i32);
    }
    {
        node = { {
}
((((((((*(head)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_sort) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_sort = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_sort) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), ((head) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((!(prev).is_null()) && ((((*(entry)).val) >= ((*(prev)).val))))) && ((((*(entry)).val) <= ((*(node)).val)))) {
                list_add((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (*(prev)).list)) as *mut list_head));
                is_inserted = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
            prev = node;
        }
    }
    if (((!(is_inserted))) && (!(prev).is_null())) {
        list_add((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (*(prev)).list)) as *mut list_head));
    }
    return (0 as i32);
}

// source line 1839
unsafe extern "C" fn msm_vidc_get_least_rank_ts(mut inst: *mut msm_vidc_inst) -> *mut msm_vidc_timestamp {
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut r#final: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut least_rank: u64 = (((((2147483647 as u32)) as i32)) as u64);
    {
        ts = { {
}
((((((((*((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(ts)).rank) < (least_rank)) {
                least_rank = (*(ts)).rank;
                r#final = ts;
            }
        }
    }
    return r#final;
}

// source line 1854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_flush_ts(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut temp: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((*((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_timestamp = temp; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(temp)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: flushing ts: val %llu, rank %llu\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_flush_ts\0".as_ptr()) as *const u8), ((*(ts)).sort).val, (*(ts)).rank) };
                }
            }
            list_del((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
        }
    }
    ((*(inst)).timestamps).count = (0 as u32);
    ((*(inst)).timestamps).rank = (0 as u64);
    return (0 as i32);
}

// source line 1873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_timestamp_rate(mut inst: *mut msm_vidc_inst, mut timestamp: u64) -> i32 {
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut prev: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = (0 as i32);
    let mut window_size: u32 = (0 as u32);
    let mut timestamp_rate: u32 = (0 as u32);
    let mut ts_ms: u64 = (0 as u64);
    let mut counter: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    ts = ((msm_vidc_pool_alloc(inst, (((2 as i32)) as u32))) as *mut msm_vidc_timestamp);
    if (!(!(ts).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ts alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_timestamp_rate\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
    ((*(ts)).sort).val = ((timestamp) as i64);
    (*(ts)).rank = { let __lp = ((&raw mut ((*(inst)).timestamps).rank)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    rc = msm_vidc_insert_sort((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head), (((&raw mut (*(ts)).sort)) as *mut msm_vidc_sort));
    if (rc) != 0 {
        return rc;
    }
    { let __lp = ((&raw mut ((*(inst)).timestamps).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if is_encode_session(inst) {
        window_size = (((3 as i32)) as u32);
    } else {
        window_size = (((10 as i32)) as u32);
    }
    if ((((*(inst)).timestamps).count) > (window_size)) {
        ts = msm_vidc_get_least_rank_ts(inst);
        if (!(!(ts).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: least rank ts is NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_timestamp_rate\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*(inst)).timestamps).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        list_del((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
        msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
    }
    {
        ts = { {
}
((((((((*((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if !(prev).is_null() {
                if ((((*(ts)).sort).val) == (((*(prev)).sort).val)) {
                    continue '__kf_loop_1;
                }
                { let __old = ts_ms; let __nv = __old.wrapping_add(div_u64(((((((*(ts)).sort).val).wrapping_sub(((*(prev)).sort).val))) as u64), (((1000000 as i32)) as u32))); ts_ms = __nv; __nv };
                { let __old = counter; let __nv = (__old).wrapping_add(1); counter = __nv; __old };
            }
            prev = ts;
        }
    }
    if (ts_ms) != 0 {
        timestamp_rate = ((div_u64(((((counter) as u64)).wrapping_mul((((1000 as i32)) as u64))), ((ts_ms) as u32))) as u32);
    }
    msm_vidc_update_cap_value(inst, (((87 as i32)) as u32), ((((timestamp_rate) << (((16 as i32)) as u32))) as i64), ((b"msm_vidc_update_timestamp_rate\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ts_reorder_insert_timestamp(mut inst: *mut msm_vidc_inst, mut timestamp: u64) -> i32 {
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = (0 as i32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    ts = ((msm_vidc_pool_alloc(inst, (((2 as i32)) as u32))) as *mut msm_vidc_timestamp);
    if (!(!(ts).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ts alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ts_reorder_insert_timestamp\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
    ((*(ts)).sort).val = ((timestamp) as i64);
    rc = msm_vidc_insert_sort((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head), (((&raw mut (*(ts)).sort)) as *mut msm_vidc_sort));
    if (rc) != 0 {
        return rc;
    }
    { let __lp = ((&raw mut ((*(inst)).ts_reorder).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
}

// source line 1960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ts_reorder_remove_timestamp(mut inst: *mut msm_vidc_inst, mut timestamp: u64) -> i32 {
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut temp: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((*((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_timestamp = temp; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(temp)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((*(ts)).sort).val) as u64)) == (timestamp)) {
                list_del_init((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
                { let __lp = ((&raw mut ((*(inst)).ts_reorder).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 1980
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ts_reorder_get_first_timestamp(mut inst: *mut msm_vidc_inst, mut timestamp: *mut u64) -> i32 {
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (list_empty((((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head)) as *const list_head))) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: list empty. ts %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ts_reorder_get_first_timestamp\0".as_ptr()) as *const u8), (*(timestamp))) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ts = { {
}
((((((((*((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) };
    list_del_init((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
    (*(timestamp)) = ((((*(ts)).sort).val) as u64);
    { let __lp = ((&raw mut ((*(inst)).ts_reorder).count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ts_reorder_flush(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut temp: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((*((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_timestamp = temp; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(temp)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: flushing ts: val %lld\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_ts_reorder_flush\0".as_ptr()) as *const u8), ((*(ts)).sort).val) };
                }
            }
            list_del((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
        }
    }
    ((*(inst)).ts_reorder).count = (0 as u32);
    return (0 as i32);
}

// source line 2025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_driver_buf(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> *mut msm_vidc_buffer {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    buf = msm_vidc_fetch_buffer(inst, vb2);
    if (!(!(buf).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to fetch buffer\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_driver_buf\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    rc = vb2_buffer_to_driver(vb2, buf);
    if (rc) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
        if (!((msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) != 0)) {
            (*(buf)).dmabuf = (((if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_get).is_some())) { (((*((*(core)).mem_ops)).dma_buf_get).unwrap_unchecked())(inst, (*(buf)).fd) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf) })) as *mut core::ffi::c_void);
            if (!(!((*(buf)).dmabuf).is_null())) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
            }
            msm_vidc_buffer::__bf_set_dbuf_get(((buf) as *mut msm_vidc_buffer), (((1 as i32)) as u32));
        }
    }
    return buf;
}

// source line 2060
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allocate_buffers(mut inst: *mut msm_vidc_inst, mut buf_type: u32, mut num_buffers: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut idx: i32 = (0 as i32);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    buffers = msm_vidc_get_buffers(inst, buf_type, ((b"msm_vidc_allocate_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < (num_buffers))) { break '__kf_loop_1; }
            buf = ((msm_vidc_pool_alloc(inst, (0 as u32))) as *mut msm_vidc_buffer);
            if (!(!(buf).is_null())) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allocate_buffers\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            INIT_LIST_HEAD((((&raw mut (*(buf)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(buf)).list)) as *mut list_head), (((&raw mut (*(buffers)).list)) as *mut list_head));
            (*(buf)).r#type = buf_type;
            (*(buf)).index = ((idx) as u32);
            (*(buf)).region = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).buffer_region).is_some())) { (((*((*(core)).mem_ops)).buffer_region).unwrap_unchecked())(inst, buf_type) } else { (0 as u32) });
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocated %d buffers for type %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allocate_buffers\0".as_ptr()) as *const u8), num_buffers, buf_name(buf_type)) };
        }
    }
    return rc;
}

// source line 2093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_free_buffers(mut inst: *mut msm_vidc_inst, mut buf_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buf_count: i32 = (0 as i32);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    buffers = msm_vidc_get_buffers(inst, buf_type, ((b"msm_vidc_free_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = buf_count; let __nv = (__old).wrapping_add(1); buf_count = __nv; __old };
            print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"free buffer\0".as_ptr()) as *const u8), inst, buf);
            list_del_init((((&raw mut (*(buf)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: freed %d buffers for type %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_free_buffers\0".as_ptr()) as *const u8), buf_count, buf_name(buf_type)) };
        }
    }
    return rc;
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_fetch_buffer(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> *mut msm_vidc_buffer {
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf_type: u32 = 0 as u32;
    let mut found: bool = ((0 as i32)) != 0;
    buf_type = v4l2_type_to_driver((*(vb2)).r#type, ((b"msm_vidc_fetch_buffer\0".as_ptr()) as *const u8));
    if (!((buf_type) != 0)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    buffers = msm_vidc_get_buffers(inst, buf_type, ((b"msm_vidc_fetch_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(buf)).index) == ((*(vb2)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: buffer not found for index %d for vb2 buffer type %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fetch_buffer\0".as_ptr()) as *const u8), (*(vb2)).index, v4l2_type_name((*(vb2)).r#type)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    return buf;
}

// source line 2152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_meta_buffer(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> *mut msm_vidc_buffer {
    let mut mbuf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut found: bool = ((0 as i32)) != 0;
    if is_input_buffer((*(buf)).r#type) {
        buffers = (((&raw mut ((*(inst)).buffers).input_meta)) as *mut msm_vidc_buffers);
    } else {
        if is_output_buffer((*(buf)).r#type) {
            buffers = (((&raw mut ((*(inst)).buffers).output_meta)) as *mut msm_vidc_buffers);
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"get_meta_buffer\0".as_ptr()) as *const u8), (*(buf)).r#type) };
                }
            }
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
        }
    }
    {
        mbuf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(mbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; mbuf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(mbuf)).index) == ((*(buf)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    return mbuf;
}

// source line 2180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_is_super_buffer(mut inst: *mut msm_vidc_inst) -> bool {
    return (!((!((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((104 as i32)) as isize))).value) != 0))));
}

// source line 2185
unsafe extern "C" fn is_single_session(mut inst: *mut msm_vidc_inst) -> bool {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut count: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"is_single_session\0".as_ptr()) as *const u8));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    core_unlock(core, ((b"is_single_session\0".as_ptr()) as *const u8));
    return ((count) == ((((1 as i32)) as u32)));
}

// source line 2200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_command(mut inst: *mut msm_vidc_inst, mut cmd: u32, mut port: u32, mut payload_type: u32, mut payload: *mut core::ffi::c_void, mut payload_size: u32, mut func: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_session_command(inst, cmd, (((3 as i32)) as u32), get_hfi_port(inst, port), (*(inst)).session_id, payload_type, payload, payload_size, func);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 2222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_dcvs(mut inst: *mut msm_vidc_inst) {
    let mut allow: bool = false;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut fps: u32 = 0 as u32;
    '__lbl_exit: {
        allow = ((0 as i32)) != 0;
        core = (((*(inst)).core) as *mut msm_vidc_core);
        allow = (!((msm_vidc_clock_voting) != 0));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: core_clock_voting is set\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((33 as i32)) as isize))).value) != 0;
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: core doesn't support dcvs\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(((*(inst)).decode_batch).enable));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: decode_batching enabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(msm_vidc_is_super_buffer(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: encode_batching(super_buffer) enabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_thumbnail_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: thumbnail session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_critical_priority_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: critical priority session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_image_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: image session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_lowlatency_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: lowlatency session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        fps = ((msm_vidc_get_fps(inst)) as u32);
        if (((((is_decode_session(inst)) as i32)) != 0) && (((((fps) as i64)) >= (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max)))) {
            allow = ((0 as i32)) != 0;
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported fps %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8), fps) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((10 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: dcvs: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_dcvs\0".as_ptr()) as *const u8), (if (((allow) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) })) };
        }
    }
    ((*(inst)).power).dcvs_flags = (0 as u32);
    ((*(inst)).power).dcvs_mode = allow;
}

// source line 2293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_decode_batch(mut inst: *mut msm_vidc_inst) -> bool {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut allow: bool = false;
    let mut value: u32 = 0 as u32;
    '__lbl_exit: {
        allow = ((0 as i32)) != 0;
        value = (0 as u32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
        allow = ((*(inst)).decode_batch).enable;
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: batching already disabled\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((34 as i32)) as isize))).value) != 0;
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: core doesn't support batching\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = is_single_session(inst);
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: multiple sessions running\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = is_decode_session(inst);
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not a decoder session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_thumbnail_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: thumbnail session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_image_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: image session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = is_realtime_session(inst);
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: non-realtime session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!(is_lowlatency_session(inst)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: lowlatency session\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        value = ((msm_vidc_get_fps(inst)) as u32);
        allow = ((((value) as i64)) < (((*(cap).wrapping_offset(((81 as i32)) as isize))).value));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported fps %u, max %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8), value, ((*(cap).wrapping_offset(((81 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
        value = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
        allow = ((((value) as i64)) < (((*(cap).wrapping_offset(((80 as i32)) as isize))).value));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported mbpf %u, max %llu\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8), value, ((*(cap).wrapping_offset(((80 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((10 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: batching: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_decode_batch\0".as_ptr()) as *const u8), (if (((allow) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) })) };
        }
    }
    return allow;
    false
}

// source line 2373
unsafe extern "C" fn msm_vidc_update_input_cr(mut inst: *mut msm_vidc_inst, mut idx: u32, mut cr: u32) {
    let mut temp: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut next: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut found: bool = ((0 as i32)) != 0;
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
            if (((*(temp)).index) == (idx)) {
                (*(temp)).input_cr = cr;
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
        temp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((24u64));
    {
    }
} else {
    _res = vzalloc_noprof((24u64));
}
_res } }) as *mut msm_vidc_input_cr_data);
        if (!(!(temp).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_input_cr\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        (*(temp)).index = idx;
        (*(temp)).input_cr = cr;
        list_add_tail((((&raw mut (*(temp)).list)) as *mut list_head), (((&raw mut (*(inst)).enc_input_crs)) as *mut list_head));
    }
}

// source line 2398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_stats(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer, mut etype: u32) {
    if (((((((is_decode_session(inst)) as i32)) != 0) && (((etype) == ((0 as u32)))))) || ((((((is_encode_session(inst)) as i32)) != 0) && (((etype) == ((((3 as i32)) as u32))))))) {
        { let __lp = ((&raw mut ((*(inst)).stats).data_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(buf)).data_size) as u64)); *__lp = __nv; __nv };
    }
    msm_vidc_debugfs_update(inst, etype);
}

// source line 2408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_stats(mut inst: *mut msm_vidc_inst) {
    let mut frame_rate: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    let mut achieved_fps: u32 = 0 as u32;
    let mut priority: u32 = 0 as u32;
    let mut etb: u32 = 0 as u32;
    let mut ebd: u32 = 0 as u32;
    let mut ftb: u32 = 0 as u32;
    let mut fbd: u32 = 0 as u32;
    let mut dt_ms: u32 = 0 as u32;
    let mut bitrate_kbps: u64 = (0 as u64);
    let mut time_ms: u64 = { let __a: u64 = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    etb = ((((((*(inst)).debug_count).etb).wrapping_sub((((*(inst)).stats).count).etb))) as u32);
    ebd = ((((((*(inst)).debug_count).ebd).wrapping_sub((((*(inst)).stats).count).ebd))) as u32);
    ftb = ((((((*(inst)).debug_count).ftb).wrapping_sub((((*(inst)).stats).count).ftb))) as u32);
    fbd = ((((((*(inst)).debug_count).fbd).wrapping_sub((((*(inst)).stats).count).fbd))) as u32);
    frame_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
    operating_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
    priority = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((164 as i32)) as isize))).value) as u32);
    dt_ms = ((((time_ms).wrapping_sub(((*(inst)).stats).time_ms))) as u32);
    achieved_fps = { let __a: u32 = ((fbd).wrapping_mul((((1000 as i32)) as u32))); let __b: u32 = dt_ms; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    bitrate_kbps = { let __a: u64 = ((((((*(inst)).stats).data_size).wrapping_mul((((8 as i32)) as u64)))).wrapping_mul((((1000 as i32)) as u64))); let __b: u64 = ((((dt_ms).wrapping_mul((((1024 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((66 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: counts (etb,ebd,ftb,fbd): %u %u %u %u (total %llu %llu %llu %llu), achieved bitrate %lldKbps fps %u/s, frame rate %u, operating rate %u, priority %u, avg bw llcc %ukhz, avb bw ddr %ukhz, dt %ums\n\0".as_ptr()) as *const u8), ((b"stat\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), etb, ebd, ftb, fbd, ((*(inst)).debug_count).etb, ((*(inst)).debug_count).ebd, ((*(inst)).debug_count).ftb, ((*(inst)).debug_count).fbd, bitrate_kbps, achieved_fps, frame_rate, operating_rate, priority, ((*(inst)).stats).avg_bw_llcc, ((*(inst)).stats).avg_bw_ddr, dt_ms) };
        }
    }
    ((*(inst)).stats).count = (*(inst)).debug_count;
    ((*(inst)).stats).data_size = (0 as u64);
    ((*(inst)).stats).avg_bw_llcc = (0 as u32);
    ((*(inst)).stats).avg_bw_ddr = (0 as u32);
    ((*(inst)).stats).time_ms = time_ms;
}

// source line 2439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_memory_stats(mut inst: *mut msm_vidc_inst) {
    static mut buf_type_arr: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u32);
__init[1] = (((8 as i32)) as u32);
__init[2] = (((9 as i32)) as u32);
__init[3] = (((10 as i32)) as u32);
__init[4] = (((11 as i32)) as u32);
__init[5] = (((12 as i32)) as u32);
__init[6] = (((13 as i32)) as u32);
__init[7] = (((14 as i32)) as u32);
__init[8] = (((15 as i32)) as u32);
__init } };
    let mut count_arr: [u32; 9] = core::mem::zeroed::<[u32; 9]>();
    let mut size_arr: [u32; 9] = core::mem::zeroed::<[u32; 9]>();
    let mut size_kb_arr: [u32; 9] = core::mem::zeroed::<[u32; 9]>();
    let mut total_size: u64 = (0 as u64);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut cnt: i32 = 0 as i32;
    memset((((((&raw mut (count_arr))) as *mut [u32; 9])) as *mut core::ffi::c_void), (0 as i32), (36u64));
    memset((((((&raw mut (size_arr))) as *mut [u32; 9])) as *mut core::ffi::c_void), (0 as i32), (36u64));
    memset((((((&raw mut (size_kb_arr))) as *mut [u32; 9])) as *mut core::ffi::c_void), (0 as i32), (36u64));
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((cnt) < ((9 as i32)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset((cnt) as isize)), ((b"msm_vidc_print_memory_stats\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset((cnt) as isize)) = (*(buffers)).size;
            (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset((cnt) as isize)) = (*(buffers)).min_count;
            (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset((cnt) as isize)) = { let __a: u32 = (((*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset((cnt) as isize))).wrapping_mul((*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset((cnt) as isize)))); let __b: u32 = (((1024 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { let __old = total_size; let __nv = __old.wrapping_add((((((*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset((cnt) as isize))).wrapping_mul((*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset((cnt) as isize))))) as u64)); total_size = __nv; __nv };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((66 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) %s %u kb(%ux%d) total %llu kb\n\0".as_ptr()) as *const u8), ((b"stat\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)), buf_name((*((((&raw mut (buf_type_arr))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))), (*((((&raw mut (size_kb_arr))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)), (*((((&raw mut (size_arr))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)), (*((((&raw mut (count_arr))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)), { let __a: u64 = total_size; let __b: u64 = (((1024 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
        }
    }
}

// source line 2491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn schedule_stats_work(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"schedule_stats_work\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(is_stats_enabled())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: stats not enabled. Skip scheduling\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"schedule_stats_work\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (!(!((*(inst)).packet).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: skip scheduling stats_work\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
            }
        }
        return (0 as i32);
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    mod_delayed_work((*(inst)).workq, (((&raw mut (*(inst)).stats_work)) as *mut delayed_work), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((36 as i32)) as isize))).value) as u32)));
    return (0 as i32);
}

// source line 2521
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cancel_stats_work_sync(mut inst: *mut msm_vidc_inst) -> i32 {
    cancel_delayed_work_sync((((&raw mut (*(inst)).stats_work)) as *mut delayed_work));
    return (0 as i32);
}

// source line 2528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_stats_handler(mut work: *mut work_struct) {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    inst = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3528 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
    inst = get_inst_ref(g_core, inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_stats_handler\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    inst_lock(inst, ((b"msm_vidc_stats_handler\0".as_ptr()) as *const u8));
    msm_vidc_print_stats(inst);
    schedule_stats_work(inst);
    inst_unlock(inst, ((b"msm_vidc_stats_handler\0".as_ptr()) as *const u8));
    put_inst(inst);
}

// source line 2546
unsafe extern "C" fn msm_vidc_queue_buffer(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut meta: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut etype: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut cr: u32 = (0 as u32);
    if (((((is_encode_session(inst)) as i32)) != 0) && ((((is_input_buffer((*(buf)).r#type)) as i32)) != 0)) {
        cr = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((171 as i32)) as isize))).value) as u32);
        msm_vidc_update_input_cr(inst, (*(buf)).index, cr);
        msm_vidc_update_cap_value(inst, (((171 as i32)) as u32), (0 as i64), ((b"msm_vidc_queue_buffer\0".as_ptr()) as *const u8));
    }
    if (((((((is_decode_session(inst)) as i32)) != 0) && ((((is_input_buffer((*(buf)).r#type)) as i32)) != 0))) && ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((157 as i32)) as isize))).value) != 0)) {
        { let __lp = ((&raw mut (*(buf)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16777216 as i32)) as u32))); *__lp = __nv; __nv };
        msm_vidc_update_cap_value(inst, (((157 as i32)) as u32), (0 as i64), ((b"msm_vidc_queue_buffer\0".as_ptr()) as *const u8));
    }
    if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
        rc = msm_vidc_process_readonly_buffers(inst, buf);
        if (rc) != 0 {
            return rc;
        }
    }
    if (((((((is_encode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0))) && ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((181 as i32)) as isize))).value) != 0)) {
        (*(buf)).data_offset = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((181 as i32)) as isize))).value) as u32);
    }
    print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"qbuf\0".as_ptr()) as *const u8), inst, buf);
    meta = get_meta_buffer(inst, buf);
    if ((!(meta).is_null()) && (((((*(meta)).attr) & ((((1 as i32)) as u32)))) != 0)) {
        print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf\0".as_ptr()) as *const u8), inst, meta);
    } else {
        meta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    }
    if (((!(!(meta).is_null()))) && ((((is_meta_enabled(inst, (*(buf)).r#type)) as i32)) != 0)) {
        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"missing meta for\0".as_ptr()) as *const u8), inst, buf);
        return ((22 as i32)).wrapping_neg();
    }
    if (((((msm_vidc_is_super_buffer(inst)) as i32)) != 0) && ((((is_input_buffer((*(buf)).r#type)) as i32)) != 0)) {
        rc = venus_hfi_queue_super_buffer(inst, buf, meta);
    } else {
        rc = venus_hfi_queue_buffer(inst, buf, meta);
    }
    if (rc) != 0 {
        return rc;
    }
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(buf)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    if !(meta).is_null() {
        { let __lp = ((&raw mut (*(meta)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(meta)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((is_ts_reorder_allowed(inst)) as i32)) != 0) && ((((is_input_buffer((*(buf)).r#type)) as i32)) != 0)) {
        rc = msm_vidc_ts_reorder_insert_timestamp(inst, (*(buf)).timestamp);
        if (rc) != 0 {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: insert timestamp failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_queue_buffer\0".as_ptr()) as *const u8)) };
            }
        }
    }
    if is_input_buffer((*(buf)).r#type) {
        { let __lp = ((&raw mut ((*(inst)).power).buffer_counter)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if is_input_buffer((*(buf)).r#type) {
        etype = (0 as u32);
    } else {
        etype = (((2 as i32)) as u32);
    }
    msm_vidc_update_stats(inst, buf, etype);
    return (0 as i32);
}

// source line 2625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_alloc_and_queue_input_internal_buffers(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = msm_vdec_get_input_internal_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_release_input_internal_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_create_input_internal_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    rc = msm_vdec_queue_input_internal_buffers(inst);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 2648
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_queue_deferred_buffers(mut inst: *mut msm_vidc_inst, mut buf_type: u32) -> i32 {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut create_fence: bool = ((0 as i32)) != 0;
    let mut rc: i32 = (0 as i32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    buffers = msm_vidc_get_buffers(inst, buf_type, ((b"msm_vidc_queue_deferred_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    msm_vidc_scale_power(inst, ((1 as i32)) != 0);
    create_fence = (((((is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32))) as i32)) != 0) && ((((is_output_buffer(buf_type)) as i32)) != 0));
    {
        buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(buf)).attr) & ((((1 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if create_fence {
                fence = (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_create).is_some())) { (((*((*(core)).fence_ops)).fence_create).unwrap_unchecked())(inst) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence) });
                if (!(!(fence).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                (*(buf)).fence_id = (*(fence)).fence_id;
            }
            rc = msm_vidc_queue_buffer(inst, buf);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 2687
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_buf_queue(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut rc: i32 = (0 as i32);
    msm_vidc_scale_power(inst, is_input_buffer((*(buf)).r#type));
    rc = msm_vidc_queue_buffer(inst, buf);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 2700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_queue_buffer_single(mut inst: *mut msm_vidc_inst, mut vb2: *mut vb2_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_exit: {
        rc = (0 as i32);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
        fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
        core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        buf = msm_vidc_get_driver_buf(inst, vb2);
        if (!(!(buf).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (((((is_meta_rx_inp_enabled(inst, (((7 as i32)) as u32))) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
            fence = (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_create).is_some())) { (((*((*(core)).fence_ops)).fence_create).unwrap_unchecked())(inst) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence) });
            if (!(!(fence).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(buf)).fence_id = (*(fence)).fence_id;
        }
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((8 as i32)) as u32), ((buf) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: qbuf failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_queue_buffer_single\0".as_ptr()) as *const u8)) };
            }
        }
        if !(fence).is_null() {
            (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_destroy).is_some())) { { (((*((*(core)).fence_ops)).fence_destroy).unwrap_unchecked())(inst, (*(fence)).fence_id); } } else { { (0 as i32); } });
        }
    }
    return rc;
    0 as i32
}

// source line 2734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_destroy_internal_buffer(mut inst: *mut msm_vidc_inst, mut buffer: *mut msm_vidc_buffer) -> i32 {
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut mem_list: *mut msm_vidc_mem_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem_list);
    let mut mem: *mut msm_vidc_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem);
    let mut mem_dummy: *mut msm_vidc_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (!(is_internal_buffer((*(buffer)).r#type))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: %s is not internal\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_internal_buffer\0".as_ptr()) as *const u8), buf_name((*(buffer)).r#type)) };
            }
        }
        return (0 as i32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: destroy: type: %8s, size: %9u, device_addr %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_internal_buffer\0".as_ptr()) as *const u8), buf_name((*(buffer)).r#type), (*(buffer)).buffer_size, (*(buffer)).device_addr) };
        }
    }
    buffers = msm_vidc_get_buffers(inst, (*(buffer)).r#type, ((b"msm_vidc_destroy_internal_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mem_list = msm_vidc_get_mem_info(inst, (*(buffer)).r#type, ((b"msm_vidc_destroy_internal_buffer\0".as_ptr()) as *const u8));
    if (!(!(mem_list).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut msm_vidc_mem = { {
}
((((((((*((((&raw mut (*(mem_list)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_mem) }; mem = __v; __v }; { let __v: *mut msm_vidc_mem = { {
}
(((((((((*(mem)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_mem) }; mem_dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_mem = mem_dummy; mem = __v; __v }; { let __v: *mut msm_vidc_mem = { {
}
(((((((((*(mem_dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_mem) }; mem_dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(mem)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(mem_list)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(mem)).dmabuf) == ((((*(buffer)).dmabuf) as *mut dma_buf))) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_unmap_free).is_some())) { (((*((*(core)).mem_ops)).memory_unmap_free).unwrap_unchecked())(core, mem) } else { (0 as i32) });
                list_del((((&raw mut (*(mem)).list)) as *mut list_head));
                msm_vidc_pool_free(inst, ((mem) as *mut core::ffi::c_void));
                break '__kf_loop_1;
            }
        }
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (((*(buf)).dmabuf) == ((*(buffer)).dmabuf)) {
                list_del((((&raw mut (*(buf)).list)) as *mut list_head));
                msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
                break '__kf_loop_2;
            }
        }
    }
    return (0 as i32);
}

// source line 2781
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_internal_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut buf_size: u32 = 0 as u32;
    let mut buf_count: u32 = 0 as u32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    buf_size = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, buffer_type) } else { (0 as i32) })) as u32);
    buf_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, buffer_type) } else { (0 as i32) })) as u32);
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vidc_get_internal_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((is_split_mode_enabled(inst)) as i32)) != 0) && ((((is_sub_state(inst, (((64 as i32)) as u32))) as i32)) != 0)) {
        (*(buffers)).reuse = ((0 as i32)) != 0;
        (*(buffers)).size = buf_size;
        (*(buffers)).min_count = buf_count;
    } else {
        if (((((((buf_size) != 0) && (((buf_size) <= ((*(buffers)).size))))) && ((buf_count) != 0))) && (((buf_count) <= ((*(buffers)).min_count)))) {
            (*(buffers)).reuse = ((1 as i32)) != 0;
        } else {
            (*(buffers)).reuse = ((0 as i32)) != 0;
            (*(buffers)).size = buf_size;
            (*(buffers)).min_count = buf_count;
        }
    }
    return (0 as i32);
}

// source line 2824
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_create_internal_buffer(mut inst: *mut msm_vidc_inst, mut buffer_type: u32, mut index: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut mem_list: *mut msm_vidc_mem_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem_list);
    let mut buffer: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut mem: *mut msm_vidc_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_mem);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (!(is_internal_buffer(buffer_type))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s is not internal\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
            }
        }
        return (0 as i32);
    }
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    mem_list = msm_vidc_get_mem_info(inst, buffer_type, ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8));
    if (!(!(mem_list).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(buffers)).size) != 0)) {
        return (0 as i32);
    }
    buffer = ((msm_vidc_pool_alloc(inst, (0 as u32))) as *mut msm_vidc_buffer);
    if (!(!(buffer).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: buf alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(buffer)).list)) as *mut list_head));
    (*(buffer)).r#type = buffer_type;
    (*(buffer)).index = index;
    (*(buffer)).buffer_size = (*(buffers)).size;
    list_add_tail((((&raw mut (*(buffer)).list)) as *mut list_head), (((&raw mut (*(buffers)).list)) as *mut list_head));
    mem = ((msm_vidc_pool_alloc(inst, (((1 as i32)) as u32))) as *mut msm_vidc_mem);
    if (!(!(mem).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: mem poo alloc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8)) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(mem)).list)) as *mut list_head));
    (*(mem)).r#type = buffer_type;
    (*(mem)).region = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).buffer_region).is_some())) { (((*((*(core)).mem_ops)).buffer_region).unwrap_unchecked())(inst, buffer_type) } else { (0 as u32) });
    (*(mem)).size = (*(buffer)).buffer_size;
    msm_vidc_mem::__bf_set_secure(((mem) as *mut msm_vidc_mem), ((is_secure_region((*(mem)).region)) as u8));
    rc = (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).memory_alloc_map).is_some())) { (((*((*(core)).mem_ops)).memory_alloc_map).unwrap_unchecked())(core, mem) } else { (0 as i32) });
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: failed to alloc and map. %s: %s: size %8d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name((*(mem)).r#type), buf_region_name((*(mem)).region), (*(mem)).size) };
            }
        }
        inst_unlock(inst, ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8));
        msm_vidc_print_core_info(core);
        inst_lock(inst, ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8));
        if (((msm_vidc_enable_bugon) & ((((8 as i32)) as u32)))) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: force bugon for alloc and map failure\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8)) };
                }
            }
            {
                {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: bug on\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
                        }
                    }
                    {
                        {
                            __kabi_asm_msm_video_msm_vidc_driver_2();
                            {
                                {
                                }
                                core::hint::unreachable_unchecked();
                            }
                        }
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    list_add_tail((((&raw mut (*(mem)).list)) as *mut list_head), (((&raw mut (*(mem_list)).list)) as *mut list_head));
    (*(buffer)).dmabuf = (((*(mem)).dmabuf) as *mut core::ffi::c_void);
    (*(buffer)).device_addr = (*(mem)).device_addr;
    (*(buffer)).region = (*(mem)).region;
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: create: type: %8s, size: %9u, device_addr %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffer\0".as_ptr()) as *const u8), buf_name(buffer_type), (*(buffers)).size, (*(buffer)).device_addr) };
        }
    }
    return (0 as i32);
}

// source line 2902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_create_internal_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut i: i32 = 0 as i32;
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vidc_create_internal_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(buffers)).reuse {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reuse enabled for %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_internal_buffers\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
            }
        }
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(buffers)).min_count))) { break '__kf_loop_1; }
            rc = msm_vidc_create_internal_buffer(inst, buffer_type, ((i) as u32));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 2927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_queue_internal_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buffer: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    if (!(is_internal_buffer(buffer_type))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s is not internal\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_queue_internal_buffers\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
            }
        }
        return (0 as i32);
    }
    if (((((is_decode_session(inst)) as i32)) != 0) && (((buffer_type) == ((((9 as i32)) as u32))))) {
        rc = msm_vdec_set_num_comv(inst);
        if (rc) != 0 {
            return rc;
        }
    }
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vidc_queue_internal_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buffer = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buffer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buffer = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buffer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(buffer)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            if ((((*(buffer)).attr) & ((((8 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            rc = venus_hfi_queue_buffer(inst, buffer, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer));
            if (rc) != 0 {
                return rc;
            }
            { let __lp = ((&raw mut (*(buffer)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: queue: type: %8s, size: %9u, device_addr %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_queue_internal_buffers\0".as_ptr()) as *const u8), buf_name((*(buffer)).r#type), (*(buffer)).buffer_size, (*(buffer)).device_addr) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2973
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_alloc_and_queue_session_internal_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        if ((((buffer_type) != ((((8 as i32)) as u32)))) && (((buffer_type) != ((((13 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_alloc_and_queue_session_internal_buffers\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_vidc_get_internal_buffers(inst, buffer_type);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_create_internal_buffers(inst, buffer_type);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_queue_internal_buffers(inst, buffer_type);
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 3002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_release_internal_buffers(mut inst: *mut msm_vidc_inst, mut buffer_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buffer: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    if (!(is_internal_buffer(buffer_type))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s is not internal\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_release_internal_buffers\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
            }
        }
        return (0 as i32);
    }
    buffers = msm_vidc_get_buffers(inst, buffer_type, ((b"msm_vidc_release_internal_buffers\0".as_ptr()) as *const u8));
    if (!(!(buffers).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (*(buffers)).reuse {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: reuse enabled for %s buf\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_release_internal_buffers\0".as_ptr()) as *const u8), buf_name(buffer_type)) };
            }
        }
        return (0 as i32);
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buffer = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buffer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buffer = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buffer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(buffer)).attr) & ((((4 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            if (!(((((*(buffer)).attr) & ((((8 as i32)) as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            rc = venus_hfi_release_buffer(inst, buffer);
            if (rc) != 0 {
                return rc;
            }
            { let __lp = ((&raw mut (*(buffer)).attr)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: release: type: %8s, size: %9u, device_addr %#llx\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_release_internal_buffers\0".as_ptr()) as *const u8), buf_name((*(buffer)).r#type), (*(buffer)).buffer_size, (*(buffer)).device_addr) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 3044
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_vb2_buffer_done(mut inst: *mut msm_vidc_inst, mut buf: *mut msm_vidc_buffer) -> i32 {
    let mut r#type: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    let mut state: i32 = 0 as i32;
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    let mut vb2: *mut vb2_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_buffer);
    let mut vbuf: *mut vb2_v4l2_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_v4l2_buffer);
    let mut found: bool = false;
    r#type = ((v4l2_type_from_driver((*(buf)).r#type, ((b"msm_vidc_vb2_buffer_done\0".as_ptr()) as *const u8))) as i32);
    if (!((r#type) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    port = v4l2_type_to_driver_port(inst, ((r#type) as u32), ((b"msm_vidc_vb2_buffer_done\0".as_ptr()) as *const u8));
    if ((port) < ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q;
    if (!((vb2_queue::__bf_get_streaming(((q) as *const vb2_queue))) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: port %d is not streaming\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_buffer_done\0".as_ptr()) as *const u8), port) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    found = ((0 as i32)) != 0;
    {
        vb2 = { {
}
((((((((*((((&raw mut (*(q)).queued_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((552 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut vb2_buffer = { {
}
(((((((((*(vb2)).queued_entry).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((552 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_buffer) }; vb2 = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(vb2)).queued_entry)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).queued_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(vb2)).state) != ((((4 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            if (((*(vb2)).index) == ((*(buf)).index)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"vb2 not found for\0".as_ptr()) as *const u8), inst, buf);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*(buf)).flags) & ((((64 as i32)) as u32)))) != 0 {
        state = (6 as i32);
    } else {
        state = (5 as i32);
    }
    vbuf = { {
}
(((((((vb2) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_v4l2_buffer) };
    (*(vbuf)).flags = (*(buf)).flags;
    (*(vb2)).timestamp = (*(buf)).timestamp;
    ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset = (*(buf)).data_offset;
    ((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).bytesused = (((*(buf)).data_size).wrapping_add(((*((((&raw mut (*(vb2)).planes)) as *mut vb2_plane)).wrapping_offset(((0 as i32)) as isize))).data_offset));
    vb2_buffer_done(vb2, ((state) as u32));
    return (0 as i32);
}

// source line 3100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_v4l2_fh_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut index: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if !(((*(inst)).fh).vdev).is_null() {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: already inited\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_fh_init\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_decode_session(inst) {
        index = (0 as i32);
    } else {
        if is_encode_session(inst) {
            index = (1 as i32);
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    v4l2_fh_init((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), (((&raw mut ((*((((&raw mut (*(core)).vdev)) as *mut msm_video_device)).wrapping_offset((index) as isize))).vdev)) as *mut video_device));
    ((*(inst)).fh).ctrl_handler = (((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler);
    return rc;
}

// source line 3127
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_v4l2_fh_deinit(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(((*(inst)).fh).vdev).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: already not inited\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_v4l2_fh_deinit\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if !((*(inst)).filp).is_null() {
        v4l2_fh_del((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), (*(inst)).filp);
        (*(inst)).filp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    }
    ((*(inst)).fh).ctrl_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_ctrl_handler);
    v4l2_fh_exit((((&raw mut (*(inst)).fh)) as *mut v4l2_fh));
    return rc;
}

// source line 3147
unsafe extern "C" fn vb2q_init(mut inst: *mut msm_vidc_inst, mut q: *mut vb2_queue, mut r#type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    (*(q)).r#type = r#type;
    (*(q)).io_modes = (((17 as i32)) as u32);
    (*(q)).timestamp_flags = (((16384 as i32)) as u32);
    (*(q)).ops = (((*(core)).vb2_ops) as *const vb2_ops);
    (*(q)).mem_ops = (((*(core)).vb2_mem_ops) as *const vb2_mem_ops);
    (*(q)).drv_priv = ((inst) as *mut core::ffi::c_void);
    vb2_queue::__bf_set_copy_timestamp(((q) as *mut vb2_queue), (((1 as i32)) as u32));
    if (!(!((*(q)).lock).is_null())) {
        (*(q)).lock = (((&raw mut (*(inst)).ctx_q_lock)) as *mut mutex);
    }
    rc = vb2_queue_init(q);
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_queue_init failed for type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"vb2q_init\0".as_ptr()) as *const u8), r#type) };
        }
    }
    return rc;
}

// source line 3171
unsafe extern "C" fn m2m_queue_init(mut r#priv: *mut core::ffi::c_void, mut src_vq: *mut vb2_queue, mut dst_vq: *mut vb2_queue) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    '__lbl_fail_input_vb2q_init: {
        '__lbl_fail_out_vb2q_init: {
            rc = (0 as i32);
            inst = ((r#priv) as *mut msm_vidc_inst);
            if (((((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(src_vq).is_null()))))) || ((!(!(dst_vq).is_null())))) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"m2m_queue_init\0".as_ptr()) as *const u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            core = (((*(inst)).core) as *mut msm_vidc_core);
            vb2_queue::__bf_set_supports_requests(((src_vq) as *mut vb2_queue), ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((42 as i32)) as isize))).value) as u32));
            (*(src_vq)).lock = (((&raw mut (*(inst)).ctx_q_lock)) as *mut mutex);
            (*(src_vq)).dev = (((&raw mut (*((*(core)).pdev)).dev)) as *mut device);
            rc = vb2q_init(inst, src_vq, (((10 as i32)) as u32));
            if (rc) != 0 {
                break '__lbl_fail_input_vb2q_init;
            }
            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q = src_vq;
            (*(dst_vq)).lock = (*(src_vq)).lock;
            (*(dst_vq)).dev = (((&raw mut (*((*(core)).pdev)).dev)) as *mut device);
            rc = vb2q_init(inst, dst_vq, (((9 as i32)) as u32));
            if (rc) != 0 {
                break '__lbl_fail_out_vb2q_init;
            }
            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q = dst_vq;
            return rc;
        } // label: fail_out_vb2q_init
        vb2_queue_release(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q);
    } // label: fail_input_vb2q_init
    return rc;
    0 as i32
}

// source line 3206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_vb2_queue_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_m2m_init: {
        '__lbl_fail_m2m_ctx_init: {
            '__lbl_fail_in_meta_alloc: {
                '__lbl_fail_in_meta_vb2q_init: {
                    '__lbl_fail_out_meta_alloc: {
                        '__lbl_fail_out_meta_vb2q_init: {
                            rc = (0 as i32);
                            core = (((*(inst)).core) as *mut msm_vidc_core);
                            if !((*(inst)).m2m_dev).is_null() {
                                {
                                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2q already inited\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                return ((22 as i32)).wrapping_neg();
                            }
                            (*(inst)).m2m_dev = v4l2_m2m_init((((*(core)).v4l2_m2m_ops) as *const v4l2_m2m_ops));
                            if __kforge_is_err((((*(inst)).m2m_dev) as *const core::ffi::c_void)) {
                                {
                                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to initialize v4l2 m2m device\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                rc = ((__kforge_ptr_err((((*(inst)).m2m_dev) as *const core::ffi::c_void))) as i32);
                                break '__lbl_fail_m2m_init;
                            }
                            (*(inst)).m2m_ctx = v4l2_m2m_ctx_init((*(inst)).m2m_dev, ((inst) as *mut core::ffi::c_void), Some(m2m_queue_init));
                            if (!(!((*(inst)).m2m_ctx).is_null())) {
                                rc = ((22 as i32)).wrapping_neg();
                                {
                                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: v4l2_m2m_ctx_init failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                break '__lbl_fail_m2m_ctx_init;
                            }
                            ((*(inst)).fh).m2m_ctx = (*(inst)).m2m_ctx;
                            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((352u64));
    {
    }
} else {
    _res = vzalloc_noprof((352u64));
}
_res } }) as *mut vb2_queue);
                            if (!(!(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q).is_null())) {
                                {
                                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_fail_in_meta_alloc;
                            }
                            rc = vb2q_init(inst, ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q, (((14 as i32)) as u32));
                            if (rc) != 0 {
                                break '__lbl_fail_in_meta_vb2q_init;
                            }
                            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((352u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((352u64));
}
_res__1 } }) as *mut vb2_queue);
                            if (!(!(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q).is_null())) {
                                {
                                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_init\0".as_ptr()) as *const u8)) };
                                    }
                                }
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_fail_out_meta_alloc;
                            }
                            rc = vb2q_init(inst, ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q, (((13 as i32)) as u32));
                            if (rc) != 0 {
                                break '__lbl_fail_out_meta_vb2q_init;
                            }
                            return (0 as i32);
                        } // label: fail_out_meta_vb2q_init
                        vfree(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q) as *const core::ffi::c_void));
                        ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
                    } // label: fail_out_meta_alloc
                    vb2_queue_release(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q);
                } // label: fail_in_meta_vb2q_init
                vfree(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q) as *const core::ffi::c_void));
                ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
            } // label: fail_in_meta_alloc
            v4l2_m2m_ctx_release((*(inst)).m2m_ctx);
            (*(inst)).m2m_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_m2m_ctx);
            ((*(inst)).fh).m2m_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_m2m_ctx);
            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
            ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
        } // label: fail_m2m_ctx_init
        v4l2_m2m_release((*(inst)).m2m_dev);
        (*(inst)).m2m_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_m2m_dev);
    } // label: fail_m2m_init
    return rc;
    0 as i32
}

// source line 3281
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_vb2_queue_deinit(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!((*(inst)).m2m_dev).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2q already deinited\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_vb2_queue_deinit\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    v4l2_m2m_ctx_release((*(inst)).m2m_ctx);
    (*(inst)).m2m_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_m2m_ctx);
    ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    v4l2_m2m_release((*(inst)).m2m_dev);
    (*(inst)).m2m_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_m2m_dev);
    vb2_queue_release(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q);
    vfree(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q) as *const core::ffi::c_void));
    ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    vb2_queue_release(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q);
    vfree(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q) as *const core::ffi::c_void));
    ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    return rc;
}

// source line 3311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_add_session(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut count: u32 = 0 as u32;
    '__lbl_unlock: {
        rc = (0 as i32);
        count = (0 as u32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        core_lock(core, ((b"msm_vidc_add_session\0".as_ptr()) as *const u8));
        if (((*(core)).state) != ((((2 as i32)) as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_add_session\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        {
            i = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        if ((((count) as i64)) < (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((3 as i32)) as isize))).value)) {
            list_add_tail((((&raw mut (*(inst)).list)) as *mut list_head), (((&raw mut (*(core)).instances)) as *mut list_head));
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: max limit %lld already running %d sessions\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_add_session\0".as_ptr()) as *const u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((3 as i32)) as isize))).value, count) };
                }
            }
            rc = ((11 as i32)).wrapping_neg();
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_add_session\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_remove_session(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut count: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"msm_vidc_remove_session\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut msm_vidc_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst = temp; i = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(i)).session_id) == ((*(inst)).session_id)) {
                list_move_tail((((&raw mut (*(i)).list)) as *mut list_head), (((&raw mut (*(core)).dangling_instances)) as *mut list_head));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removed session %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_remove_session\0".as_ptr()) as *const u8), (*(i)).session_id) };
                    }
                }
            }
        }
    }
    {
        i = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: remaining sessions %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_remove_session\0".as_ptr()) as *const u8), count) };
        }
    }
    core_unlock(core, ((b"msm_vidc_remove_session\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_remove_dangling_session(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut i: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut count: u32 = (0 as u32);
    let mut dcount: u32 = (0 as u32);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"msm_vidc_remove_dangling_session\0".as_ptr()) as *const u8));
    {
        { { let __v: *mut msm_vidc_inst = { {
}
((((((((*((((&raw mut (*(core)).dangling_instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst = temp; i = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).dangling_instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(i)).session_id) == ((*(inst)).session_id)) {
                list_del_init((((&raw mut (*(i)).list)) as *mut list_head));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removed dangling session %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_remove_dangling_session\0".as_ptr()) as *const u8), (*(i)).session_id) };
                    }
                }
                break '__kf_loop_1;
            }
        }
    }
    {
        i = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
    }
    {
        i = { {
}
((((((((*((((&raw mut (*(core)).dangling_instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).dangling_instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            { let __old = dcount; let __nv = (__old).wrapping_add(1); dcount = __nv; __old };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: remaining sessions. active %d, dangling %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_remove_dangling_session\0".as_ptr()) as *const u8), count, dcount) };
        }
    }
    core_unlock(core, ((b"msm_vidc_remove_dangling_session\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_open(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut packet_size: u32 = 0 as u32;
    let mut packet: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_unlock: {
        core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
        packet_size = (((4096 as i32)) as u32);
        packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        rc = (0 as i32);
        packet = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((packet_size) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((packet_size) as u64));
}
_res } }) as *mut u8);
        if (!(!(packet).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_open\0".as_ptr()) as *const u8)) };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        core_lock(core, ((b"msm_vidc_session_open\0".as_ptr()) as *const u8));
        (*(inst)).packet_size = packet_size;
        (*(inst)).packet = ((packet) as *mut core::ffi::c_void);
        rc = venus_hfi_session_open_locked(inst);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): session open failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_open\0".as_ptr()) as *const u8)) };
            }
        }
        vfree((((*(inst)).packet) as *const core::ffi::c_void));
        (*(inst)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    core_unlock(core, ((b"msm_vidc_session_open\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_set_codec(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_session_set_codec(inst);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 3438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_set_secure_mode(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = venus_hfi_session_set_secure_mode(inst);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 3449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_set_default_header(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut default_header: u32 = (0 as u32);
    default_header = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((160 as i32)) as isize))).value) as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: default header: %d\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_set_default_header\0".as_ptr()) as *const u8), default_header) };
        }
    }
    rc = venus_hfi_session_property(inst, (((50332008 as i32)) as u32), (0 as u32), get_hfi_port(inst, (0 as u32)), (((1 as i32)) as u32), (((((&raw mut (default_header))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: set property failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_set_default_header\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
}

// source line 3468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_streamoff(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut signal_type: u32 = 0 as u32;
    let mut buffer_type: u32 = 0 as u32;
    '__lbl_error: {
        rc = (0 as i32);
        count = (0 as i32);
        if ((port) == ((0 as u32))) {
            signal_type = (0 as u32);
            buffer_type = (((1 as i32)) as u32);
        } else {
            if ((port) == ((((1 as i32)) as u32))) {
                signal_type = (((1 as i32)) as u32);
                buffer_type = (((2 as i32)) as u32);
            } else {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8), port) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
        rc = venus_hfi_stop(inst, port);
        if (rc) != 0 {
            break '__lbl_error;
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: wait on port: %d for time: %lld ms\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8), port, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value) };
            }
        }
        inst_unlock(inst, ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8));
        rc = ((wait_for_completion_timeout((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((signal_type) as isize))) as *mut completion), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value) as u32)))) as i32);
        if (!((rc) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session stop timed out for port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8), port) };
                }
            }
            rc = ((110 as i32)).wrapping_neg();
            msm_vidc_inst_timeout(inst);
        } else {
            rc = (0 as i32);
        }
        inst_lock(inst, ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8));
        if (rc) != 0 {
            break '__lbl_error;
        }
        if ((port) == ((0 as u32))) {
            msm_vidc_flush_input_timer(inst);
        }
        count = msm_vidc_num_buffers(inst, buffer_type, (((8 as i32)) as u32));
        if (!((count) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: stop successful on port: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8), port) };
                }
            }
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %d buffers pending with firmware on port: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_streamoff\0".as_ptr()) as *const u8), count, port) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = msm_vidc_state_change_streamoff(inst, port);
        if (rc) != 0 {
            break '__lbl_error;
        }
        msm_vidc_flush_buffers(inst, buffer_type);
        msm_vidc_flush_read_only_buffers(inst, buffer_type);
        return (0 as i32);
    } // label: error
    msm_vidc_kill_session(inst);
    msm_vidc_flush_buffers(inst, buffer_type);
    msm_vidc_flush_read_only_buffers(inst, buffer_type);
    return rc;
    0 as i32
}

// source line 3547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_session_close(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut wait_for_response: bool = false;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    wait_for_response = ((1 as i32)) != 0;
    rc = venus_hfi_session_close(inst);
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session close cmd failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_close\0".as_ptr()) as *const u8)) };
            }
        }
        wait_for_response = ((0 as i32)) != 0;
    }
    if wait_for_response {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: wait on close for time: %lld ms\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_close\0".as_ptr()) as *const u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value) };
            }
        }
        inst_unlock(inst, ((b"msm_vidc_session_close\0".as_ptr()) as *const u8));
        rc = ((wait_for_completion_timeout((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset(((2 as i32)) as isize))) as *mut completion), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value) as u32)))) as i32);
        if (!((rc) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session close timed out\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_close\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((110 as i32)).wrapping_neg();
            msm_vidc_inst_timeout(inst);
        } else {
            rc = (0 as i32);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: close successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_close\0".as_ptr()) as *const u8)) };
                }
            }
        }
        inst_lock(inst, ((b"msm_vidc_session_close\0".as_ptr()) as *const u8));
    }
    core_lock(core, ((b"msm_vidc_session_close\0".as_ptr()) as *const u8));
    if !((*(inst)).packet).is_null() {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: free session packet data\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_session_close\0".as_ptr()) as *const u8)) };
            }
        }
        vfree((((*(inst)).packet) as *const core::ffi::c_void));
        (*(inst)).packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    core_unlock(core, ((b"msm_vidc_session_close\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_kill_session(mut inst: *mut msm_vidc_inst) -> i32 {
    if (!(((*(inst)).session_id) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: already killed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_kill_session\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: killing session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_kill_session\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_session_close(inst);
    msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vidc_kill_session\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 3607
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_inst_capability(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut codecs_count: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    codecs_count = (((*(core)).enc_codecs_count).wrapping_add((*(core)).dec_codecs_count));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (codecs_count))) { break '__kf_loop_1; }
            if ((((((*((*(core)).inst_caps).wrapping_offset((i) as isize))).domain) == ((*(inst)).domain))) && (((((*((*(core)).inst_caps).wrapping_offset((i) as isize))).codec) == ((*(inst)).codec)))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: copied capabilities with %#x codec, %#x domain\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_inst_capability\0".as_ptr()) as *const u8), (*(inst)).codec, (*(inst)).domain) };
                    }
                }
                memcpy((((((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap)) as *mut core::ffi::c_void), (((((((((&raw mut ((*((*(core)).inst_caps).wrapping_offset((i) as isize))).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap)) as *const core::ffi::c_void), (30744 as u64));
            }
        }
    }
    return rc;
}

// source line 3632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_init_core_caps(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_platform_caps: i32 = 0 as i32;
    let mut platform_data: *const msm_platform_core_capability = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_platform_core_capability);
    '__lbl_exit: {
        rc = (0 as i32);
        platform_data = ((*((*(core)).platform)).data).core_data;
        if (!(!(platform_data).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: platform core data is NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_core_caps\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        num_platform_caps = ((((*((*(core)).platform)).data).core_data_size) as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) < (num_platform_caps))) && (((i) < ((45 as i32)))))) { break '__kf_loop_1; }
                ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset((((*(platform_data).wrapping_offset((i) as isize))).r#type) as isize))).r#type = ((*(platform_data).wrapping_offset((i) as isize))).r#type;
                ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset((((*(platform_data).wrapping_offset((i) as isize))).r#type) as isize))).value = ((((*(platform_data).wrapping_offset((i) as isize))).value) as i64);
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 3657
unsafe extern "C" fn update_inst_capability(mut r#in: *mut msm_platform_inst_capability, mut capability: *mut msm_vidc_inst_capability) -> i32 {
    if (((!(!(r#in).is_null()))) || ((!(!(capability).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"update_inst_capability\0".as_ptr()) as *const u8), r#in, capability) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(r#in)).cap_id) >= ((((182 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"update_inst_capability\0".as_ptr()) as *const u8), (*(r#in)).cap_id) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).cap_id = (*(r#in)).cap_id;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).min = (*(r#in)).min;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).max = (*(r#in)).max;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).step_or_mask = (*(r#in)).step_or_mask;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).value = (*(r#in)).value;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).flags = (*(r#in)).flags;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).v4l2_id = (*(r#in)).v4l2_id;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).hfi_id = (*(r#in)).hfi_id;
    return (0 as i32);
}

// source line 3682
unsafe extern "C" fn update_inst_cap_dependency(mut r#in: *mut msm_platform_inst_cap_dependency, mut capability: *mut msm_vidc_inst_capability) -> i32 {
    if (((!(!(r#in).is_null()))) || ((!(!(capability).is_null())))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"update_inst_cap_dependency\0".as_ptr()) as *const u8), r#in, capability) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(r#in)).cap_id) >= ((((182 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"update_inst_cap_dependency\0".as_ptr()) as *const u8), (*(r#in)).cap_id) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).cap_id) != ((*(r#in)).cap_id)) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid cap id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"update_inst_cap_dependency\0".as_ptr()) as *const u8), (*(r#in)).cap_id) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).children)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(r#in)).children)) as *mut u32)) as *const core::ffi::c_void), (100u64));
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).adjust = (*(r#in)).adjust;
    ((*((((&raw mut (*(capability)).cap)) as *mut msm_vidc_inst_cap)).wrapping_offset(((*(r#in)).cap_id) as isize))).set = (*(r#in)).set;
    return (0 as i32);
}

// source line 3709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_init_instance_caps(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut enc_valid_codecs: u8 = 0 as u8;
    let mut dec_valid_codecs: u8 = 0 as u8;
    let mut count_bits: u8 = 0 as u8;
    let mut codecs_count: u8 = 0 as u8;
    let mut enc_codecs_count: u8 = 0 as u8;
    let mut dec_codecs_count: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut check_bit: i32 = 0 as i32;
    let mut num_platform_cap_data: i32 = 0 as i32;
    let mut num_platform_cap_dependency_data: i32 = 0 as i32;
    let mut platform_cap_data: *mut msm_platform_inst_capability = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_platform_inst_capability);
    let mut platform_cap_dependency_data: *mut msm_platform_inst_cap_dependency = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_platform_inst_cap_dependency);
    '__lbl_error: {
        rc = (0 as i32);
        codecs_count = (0 as u8);
        enc_codecs_count = (0 as u8);
        dec_codecs_count = (0 as u8);
        platform_cap_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_platform_inst_capability);
        platform_cap_dependency_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_platform_inst_cap_dependency);
        platform_cap_data = ((*((*(core)).platform)).data).inst_cap_data;
        if (!(!(platform_cap_data).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: platform instance cap data is NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_instance_caps\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        platform_cap_dependency_data = ((*((*(core)).platform)).data).inst_cap_dependency_data;
        if (!(!(platform_cap_dependency_data).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: platform instance cap dependency data is NULL\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_instance_caps\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        enc_valid_codecs = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((1 as i32)) as isize))).value) as u8);
        count_bits = enc_valid_codecs;
        {
            '__kf_loop_1: while ((((count_bits) as i32)) >= ((1 as i32))) {
                { let __old = enc_codecs_count; let __nv = __old.wrapping_add(((((((count_bits) as i32)) & ((1 as i32)))) as u8)); enc_codecs_count = __nv; __nv };
                { let __old = count_bits; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); count_bits = __nv; __nv };
            }
        }
        (*(core)).enc_codecs_count = ((enc_codecs_count) as u32);
        dec_valid_codecs = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((2 as i32)) as isize))).value) as u8);
        count_bits = dec_valid_codecs;
        {
            '__kf_loop_2: while ((((count_bits) as i32)) >= ((1 as i32))) {
                { let __old = dec_codecs_count; let __nv = __old.wrapping_add(((((((count_bits) as i32)) & ((1 as i32)))) as u8)); dec_codecs_count = __nv; __nv };
                { let __old = count_bits; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u8); count_bits = __nv; __nv };
            }
        }
        (*(core)).dec_codecs_count = ((dec_codecs_count) as u32);
        codecs_count = ((((((enc_codecs_count) as i32)).wrapping_add(((dec_codecs_count) as i32)))) as u8);
        (*(core)).inst_caps = ((devm_kzalloc((((&raw mut (*((*(core)).pdev)).dev)) as *mut device), ((((codecs_count) as u64)).wrapping_mul((30752u64))), (3264 as u32))) as *mut msm_vidc_inst_capability);
        if (!(!((*(core)).inst_caps).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: failed to alloc memory for instance caps\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_instance_caps\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        check_bit = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((enc_codecs_count) as i32)))) { break '__kf_loop_3; }
                '__kf_loop_4: while ((((check_bit) as u64)) < ((8 as u64))) {
                    if (((((enc_valid_codecs) as u64)) & ((((1 as u64)) << ((check_bit) as u32))))) != 0 {
                        ((*((*(core)).inst_caps).wrapping_offset((i) as isize))).domain = (((1 as i32)) as u32);
                        ((*((*(core)).inst_caps).wrapping_offset((i) as isize))).codec = ((((((enc_valid_codecs) as u64)) & ((((1 as u64)) << ((check_bit) as u32))))) as u32);
                        { let __old = check_bit; let __nv = (__old).wrapping_add(1); check_bit = __nv; __old };
                        break '__kf_loop_4;
                    }
                    { let __old = check_bit; let __nv = (__old).wrapping_add(1); check_bit = __nv; __old };
                }
            }
        }
        check_bit = (0 as i32);
        {
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((codecs_count) as i32)))) { break '__kf_loop_5; }
                '__kf_loop_6: while ((((check_bit) as u64)) < ((8 as u64))) {
                    if (((((dec_valid_codecs) as u64)) & ((((1 as u64)) << ((check_bit) as u32))))) != 0 {
                        ((*((*(core)).inst_caps).wrapping_offset((i) as isize))).domain = (((2 as i32)) as u32);
                        ((*((*(core)).inst_caps).wrapping_offset((i) as isize))).codec = ((((((dec_valid_codecs) as u64)) & ((((1 as u64)) << ((check_bit) as u32))))) as u32);
                        { let __old = check_bit; let __nv = (__old).wrapping_add(1); check_bit = __nv; __old };
                        break '__kf_loop_6;
                    }
                    { let __old = check_bit; let __nv = (__old).wrapping_add(1); check_bit = __nv; __old };
                }
            }
        }
        num_platform_cap_data = ((((*((*(core)).platform)).data).inst_cap_data_size) as i32);
        num_platform_cap_dependency_data = ((((*((*(core)).platform)).data).inst_cap_dependency_data_size) as i32);
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: num caps %d, dependency %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_init_instance_caps\0".as_ptr()) as *const u8), num_platform_cap_data, num_platform_cap_dependency_data) };
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_7: bool = true;
            '__kf_loop_7: loop {
                if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_platform_cap_data))) { break '__kf_loop_7; }
                {
                    j = (0 as i32);
                    let mut __kf_first_8: bool = true;
                    '__kf_loop_8: loop {
                        if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((codecs_count) as i32)))) { break '__kf_loop_8; }
                        if (((((((*(platform_cap_data).wrapping_offset((i) as isize))).domain) & (((*((*(core)).inst_caps).wrapping_offset((j) as isize))).domain))) != 0) && ((((((*(platform_cap_data).wrapping_offset((i) as isize))).codec) & (((*((*(core)).inst_caps).wrapping_offset((j) as isize))).codec))) != 0)) {
                            rc = update_inst_capability(((((platform_cap_data).wrapping_offset((i) as isize))) as *mut msm_platform_inst_capability), (((((*(core)).inst_caps).wrapping_offset((j) as isize))) as *mut msm_vidc_inst_capability));
                            if (rc) != 0 {
                                return rc;
                            }
                        }
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_9: bool = true;
            '__kf_loop_9: loop {
                if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_platform_cap_dependency_data))) { break '__kf_loop_9; }
                {
                    j = (0 as i32);
                    let mut __kf_first_10: bool = true;
                    '__kf_loop_10: loop {
                        if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((codecs_count) as i32)))) { break '__kf_loop_10; }
                        if (((((((*(platform_cap_dependency_data).wrapping_offset((i) as isize))).domain) & (((*((*(core)).inst_caps).wrapping_offset((j) as isize))).domain))) != 0) && ((((((*(platform_cap_dependency_data).wrapping_offset((i) as isize))).codec) & (((*((*(core)).inst_caps).wrapping_offset((j) as isize))).codec))) != 0)) {
                            rc = update_inst_cap_dependency(((((platform_cap_dependency_data).wrapping_offset((i) as isize))) as *mut msm_platform_inst_cap_dependency), (((((*(core)).inst_caps).wrapping_offset((j) as isize))) as *mut msm_vidc_inst_capability));
                            if (rc) != 0 {
                                return rc;
                            }
                        }
                    }
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 3830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_core_deinit_locked(mut core: *mut msm_vidc_core, mut force: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut dummy: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut allow: u32 = 0 as u32;
    rc = __strict_check(core, ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): core was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8)) };
            }
        }
        return rc;
    }
    if is_core_state(core, (0 as u32)) {
        return (0 as i32);
    }
    allow = msm_vidc_allow_core_state_change(core, (0 as u32));
    if ((allow) != ((((1 as i32)) as u32))) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s core state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8), allow_name(allow), core_state_name((*(core)).state), core_state_name((0 as u32))) };
        }
    }
    if force {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): force deinit core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8)) };
            }
        }
    } else {
        if (!((list_empty((((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0)) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): skip deinit\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8)) };
                }
            }
            return (0 as i32);
        } else {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): deinit core\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    venus_hfi_core_deinit(core, force);
    {
        { { let __v: *mut msm_vidc_inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_inst = dummy; inst = __v; __v }; { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8));
            list_move_tail((((&raw mut (*(inst)).list)) as *mut list_head), (((&raw mut (*(core)).dangling_instances)) as *mut list_head));
        }
    }
    msm_vidc_change_core_state(core, (0 as u32), ((b"msm_vidc_core_deinit_locked\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_core_deinit(mut core: *mut msm_vidc_core, mut force: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    core_lock(core, ((b"msm_vidc_core_deinit\0".as_ptr()) as *const u8));
    rc = msm_vidc_core_deinit_locked(core, force);
    core_unlock(core, ((b"msm_vidc_core_deinit\0".as_ptr()) as *const u8));
    return rc;
}

// source line 3887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_core_init_wait(mut core: *mut msm_vidc_core) -> i32 {
    let mut interval: i32 = 0 as i32;
    let mut max_tries: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        interval = (10 as i32);
        count = (0 as i32);
        rc = (0 as i32);
        core_lock(core, ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
        if is_core_state(core, (((2 as i32)) as u32)) {
            rc = (0 as i32);
            break '__lbl_unlock;
        } else {
            if (((((is_core_state(core, (0 as u32))) as i32)) != 0) || ((((is_core_state(core, (((3 as i32)) as u32))) as i32)) != 0)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): waiting for state change\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8)) };
            }
        }
        max_tries = (({ let __a: i64 = ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((26 as i32)) as isize))).value; let __b: i64 = ((interval) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as i32);
        '__kf_loop_1: while ((count) < (max_tries)) {
            if (((*(core)).state) != ((((1 as i32)) as u32))) {
                break '__kf_loop_1;
            }
            core_unlock(core, ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
            msleep_interruptible(((interval) as u32));
            core_lock(core, ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: state %s, interval %u, count %u, max_tries %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8), core_state_name((*(core)).state), interval, count, max_tries) };
            }
        }
        if is_core_state(core, (((2 as i32)) as u32)) {
            {
                if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sys init successful\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8)) };
                }
            }
            rc = (0 as i32);
            break '__lbl_unlock;
        } else {
            if is_core_state(core, (((1 as i32)) as u32)) {
                {
                    if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sys init wait timedout. state %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                    }
                }
                msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
                msm_vidc_change_core_sub_state(core, (0 as u32), (((64 as i32)) as u32), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
                msm_vidc_core_deinit_locked(core, ((1 as i32)) != 0);
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_unlock;
            } else {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_core_init_wait\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_core_init(mut core: *mut msm_vidc_core) -> i32 {
    let mut allow: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        core_lock(core, ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
        if core_in_valid_state(core) {
            break '__lbl_unlock;
        } else {
            if is_core_state(core, (((3 as i32)) as u32)) {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_unlock;
            }
        }
        allow = msm_vidc_allow_core_state_change(core, (((1 as i32)) as u32));
        if ((allow) != ((((1 as i32)) as u32))) {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s core state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8), allow_name(allow), core_state_name((*(core)).state), core_state_name((((1 as i32)) as u32))) };
            }
        }
        msm_vidc_change_core_state(core, (((1 as i32)) as u32), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
        msm_vidc_change_core_sub_state(core, (((4 as i32)) as u32), (0 as u32), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
        msm_vidc_change_core_sub_state(core, (((16 as i32)) as u32), (0 as u32), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
        rc = venus_hfi_core_init(core);
        if (rc) != 0 {
            msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core init failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_core_deinit_locked(core, ((1 as i32)) != 0);
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_core_init\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_residency_stats(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        core_lock(core, ((b"msm_vidc_print_residency_stats\0".as_ptr()) as *const u8));
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_print_residency_stats).is_some())) { (((*((*(core)).res_ops)).clk_print_residency_stats).unwrap_unchecked())(core) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_print_residency_stats\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 3999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_reset_residency_stats(mut core: *mut msm_vidc_core) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        core_lock(core, ((b"msm_vidc_reset_residency_stats\0".as_ptr()) as *const u8));
        rc = (if ((((!(core).is_null()) && (!((*(core)).res_ops).is_null()))) && (((*((*(core)).res_ops)).clk_reset_residency_stats).is_some())) { (((*((*(core)).res_ops)).clk_reset_residency_stats).unwrap_unchecked())(core) } else { (0 as i32) });
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_reset_residency_stats\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 4013
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_inst_timeout(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut instance: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut found: bool = false;
    '__lbl_unlock: {
        rc = (0 as i32);
        core = (((*(inst)).core) as *mut msm_vidc_core);
        core_lock(core, ((b"msm_vidc_inst_timeout\0".as_ptr()) as *const u8));
        found = ((0 as i32)) != 0;
        {
            instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((instance) == (inst)) {
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
        if (!(found)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session not available in core list\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_inst_timeout\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        msm_vidc_change_core_state(core, (((3 as i32)) as u32), ((b"msm_vidc_inst_timeout\0".as_ptr()) as *const u8));
        msm_vidc_change_core_sub_state(core, (0 as u32), (((64 as i32)) as u32), ((b"msm_vidc_inst_timeout\0".as_ptr()) as *const u8));
        msm_vidc_core_deinit_locked(core, ((1 as i32)) != 0);
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_inst_timeout\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 4055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_buffer_info(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut i: i32 = 0 as i32;
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, ((i) as u32), ((b"msm_vidc_print_buffer_info\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                continue '__kf_loop_1;
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: buf: type: %15s, min %2d, extra %2d, actual %2d, size %9u, reuse %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(((i) as u32)), (*(buffers)).min_count, (*(buffers)).extra_count, (*(buffers)).actual_count, (*(buffers)).size, (((*(buffers)).reuse) as i32)) };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 4076
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_inst_info(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut port: u32 = 0 as u32;
    let mut is_secure: bool = false;
    let mut is_decode: bool = false;
    let mut bit_depth: u32 = 0 as u32;
    let mut bit_rate: u32 = 0 as u32;
    let mut frame_rate: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut height: u32 = 0 as u32;
    let mut dbuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut f_inode: *mut inode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inode);
    let mut inode_num: u64 = 0 as u64;
    let mut size_kb_arr: [u64; 6] = core::mem::zeroed::<[u64; 6]>();
    let mut region_size_arr: [u8; 400] = core::mem::zeroed::<[u8; 400]>();
    let mut ref_count: i64 = 0 as i64;
    let mut len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut map_str_len: u32 = 0 as u32;
    let mut map_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    memset((((((&raw mut (size_kb_arr))) as *mut [u64; 6])) as *mut core::ffi::c_void), (0 as i32), (48u64));
    memset((((((&raw mut (region_size_arr))) as *mut [u8; 400])) as *mut core::ffi::c_void), (0 as i32), (400u64));
    is_secure = is_secure_session(inst);
    is_decode = is_decode_session(inst);
    port = (((if (((is_decode) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    width = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).width)) as *const u32);
    height = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset((port) as isize))).fmt).pix_mp).height)) as *const u32);
    bit_depth = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((156 as i32)) as isize))).value) & ((((65535 as i32)) as i64)))) as u32);
    bit_rate = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).value) as u32);
    frame_rate = ((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s %s session, HxW: %d x %d, fps: %d, bitrate: %d, bit-depth: %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (if (((is_secure) as i32)) != 0 { ((b"Secure\0".as_ptr()) as *mut u8) } else { ((b"Non-Secure\0".as_ptr()) as *mut u8) }), (if (((is_decode) as i32)) != 0 { ((b"Decode\0".as_ptr()) as *mut u8) } else { ((b"Encode\0".as_ptr()) as *mut u8) }), height, width, frame_rate, bit_rate, bit_depth) };
        }
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, ((i) as u32), ((b"msm_vidc_print_inst_info\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                continue '__kf_loop_1;
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: count: type: %11s, min: %2d, extra: %2d, actual: %2d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(((i) as u32)), (*(buffers)).min_count, (*(buffers)).extra_count, (*(buffers)).actual_count) };
                }
            }
            {
                buf = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(!((*(buf)).dmabuf).is_null())) {
                        continue '__kf_loop_2;
                    }
                    dbuf = (((*(buf)).dmabuf) as *mut dma_buf);
                    inode_num = (0 as u64);
                    ref_count = ((((1 as i32)).wrapping_neg()) as i64);
                    if ((!(dbuf).is_null()) && (!((*(dbuf)).file).is_null())) {
                        f_inode = file_inode((((*(dbuf)).file) as *const file));
                        if !(f_inode).is_null() {
                            inode_num = (*(f_inode)).i_ino;
                            ref_count = ((file_ref_read((((&raw mut (*((*(dbuf)).file)).f_ref)) as *mut file_ref_t))) as i64);
                        }
                    }
                    if (((*(buf)).region) < ((((6 as i32)) as u32))) {
                        if ((((!((*(buf)).attach).is_null()) && (!((*(buf)).sg_table).is_null()))) || ((((is_internal_buffer((*(buf)).r#type)) as i32)) != 0)) {
                            { let __lp = ((((((&raw mut (size_kb_arr))) as *mut u64)).wrapping_offset(((*(buf)).region) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(buf)).buffer_size) as u64)); *__lp = __nv; __nv };
                        }
                    }
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s: idx %2d fd %3d off %d daddr %#llx inode %8lu ref %2ld size %8d filled %8d flags %#x ts %8lld attr %#x dbuf_get %d attach %d map %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), buf_name(((i) as u32)), buf_region_name((*(buf)).region), (*(buf)).index, (*(buf)).fd, (*(buf)).data_offset, (*(buf)).device_addr, inode_num, ref_count, (*(buf)).buffer_size, (*(buf)).data_size, (*(buf)).flags, (*(buf)).timestamp, (*(buf)).attr, ((msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) as i32), (if !((*(buf)).attach).is_null() { (1 as i32) } else { (0 as i32) }), (if !((*(buf)).sg_table).is_null() { (1 as i32) } else { (0 as i32) })) };
                        }
                    }
                }
            }
        }
    }
    map_str = (((&raw mut (region_size_arr))) as *mut u8);
    map_str_len = (((400 as u64)) as u32);
    {
        i = (1 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_3; }
            len = scnprintf(map_str, ((map_str_len) as u64), ((b"%s %lld kb \0".as_ptr()) as *const u8), buf_region_name(((i) as u32)), { let __a: u64 = (*((((&raw mut (size_kb_arr))) as *mut u64)).wrapping_offset((i) as isize)); let __b: u64 = (((1024 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
            { let __old = map_str_len; let __nv = __old.wrapping_sub(((len) as u32)); map_str_len = __nv; __nv };
            { let __old = map_str; let __nv = __old.wrapping_offset((len) as isize); map_str = __nv; __nv };
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: mapping: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (((&raw mut (region_size_arr))) as *mut u8)) };
        }
    }
    return (0 as i32);
}

// source line 4163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_print_core_info(mut core: *mut msm_vidc_core) {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut instances: *mut *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut msm_vidc_inst);
    let mut max_supported_instances: i32 = 0 as i32;
    let mut num_instances: i32 = (0 as i32);
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    max_supported_instances = ((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((3 as i32)) as isize))).value) as i32);
    instances = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((max_supported_instances) as u64)).wrapping_mul((8u64))));
    {
    }
} else {
    _res = vzalloc_noprof(((((max_supported_instances) as u64)).wrapping_mul((8u64))));
}
_res } }) as *mut *mut msm_vidc_inst);
    if (!(!(instances).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: instances allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    core_lock(core, ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            (*(instances).wrapping_offset(({ let __old = num_instances; let __nv = (__old).wrapping_add(1); num_instances = __nv; __old }) as isize)) = inst;
        }
    }
    core_unlock(core, ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8));
    '__kf_loop_2: while ({ let __old = num_instances; let __nv = (__old).wrapping_sub(1); num_instances = __nv; __old }) != 0 {
        inst = (*(instances).wrapping_offset((num_instances) as isize));
        inst = get_inst_ref(core, inst);
        if (!(!(inst).is_null())) {
            continue '__kf_loop_2;
        }
        inst_lock(inst, ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8));
        msm_vidc_print_inst_info(inst);
        msm_vidc_print_memory_stats(inst);
        inst_unlock(inst, ((b"msm_vidc_print_core_info\0".as_ptr()) as *const u8));
        put_inst(inst);
    }
    vfree(((instances) as *const core::ffi::c_void));
}

// source line 4202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_smmu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut core: *mut msm_vidc_core = ((data) as *mut msm_vidc_core);
    if is_core_sub_state(core, (((16 as i32)) as u32)) {
        if (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((39 as i32)) as isize))).value) != 0 {
            {
                if (msm_vidc_check_ratelimit()) != 0 {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: non-fatal pagefault address: %lx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_smmu_fault_handler\0".as_ptr()) as *const u8), iova) };
                        }
                    }
                }
            }
            return (0 as i32);
        }
    }
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: faulting address: %lx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_smmu_fault_handler\0".as_ptr()) as *const u8), iova) };
        }
    }
    core_lock(core, ((b"msm_vidc_smmu_fault_handler\0".as_ptr()) as *const u8));
    msm_vidc_change_core_sub_state(core, (0 as u32), (((16 as i32)) as u32), ((b"msm_vidc_smmu_fault_handler\0".as_ptr()) as *const u8));
    core_unlock(core, ((b"msm_vidc_smmu_fault_handler\0".as_ptr()) as *const u8));
    msm_vidc_print_core_info(core);
    return ((38 as i32)).wrapping_neg();
}

// source line 4233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_ssr_type_allowed(mut core: *mut msm_vidc_core, mut r#type: u32) -> bool {
    let mut i: u32 = 0 as u32;
    let mut ssr_type: *const u32 = ((*((*(core)).platform)).data).msm_vidc_ssr_type;
    let mut ssr_type_size: u32 = ((*((*(core)).platform)).data).msm_vidc_ssr_type_size;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (ssr_type_size))) { break '__kf_loop_1; }
            if ((r#type) == ((*(ssr_type).wrapping_offset((i) as isize)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 4246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_trigger_ssr(mut core: *mut msm_vidc_core, mut trigger_ssr_val: u64) -> i32 {
    let mut ssr: *mut msm_vidc_ssr = (((&raw mut (*(core)).ssr)) as *mut msm_vidc_ssr);
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: trigger ssr is called. trigger ssr val: %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_trigger_ssr\0".as_ptr()) as *const u8), trigger_ssr_val) };
        }
    }
    (*(ssr)).ssr_type = ((((trigger_ssr_val) & ((((15 as i32)) as u64)))) as u32);
    if (!(is_ssr_type_allowed(core, (*(ssr)).ssr_type))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: SSR Type %#x is not allowed\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(ssr)).ssr_type) };
            }
        }
        return (0 as i32);
    }
    (*(ssr)).sub_client_id = ((((((trigger_ssr_val) & ((((240 as i32)) as u64)))) >> (((4 as i32)) as u32))) as u32);
    (*(ssr)).test_addr = ((((((trigger_ssr_val) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    schedule_work((((&raw mut (*(core)).ssr_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4278
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_set_crc(mut core: *mut msm_vidc_core) -> i32 {
    let mut temp: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut count: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
        count = (0 as i32);
        rc = (0 as i32);
        if (((!((*(core)).debug_enable_crc))) && ((!(((((*(core)).hfi_debug_config) & ((((8 as i32)) as u32)))) != 0)))) {
            return (0 as i32);
        }
        core_lock(core, ((b"msm_vidc_set_crc\0".as_ptr()) as *const u8));
        if (!(is_core_state(core, (((2 as i32)) as u32)))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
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
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            }
        }
        if ((count) > ((1 as i32))) {
            break '__lbl_unlock;
        }
        rc = venus_hfi_set_crc(core);
        if (rc) != 0 {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: set crc failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_set_crc\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_unlock;
        }
    } // label: unlock
    core_unlock(core, ((b"msm_vidc_set_crc\0".as_ptr()) as *const u8));
    return rc;
    0 as i32
}

// source line 4307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_ssr_handler(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut ssr: *mut msm_vidc_ssr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_ssr);
    core = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5928 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_core) };
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8), core) };
            }
        }
        return;
    }
    ssr = (((&raw mut (*(core)).ssr)) as *mut msm_vidc_ssr);
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: ssr handler is called, core state: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8), core_state_name((*(core)).state)) };
        }
    }
    core_lock(core, ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8));
    if is_core_state(core, (((2 as i32)) as u32)) {
        rc = venus_hfi_trigger_ssr(core, (*(ssr)).ssr_type, (*(ssr)).sub_client_id, (*(ssr)).test_addr);
        if (rc) != 0 {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: trigger_ssr failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8)) };
            }
        }
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: video core not initialized\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8)) };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_ssr_handler\0".as_ptr()) as *const u8));
}

// source line 4340
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_trigger_stability(mut core: *mut msm_vidc_core, mut trigger_stability_val: u64) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut stability: msm_vidc_stability = core::mem::zeroed::<msm_vidc_stability>();
    memset((((((&raw mut (stability))) as *mut msm_vidc_stability)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    (stability).stability_type = ((((trigger_stability_val) & ((((15 as i32)) as u64)))) as u32);
    (stability).sub_client_id = ((((((trigger_stability_val) & ((((240 as i32)) as u64)))) >> (((4 as i32)) as u32))) as u32);
    (stability).value = ((((((trigger_stability_val) & ((18446744069414584320 as u64)))) >> (((32 as i32)) as u32))) as u32);
    core_lock(core, ((b"msm_vidc_trigger_stability\0".as_ptr()) as *const u8));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            memcpy((((((&raw mut (*(inst)).stability)) as *mut msm_vidc_stability)) as *mut core::ffi::c_void), (((((&raw mut (stability))) as *mut msm_vidc_stability)) as *const core::ffi::c_void), (12u64));
            schedule_work((((&raw mut (*(inst)).stability_work)) as *mut work_struct));
        }
    }
    core_unlock(core, ((b"msm_vidc_trigger_stability\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 4371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_stability_handler(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut stability: *mut msm_vidc_stability = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_stability);
    inst = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3616 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
    inst = get_inst_ref(g_core, inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_stability_handler\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    inst_lock(inst, ((b"msm_vidc_stability_handler\0".as_ptr()) as *const u8));
    stability = (((&raw mut (*(inst)).stability)) as *mut msm_vidc_stability);
    rc = venus_hfi_trigger_stability(inst, (*(stability)).stability_type, (*(stability)).sub_client_id, (*(stability)).value);
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: trigger_stability failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_stability_handler\0".as_ptr()) as *const u8)) };
        }
    }
    inst_unlock(inst, ((b"msm_vidc_stability_handler\0".as_ptr()) as *const u8));
    put_inst(inst);
}

// source line 4395
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cancel_stability_work_sync(mut inst: *mut msm_vidc_inst) -> i32 {
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid arguments\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"cancel_stability_work_sync\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    cancel_work_sync((((&raw mut (*(inst)).stability_work)) as *mut work_struct));
    return (0 as i32);
}

// source line 4406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_fw_unload_handler(mut work: *mut work_struct) {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = (0 as i32);
    core = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5840 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_core) };
    if (!(!(core).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid work or core handle\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_fw_unload_handler\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: deinitializing video core\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_fw_unload_handler\0".as_ptr()) as *const u8)) };
        }
    }
    rc = msm_vidc_core_deinit(core, ((0 as i32)) != 0);
    if (rc) != 0 {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Failed to deinit core\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_fw_unload_handler\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 4424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_batch_handler(mut work: *mut work_struct) {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        inst = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3416 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8)) };
                }
            }
            return;
        }
        core = (((*(inst)).core) as *mut msm_vidc_core);
        inst_lock(inst, ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failled. Session error\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        if is_core_sub_state(core, (((4 as i32)) as u32)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: device in pm suspend state\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8)) };
                }
            }
            break '__lbl_exit;
        }
        if (((((is_state(inst, (0 as u32))) as i32)) != 0) || ((((is_state(inst, (((1 as i32)) as u32))) as i32)) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not allowed in state: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8), state_name((*(inst)).state)) };
                }
            }
            break '__lbl_exit;
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: queue pending batch buffers\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8)) };
            }
        }
        rc = msm_vidc_queue_deferred_buffers(inst, (((2 as i32)) as u32));
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: batch qbufs failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8)) };
                }
            }
            msm_vidc_change_state(inst, (((5 as i32)) as u32), ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8));
        }
    } // label: exit
    inst_unlock(inst, ((b"msm_vidc_batch_handler\0".as_ptr()) as *const u8));
    put_inst(inst);
}

// source line 4468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_flush_buffers(mut inst: *mut msm_vidc_inst, mut r#type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut buffer_type: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut i: i32 = 0 as i32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if is_input_buffer(r#type) {
        (*((((&raw mut (buffer_type))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u32);
        (*((((&raw mut (buffer_type))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((1 as i32)) as u32);
    } else {
        if is_output_buffer(r#type) {
            (*((((&raw mut (buffer_type))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((4 as i32)) as u32);
            (*((((&raw mut (buffer_type))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((2 as i32)) as u32);
        } else {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buffer type %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_flush_buffers\0".as_ptr()) as *const u8), r#type) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((2 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw mut (buffer_type))) as *mut u32)).wrapping_offset((i) as isize)), ((b"msm_vidc_flush_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((((((*(buf)).attr) & ((((8 as i32)) as u32)))) != 0) || (((((*(buf)).attr) & ((((1 as i32)) as u32)))) != 0)) {
                        print_vidc_buffer((((2 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"flushing buffer\0".as_ptr()) as *const u8), inst, buf);
                        if (!(((((*(buf)).attr) & ((((32 as i32)) as u32)))) != 0)) {
                            if (((((is_decode_session(inst)) as i32)) != 0) && ((((is_output_buffer((*(buf)).r#type)) as i32)) != 0)) {
                                if (msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) != 0 {
                                    (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
                                    msm_vidc_buffer::__bf_set_dbuf_get(((buf) as *mut msm_vidc_buffer), (0 as u32));
                                }
                            }
                            (*(buf)).data_size = (0 as u32);
                            msm_vidc_vb2_buffer_done(inst, buf);
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 4520
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_flush_read_only_buffers(mut inst: *mut msm_vidc_inst, mut r#type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ro_buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    if (((!(is_decode_session(inst)))) || ((!(is_output_buffer(r#type))))) {
        return (0 as i32);
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(ro_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; ro_buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ro_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(ro_buf)).attr) & ((((2 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            print_vidc_buffer((((1 as i32)) as u32), ((b"high\0".as_ptr()) as *const u8), ((b"flush ro buf\0".as_ptr()) as *const u8), inst, ro_buf);
            if ((!((*(ro_buf)).attach).is_null()) && (!((*(ro_buf)).sg_table).is_null())) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(ro_buf)).attach, (*(ro_buf)).sg_table) } else { (0 as i32) });
            }
            if ((!((*(ro_buf)).attach).is_null()) && (!((*(ro_buf)).dmabuf).is_null())) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (((*(ro_buf)).dmabuf) as *mut dma_buf), (*(ro_buf)).attach) } else { (0 as i32) });
            }
            if (msm_vidc_buffer::__bf_get_dbuf_get(((ro_buf) as *const msm_vidc_buffer))) != 0 {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(ro_buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
            }
            (*(ro_buf)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            (*(ro_buf)).sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            (*(ro_buf)).dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            msm_vidc_buffer::__bf_set_dbuf_get(((ro_buf) as *mut msm_vidc_buffer), (0 as u32));
            (*(ro_buf)).device_addr = (0 as u64);
            list_del_init((((&raw mut (*(ro_buf)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ro_buf) as *mut core::ffi::c_void));
        }
    }
    return rc;
}

// source line 4556
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_destroy_buffers(mut inst: *mut msm_vidc_inst) {
    let mut buffers: *mut msm_vidc_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffers);
    let mut buf: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut dummy: *mut msm_vidc_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer);
    let mut ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut dummy_ts: *mut msm_vidc_timestamp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_timestamp);
    let mut dbuf: *mut msm_memory_dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_dmabuf);
    let mut dummy_dbuf: *mut msm_memory_dmabuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_memory_dmabuf);
    let mut timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut dummy_timer: *mut msm_vidc_input_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_timer);
    let mut stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut dummy_stats: *mut msm_vidc_buffer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_buffer_stats);
    let mut entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut dummy_entry: *mut msm_vidc_inst_cap_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap_entry);
    let mut cr: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut dummy_cr: *mut msm_vidc_input_cr_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_input_cr_data);
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut dummy_fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    static ext_buf_types: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((1 as i32)) as u32);
__init[1] = (((2 as i32)) as u32);
__init[2] = (((3 as i32)) as u32);
__init[3] = (((4 as i32)) as u32);
__init } };
    static internal_buf_types: [u32; 9] = unsafe { { let mut __init: [u32; 9] = core::mem::zeroed();
__init[0] = (((7 as i32)) as u32);
__init[1] = (((8 as i32)) as u32);
__init[2] = (((9 as i32)) as u32);
__init[3] = (((10 as i32)) as u32);
__init[4] = (((11 as i32)) as u32);
__init[5] = (((12 as i32)) as u32);
__init[6] = (((13 as i32)) as u32);
__init[7] = (((14 as i32)) as u32);
__init[8] = (((15 as i32)) as u32);
__init } };
    let mut i: i32 = 0 as i32;
    core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((9 as u64)))) { break '__kf_loop_1; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw const (internal_buf_types))) as *const u32)).wrapping_offset((i) as isize)), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                continue '__kf_loop_1;
            }
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: destroying internal buffer: type %d idx %d fd %d addr %#llx size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(buf)).r#type, (*(buf)).index, (*(buf)).fd, (*(buf)).device_addr, (*(buf)).buffer_size) };
                        }
                    }
                    msm_vidc_destroy_internal_buffer(inst, buf);
                }
            }
        }
    }
    {
        { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"destroying ro buf\0".as_ptr()) as *const u8), inst, buf);
            if ((!((*(buf)).attach).is_null()) && (!((*(buf)).sg_table).is_null())) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(buf)).attach, (*(buf)).sg_table) } else { (0 as i32) });
            }
            if ((!((*(buf)).attach).is_null()) && (!((*(buf)).dmabuf).is_null())) {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (((*(buf)).dmabuf) as *mut dma_buf), (*(buf)).attach) } else { (0 as i32) });
            }
            if (msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) != 0 {
                (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
            }
            list_del_init((((&raw mut (*(buf)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_4; }
            buffers = msm_vidc_get_buffers(inst, (*((((&raw const (ext_buf_types))) as *const u32)).wrapping_offset((i) as isize)), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8));
            if (!(!(buffers).is_null())) {
                continue '__kf_loop_4;
            }
            {
                { { let __v: *mut msm_vidc_buffer = { {
}
((((((((*((((&raw mut (*(buffers)).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } };
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { { let __v: *mut msm_vidc_buffer = dummy; buf = __v; __v }; { let __v: *mut msm_vidc_buffer = { {
}
(((((((((*(dummy)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(buffers)).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
                    if ((!((*(buf)).attach).is_null()) && (!((*(buf)).sg_table).is_null())) {
                        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).is_some())) { (((*((*(core)).mem_ops)).dma_buf_unmap_attachment).unwrap_unchecked())(core, (*(buf)).attach, (*(buf)).sg_table) } else { (0 as i32) });
                    }
                    if ((!((*(buf)).attach).is_null()) && (!((*(buf)).dmabuf).is_null())) {
                        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_detach).is_some())) { (((*((*(core)).mem_ops)).dma_buf_detach).unwrap_unchecked())(core, (((*(buf)).dmabuf) as *mut dma_buf), (*(buf)).attach) } else { (0 as i32) });
                    }
                    if (msm_vidc_buffer::__bf_get_dbuf_get(((buf) as *const msm_vidc_buffer))) != 0 {
                        print_vidc_buffer((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), ((b"destroying: put dmabuf\0".as_ptr()) as *const u8), inst, buf);
                        (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put).unwrap_unchecked())(inst, (((*(buf)).dmabuf) as *mut dma_buf)); } } else { { (0 as i32); } });
                    }
                    list_del_init((((&raw mut (*(buf)).list)) as *mut list_head));
                    msm_vidc_pool_free(inst, ((buf) as *mut core::ffi::c_void));
                }
            }
        }
    }
    {
        { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((*((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; dummy_ts = __v; __v } };
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { { let __v: *mut msm_vidc_timestamp = dummy_ts; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(dummy_ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; dummy_ts = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removing ts: val %lld, rank %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), ((*(ts)).sort).val, (*(ts)).rank) };
                }
            }
            list_del((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_timestamp = { {
}
((((((((*((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; dummy_ts = __v; __v } };
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { { let __v: *mut msm_vidc_timestamp = dummy_ts; ts = __v; __v }; { let __v: *mut msm_vidc_timestamp = { {
}
((((((((((*(dummy_ts)).sort).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_timestamp) }; dummy_ts = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut ((*(ts)).sort).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_7; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removing reorder ts: val %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), ((*(ts)).sort).val) };
                }
            }
            list_del((((&raw mut ((*(ts)).sort).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((ts) as *mut core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_input_timer = { {
}
((((((((*((((&raw mut (*(inst)).input_timer_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; timer = __v; __v }; { let __v: *mut msm_vidc_input_timer = { {
}
(((((((((*(timer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; dummy_timer = __v; __v } };
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { { let __v: *mut msm_vidc_input_timer = dummy_timer; timer = __v; __v }; { let __v: *mut msm_vidc_input_timer = { {
}
(((((((((*(dummy_timer)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_timer) }; dummy_timer = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(timer)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).input_timer_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_8; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removing input_timer %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), (*(timer)).time_us) };
                }
            }
            list_del((((&raw mut (*(timer)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((timer) as *mut core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_buffer_stats = { {
}
((((((((*((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } };
        let mut __kf_first_9: bool = true;
        '__kf_loop_9: loop {
            if __kf_first_9 { __kf_first_9 = false; } else { { { let __v: *mut msm_vidc_buffer_stats = dummy_stats; stats = __v; __v }; { let __v: *mut msm_vidc_buffer_stats = { {
}
(((((((((*(dummy_stats)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_buffer_stats) }; dummy_stats = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(stats)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_9; }
            print_buffer_stats((((1 as i32)) as u32), ((b"err \0".as_ptr()) as *const u8), inst, stats);
            list_del((((&raw mut (*(stats)).list)) as *mut list_head));
            msm_vidc_pool_free(inst, ((stats) as *mut core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_memory_dmabuf = { {
}
((((((((*((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) }; dbuf = __v; __v }; { let __v: *mut msm_memory_dmabuf = { {
}
(((((((((*(dbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) }; dummy_dbuf = __v; __v } };
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { { let __v: *mut msm_memory_dmabuf = dummy_dbuf; dbuf = __v; __v }; { let __v: *mut msm_memory_dmabuf = { {
}
(((((((((*(dummy_dbuf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_memory_dmabuf) }; dummy_dbuf = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(dbuf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_10; }
            let mut dmabuf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            let mut f_inode: *mut inode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut inode);
            let mut inode_num: u64 = (0 as u64);
            dmabuf = (*(dbuf)).dmabuf;
            if ((!(dmabuf).is_null()) && (!((*(dmabuf)).file).is_null())) {
                f_inode = file_inode((((*(dmabuf)).file) as *const file));
                if !(f_inode).is_null() {
                    inode_num = (*(f_inode)).i_ino;
                }
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: removing dma_buf %p, inode %lu, refcount %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), (*(dbuf)).dmabuf, inode_num, (*(dbuf)).refcount) };
                }
            }
            (if ((((!(core).is_null()) && (!((*(core)).mem_ops).is_null()))) && (((*((*(core)).mem_ops)).dma_buf_put_completely).is_some())) { { (((*((*(core)).mem_ops)).dma_buf_put_completely).unwrap_unchecked())(inst, dbuf); } } else { { (0 as i32); } });
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).firmware_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } };
        let mut __kf_first_11: bool = true;
        '__kf_loop_11: loop {
            if __kf_first_11 { __kf_first_11 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = dummy_entry; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(dummy_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).firmware_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_11; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fw list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).children_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } };
        let mut __kf_first_12: bool = true;
        '__kf_loop_12: loop {
            if __kf_first_12 { __kf_first_12 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = dummy_entry; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(dummy_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).children_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_12; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: child list: %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), cap_name((*(entry)).cap_id)) };
                }
            }
            list_del((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_inst_cap_entry = { {
}
((((((((*((((&raw mut (*(inst)).caps_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } };
        let mut __kf_first_13: bool = true;
        '__kf_loop_13: loop {
            if __kf_first_13 { __kf_first_13 = false; } else { { { let __v: *mut msm_vidc_inst_cap_entry = dummy_entry; entry = __v; __v }; { let __v: *mut msm_vidc_inst_cap_entry = { {
}
(((((((((*(dummy_entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst_cap_entry) }; dummy_entry = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).caps_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_13; }
            list_del((((&raw mut (*(entry)).list)) as *mut list_head));
            vfree(((entry) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_input_cr_data = { {
}
((((((((*((((&raw mut (*(inst)).enc_input_crs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; cr = __v; __v }; { let __v: *mut msm_vidc_input_cr_data = { {
}
(((((((((*(cr)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; dummy_cr = __v; __v } };
        let mut __kf_first_14: bool = true;
        '__kf_loop_14: loop {
            if __kf_first_14 { __kf_first_14 = false; } else { { { let __v: *mut msm_vidc_input_cr_data = dummy_cr; cr = __v; __v }; { let __v: *mut msm_vidc_input_cr_data = { {
}
(((((((((*(dummy_cr)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_input_cr_data) }; dummy_cr = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(cr)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).enc_input_crs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_14; }
            list_del((((&raw mut (*(cr)).list)) as *mut list_head));
            vfree(((cr) as *const core::ffi::c_void));
        }
    }
    {
        { { let __v: *mut msm_vidc_fence = { {
}
((((((((*((((&raw mut (*(inst)).fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } };
        let mut __kf_first_15: bool = true;
        '__kf_loop_15: loop {
            if __kf_first_15 { __kf_first_15 = false; } else { { { let __v: *mut msm_vidc_fence = dummy_fence; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(dummy_fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fence)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_15; }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: destroying fence %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_destroy_buffers\0".as_ptr()) as *const u8), (((&raw mut (*(fence)).name)) as *mut u8)) };
                }
            }
            (if ((((!(core).is_null()) && (!((*(core)).fence_ops).is_null()))) && (((*((*(core)).fence_ops)).fence_destroy).is_some())) { { (((*((*(core)).fence_ops)).fence_destroy).unwrap_unchecked())(inst, (*(fence)).fence_id); } } else { { (0 as i32); } });
        }
    }
    msm_vidc_pools_deinit(inst);
}

// source line 4715
unsafe extern "C" fn msm_vidc_close_helper(mut kref: *mut kref) {
    let mut inst: *mut msm_vidc_inst = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((256 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_close_helper\0".as_ptr()) as *const u8)) };
        }
    }
    msm_vidc_debugfs_deinit_inst(inst);
    msm_vidc_fence_deinit(inst);
    if is_decode_session(inst) {
        msm_vdec_inst_deinit(inst);
    } else {
        if is_encode_session(inst) {
            msm_venc_inst_deinit(inst);
        }
    }
    inst_lock(inst, ((b"msm_vidc_close_helper\0".as_ptr()) as *const u8));
    msm_vidc_vb2_queue_deinit(inst);
    msm_vidc_v4l2_fh_deinit(inst);
    inst_unlock(inst, ((b"msm_vidc_close_helper\0".as_ptr()) as *const u8));
    destroy_workqueue((*(inst)).workq);
    msm_vidc_destroy_buffers(inst);
    msm_vidc_remove_session(inst);
    msm_vidc_remove_dangling_session(inst);
    mutex_destroy((((&raw mut (*(inst)).client_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(inst)).ctx_q_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(inst)).lock)) as *mut mutex));
    vfree(((inst) as *const core::ffi::c_void));
}

// source line 4750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_inst_ref_locked(mut inst: *mut msm_vidc_inst) -> *mut msm_vidc_inst {
    return (if (kref_get_unless_zero((((&raw mut (*(inst)).kref)) as *mut kref))) != 0 { inst } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst) });
}

// source line 4755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_inst_ref(mut core: *mut msm_vidc_core, mut instance: *mut msm_vidc_inst) -> *mut msm_vidc_inst {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut matches: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((inst) == (instance)) {
                matches = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    inst = (if (((matches) as i32)) != 0 { get_inst_ref_locked(inst) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst) });
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return inst;
}

// source line 4773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_inst(mut core: *mut msm_vidc_core, mut session_id: u32) -> *mut msm_vidc_inst {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut matches: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(inst)).session_id) == (session_id)) {
                matches = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    inst = (if (((matches) as i32)) != 0 { get_inst_ref_locked(inst) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst) });
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
    return inst;
}

// source line 4791
#[unsafe(no_mangle)]
pub unsafe extern "C" fn put_inst(mut inst: *mut msm_vidc_inst) {
    kref_put((((&raw mut (*(inst)).kref)) as *mut kref), Some(msm_vidc_close_helper));
}

// source line 4796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_lock(mut core: *mut msm_vidc_core, mut function: *const u8) {
    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
}

// source line 4801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_unlock(mut core: *mut msm_vidc_core, mut function: *const u8) {
    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
}

// source line 4806
#[unsafe(no_mangle)]
pub unsafe extern "C" fn inst_lock(mut inst: *mut msm_vidc_inst, mut function: *const u8) {
    mutex_lock((((&raw mut (*(inst)).lock)) as *mut mutex));
}

// source line 4811
#[unsafe(no_mangle)]
pub unsafe extern "C" fn inst_unlock(mut inst: *mut msm_vidc_inst, mut function: *const u8) {
    mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
}

// source line 4816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn client_lock(mut inst: *mut msm_vidc_inst, mut function: *const u8) {
    mutex_lock((((&raw mut (*(inst)).client_lock)) as *mut mutex));
}

// source line 4821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn client_unlock(mut inst: *mut msm_vidc_inst, mut function: *const u8) {
    mutex_unlock((((&raw mut (*(inst)).client_lock)) as *mut mutex));
}

// source line 4826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_bitstream_buffer_size(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if is_decode_session(inst) {
        fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (((*(fmt)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32));
    }
    return (0 as i32);
}

// source line 4842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_meta_port_settings(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((2 as i32)) as isize))) as *mut v4l2_format);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((3 as i32)) as u32)) } else { (0 as i32) })) as u32));
    (((*(inst)).buffers).input_meta).min_count = (((*(inst)).buffers).input).min_count;
    (((*(inst)).buffers).input_meta).extra_count = (((*(inst)).buffers).input).extra_count;
    (((*(inst)).buffers).input_meta).actual_count = (((*(inst)).buffers).input).actual_count;
    (((*(inst)).buffers).input_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
    fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((3 as i32)) as isize))) as *mut v4l2_format);
    core::ptr::write_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *mut u32, (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).buffer_size).is_some())) { (((*((*(core)).session_ops)).buffer_size).unwrap_unchecked())(inst, (((4 as i32)) as u32)) } else { (0 as i32) })) as u32));
    (((*(inst)).buffers).output_meta).min_count = (((*(inst)).buffers).output).min_count;
    (((*(inst)).buffers).output_meta).extra_count = (((*(inst)).buffers).output).extra_count;
    (((*(inst)).buffers).output_meta).actual_count = (((*(inst)).buffers).output).actual_count;
    (((*(inst)).buffers).output_meta).size = core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).meta).buffersize)) as *const u32);
    return (0 as i32);
}

// source line 4873
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_buffer_count(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    match ((port) as i128) {
        0 => '__kf_sw_1: {
            (((*(inst)).buffers).input).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
            (((*(inst)).buffers).input).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((1 as i32)) as u32)) } else { (0 as i32) })) as u32);
            if (((((*(inst)).buffers).input).actual_count) < ((((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count)))) {
                (((*(inst)).buffers).input).actual_count = (((((*(inst)).buffers).input).min_count).wrapping_add((((*(inst)).buffers).input).extra_count));
            }
            if is_input_meta_enabled(inst) {
                (((*(inst)).buffers).input_meta).min_count = (((*(inst)).buffers).input).min_count;
                (((*(inst)).buffers).input_meta).extra_count = (((*(inst)).buffers).input).extra_count;
                (((*(inst)).buffers).input_meta).actual_count = (((*(inst)).buffers).input).actual_count;
            } else {
                (((*(inst)).buffers).input_meta).min_count = (0 as u32);
                (((*(inst)).buffers).input_meta).extra_count = (0 as u32);
                (((*(inst)).buffers).input_meta).actual_count = (0 as u32);
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type:  INPUT, count: min %u, extra %u, actual %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_buffer_count\0".as_ptr()) as *const u8), (((*(inst)).buffers).input).min_count, (((*(inst)).buffers).input).extra_count, (((*(inst)).buffers).input).actual_count) };
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (!((vb2_queue::__bf_get_streaming(((((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q) as *const vb2_queue))) != 0)) {
                (((*(inst)).buffers).output).min_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).min_count).is_some())) { (((*((*(core)).session_ops)).min_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
            }
            (((*(inst)).buffers).output).extra_count = (((if ((((!(core).is_null()) && (!((*(core)).session_ops).is_null()))) && (((*((*(core)).session_ops)).extra_count).is_some())) { (((*((*(core)).session_ops)).extra_count).unwrap_unchecked())(inst, (((2 as i32)) as u32)) } else { (0 as i32) })) as u32);
            if (((((*(inst)).buffers).output).actual_count) < ((((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count)))) {
                (((*(inst)).buffers).output).actual_count = (((((*(inst)).buffers).output).min_count).wrapping_add((((*(inst)).buffers).output).extra_count));
            }
            if is_output_meta_enabled(inst) {
                (((*(inst)).buffers).output_meta).min_count = (((*(inst)).buffers).output).min_count;
                (((*(inst)).buffers).output_meta).extra_count = (((*(inst)).buffers).output).extra_count;
                (((*(inst)).buffers).output_meta).actual_count = (((*(inst)).buffers).output).actual_count;
            } else {
                (((*(inst)).buffers).output_meta).min_count = (0 as u32);
                (((*(inst)).buffers).output_meta).extra_count = (0 as u32);
                (((*(inst)).buffers).output_meta).actual_count = (0 as u32);
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type: OUTPUT, count: min %u, extra %u, actual %u\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_update_buffer_count\0".as_ptr()) as *const u8), (((*(inst)).buffers).output).min_count, (((*(inst)).buffers).output).extra_count, (((*(inst)).buffers).output).actual_count) };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s unknown port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_update_buffer_count\0".as_ptr()) as *const u8), port) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        },
    }
    return (0 as i32);
}

// source line 4947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_schedule_core_deinit(mut core: *mut msm_vidc_core) {
    if (!((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((24 as i32)) as isize))).value) != 0)) {
        return;
    }
    cancel_delayed_work((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work));
    schedule_delayed_work((((&raw mut (*(core)).fw_unload_work)) as *mut delayed_work), msecs_to_jiffies(((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value) as u32)));
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: firmware unload delayed by %llu ms\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((25 as i32)) as isize))).value) };
        }
    }
    return;
}

// source line 4963
unsafe extern "C" fn get_codec_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            return ((b" avc\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"hevc\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b" vp9\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b" av1\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"heic\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"....\0".as_ptr()) as *const u8);
}

// source line 4976
unsafe extern "C" fn get_domain_str(mut r#type: u32) -> *const u8 {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            return ((b"E\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"D\0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b".\0".as_ptr()) as *const u8);
}

// source line 4986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_debug_str(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut sid: u32 = 0 as u32;
    let mut client_id: i32 = ((1 as i32)).wrapping_neg();
    let mut codec: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut domain: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: Invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_update_debug_str\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client_id = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((95 as i32)) as isize))).value) as i32);
    sid = (*(inst)).session_id;
    codec = get_codec_str((*(inst)).codec);
    domain = get_domain_str((*(inst)).domain);
    if ((client_id) != (((1 as i32)).wrapping_neg())) {
        snprintf((((&raw mut (*(inst)).debug_str)) as *mut u8), (24u64), ((b"%08x: %s%s_%d\0".as_ptr()) as *const u8), sid, codec, domain, client_id);
    } else {
        snprintf((((&raw mut (*(inst)).debug_str)) as *mut u8), (24u64), ((b"%08x: %s%s\0".as_ptr()) as *const u8), sid, codec, domain);
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: sid: %08x, codec: %s, domain: %s, final: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_update_debug_str\0".as_ptr()) as *const u8), sid, codec, domain, (((&raw mut (*(inst)).debug_str)) as *mut u8)) };
        }
    }
    return (0 as i32);
}

// source line 5016
unsafe extern "C" fn msm_vidc_print_running_instances_info(mut core: *mut msm_vidc_core) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut height: u32 = 0 as u32;
    let mut width: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut orate: u32 = 0 as u32;
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut out_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut inp_f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut prop: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Print all running instances\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8)) };
        }
    }
    {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %6s | %6s | %5s | %5s | %5s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"width\0".as_ptr()) as *mut u8), ((b"height\0".as_ptr()) as *mut u8), ((b"fps\0".as_ptr()) as *mut u8), ((b"orate\0".as_ptr()) as *mut u8), ((b"prop\0".as_ptr()) as *mut u8)) };
        }
    }
    core_lock(core, ((b"msm_vidc_print_running_instances_info\0".as_ptr()) as *const u8));
    {
        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; inst = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            out_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
            inp_f = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
            cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
            memset((((((&raw mut (prop))) as *mut [u8; 64])) as *mut core::ffi::c_void), (0 as i32), (64u64));
            width = { let mut __UNIQUE_ID_x__734: u32 = core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).width)) as *const u32);
let mut __UNIQUE_ID_y__735: u32 = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).width)) as *const u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__734) > (__UNIQUE_ID_y__735)) { __UNIQUE_ID_x__734 } else { __UNIQUE_ID_y__735 }) };
            height = { let mut __UNIQUE_ID_x__737: u32 = core::ptr::read_unaligned(((&raw mut (((*(out_f)).fmt).pix_mp).height)) as *const u32);
let mut __UNIQUE_ID_y__738: u32 = core::ptr::read_unaligned(((&raw mut (((*(inp_f)).fmt).pix_mp).height)) as *const u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__737) > (__UNIQUE_ID_y__738)) { __UNIQUE_ID_x__737 } else { __UNIQUE_ID_y__738 }) };
            fps = ((((((*(cap).wrapping_offset(((84 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
            orate = ((((((*(cap).wrapping_offset(((85 as i32)) as isize))).value) >> (((16 as i32)) as u32))) as u32);
            if is_realtime_session(inst) {
                strlcat((((&raw mut (prop))) as *mut u8), ((b"RT \0".as_ptr()) as *const u8), (64u64));
            } else {
                strlcat((((&raw mut (prop))) as *mut u8), ((b"NRT\0".as_ptr()) as *const u8), (64u64));
            }
            if is_thumbnail_session(inst) {
                strlcat((((&raw mut (prop))) as *mut u8), ((b"+THUMB\0".as_ptr()) as *const u8), (64u64));
            }
            if is_image_session(inst) {
                strlcat((((&raw mut (prop))) as *mut u8), ((b"+IMAGE\0".as_ptr()) as *const u8), (64u64));
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %6u | %6u | %5u | %5u | %5s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), width, height, fps, orate, (((&raw mut (prop))) as *mut u8)) };
                }
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_print_running_instances_info\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 5058
unsafe extern "C" fn msm_vidc_get_inst_load(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut mbpf: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut input_rate: u32 = 0 as u32;
    let mut timestamp_rate: u32 = 0 as u32;
    let mut operating_rate: u32 = 0 as u32;
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_get_inst_load\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mbpf = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    fps = ((msm_vidc_get_frame_rate(inst)) as u32);
    if is_decode_session(inst) {
        input_rate = ((msm_vidc_get_input_rate(inst)) as u32);
        timestamp_rate = ((msm_vidc_get_timestamp_rate(inst)) as u32);
        operating_rate = ((msm_vidc_get_operating_rate(inst)) as u32);
        fps = { let mut __UNIQUE_ID_x__740: u32 = fps;
let mut __UNIQUE_ID_y__741: u32 = operating_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__740) > (__UNIQUE_ID_y__741)) { __UNIQUE_ID_x__740 } else { __UNIQUE_ID_y__741 }) };
        fps = { let mut __UNIQUE_ID_x__743: u32 = fps;
let mut __UNIQUE_ID_y__744: u32 = input_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__743) > (__UNIQUE_ID_y__744)) { __UNIQUE_ID_x__743 } else { __UNIQUE_ID_y__744 }) };
        fps = { let mut __UNIQUE_ID_x__746: u32 = fps;
let mut __UNIQUE_ID_y__747: u32 = timestamp_rate;
{
    {
    }
}
(if ((__UNIQUE_ID_x__746) > (__UNIQUE_ID_y__747)) { __UNIQUE_ID_x__746 } else { __UNIQUE_ID_y__747 }) };
    }
    return ((((mbpf).wrapping_mul(fps))) as i32);
}

// source line 5088
unsafe extern "C" fn msm_vidc_ignore_session_load(mut inst: *mut msm_vidc_inst) -> bool {
    if (((((((!(is_realtime_session(inst)))) || ((((is_thumbnail_session(inst)) as i32)) != 0))) || ((((is_image_session(inst)) as i32)) != 0))) || ((((is_session_error(inst)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_check_core_mbps(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut mbps: u64 = (0 as u64);
    let mut total_mbps: u64 = (0 as u64);
    let mut enc_mbps: u64 = (0 as u64);
    let mut critical_mbps: u64 = (0 as u64);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut instance: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if msm_vidc_ignore_session_load(inst) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: skip mbps check due to NRT %d, TH %d, IMG %d, error session %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), (((!(is_realtime_session(inst)))) as i32), ((is_thumbnail_session(inst)) as i32), ((is_image_session(inst)) as i32), ((is_session_error(inst)) as i32)) };
            }
        }
        return (0 as i32);
    }
    core_lock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
    {
        instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if is_critical_priority_session(instance) {
                { let __old = critical_mbps; let __nv = __old.wrapping_add(((msm_vidc_get_inst_load(instance)) as u64)); critical_mbps = __nv; __nv };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
    if ((critical_mbps) > (((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value) as u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Hardware overloaded with critical sessions. needed %llu, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), critical_mbps, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    core_lock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
    {
        instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if msm_vidc_ignore_session_load(instance) {
                continue '__kf_loop_2;
            }
            mbps = ((msm_vidc_get_inst_load(instance)) as u64);
            { let __old = total_mbps; let __nv = __old.wrapping_add(mbps); total_mbps = __nv; __nv };
            if is_encode_session(instance) {
                { let __old = enc_mbps; let __nv = __old.wrapping_add(mbps); enc_mbps = __nv; __nv };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
    if is_encode_session(inst) {
        if ((enc_mbps) > (msm_vidc_max_enc_mbps(core))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Hardware overloaded. needed %llu, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), enc_mbps, msm_vidc_max_enc_mbps(core)) };
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        if ((total_mbps) > (((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value) as u64))) {
            core_lock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
            {
                instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (((((is_decode_session(instance)) as i32)) != 0) && ((((is_realtime_session(instance)) as i32)) != 0)) {
                        (*(instance)).adjust_priority = (((1 as i32)) as u32);
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: pending adjust priority by %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), (*(instance)).adjust_priority) };
                            }
                        }
                    }
                }
            }
            core_unlock(core, ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8));
        }
    } else {
        if is_decode_session(inst) {
            if ((total_mbps) > (((((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value) as u64))) {
                (*(inst)).adjust_priority = (((1 as i32)) as u32);
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: pending adjust priority by %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), (*(inst)).adjust_priority) };
                    }
                }
            }
        }
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: HW load needed %llu is within max %llu\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbps\0".as_ptr()) as *const u8), total_mbps, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value) };
        }
    }
    return (0 as i32);
}

// source line 5183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_check_core_mbpf(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut video_mbpf: u32 = (0 as u32);
    let mut image_mbpf: u32 = (0 as u32);
    let mut video_rt_mbpf: u32 = (0 as u32);
    let mut critical_mbpf: u32 = (0 as u32);
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut instance: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    {
        instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if is_critical_priority_session(instance) {
                { let __old = critical_mbpf; let __nv = __old.wrapping_add(((msm_vidc_get_mbs_per_frame(instance)) as u32)); critical_mbpf = __nv; __nv };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    if ((((critical_mbpf) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((11 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Hardware overloaded with critical sessions. needed %u, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8), critical_mbpf, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((11 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    core_lock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    {
        instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if is_thumbnail_session(instance) {
                continue '__kf_loop_2;
            }
            if is_image_session(instance) {
                { let __old = image_mbpf; let __nv = __old.wrapping_add(((msm_vidc_get_mbs_per_frame(instance)) as u32)); image_mbpf = __nv; __nv };
            } else {
                { let __old = video_mbpf; let __nv = __old.wrapping_add(((msm_vidc_get_mbs_per_frame(instance)) as u32)); video_mbpf = __nv; __nv };
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    if ((((video_mbpf) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((11 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: video overloaded. needed %u, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8), video_mbpf, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((11 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if ((((image_mbpf) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((13 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: image overloaded. needed %u, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8), image_mbpf, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((13 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    core_lock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    {
        instance = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(instance)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; instance = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(instance)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if msm_vidc_ignore_session_load(instance) {
                continue '__kf_loop_3;
            }
            { let __old = video_rt_mbpf; let __nv = __old.wrapping_add(((msm_vidc_get_mbs_per_frame(instance)) as u32)); video_rt_mbpf = __nv; __nv };
        }
    }
    core_unlock(core, ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8));
    if ((((video_rt_mbpf) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((10 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: real-time video overloaded. needed %u, max %llu\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_core_mbpf\0".as_ptr()) as *const u8), video_rt_mbpf, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((10 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5249
unsafe extern "C" fn msm_vidc_check_inst_mbpf(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut mbpf: u32 = (0 as u32);
    let mut max_mbpf: u32 = (0 as u32);
    let mut cap: *mut msm_vidc_inst_cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
    if is_secure_session(inst) {
        max_mbpf = ((((*(cap).wrapping_offset(((83 as i32)) as isize))).max) as u32);
    } else {
        if (((((is_encode_session(inst)) as i32)) != 0) && ((((*(cap).wrapping_offset(((111 as i32)) as isize))).value) != 0)) {
            max_mbpf = ((((*(cap).wrapping_offset(((82 as i32)) as isize))).max) as u32);
        } else {
            max_mbpf = ((((*(cap).wrapping_offset(((79 as i32)) as isize))).max) as u32);
        }
    }
    mbpf = ((msm_vidc_get_mbs_per_frame(inst)) as u32);
    if ((mbpf) > (max_mbpf)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: session overloaded. needed %u, max %u\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_inst_mbpf\0".as_ptr()) as *const u8), mbpf, max_mbpf) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_max_bitrate(mut inst: *mut msm_vidc_inst) -> u32 {
    let mut max_bitrate: u32 = (((2147483647 as i32)) as u32);
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((61 as i32)) as isize))).value) != 0 {
        max_bitrate = { let mut __UNIQUE_ID_x__749: u32 = max_bitrate;
let mut __UNIQUE_ID_y__750: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((176 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__749) < (__UNIQUE_ID_y__750)) { __UNIQUE_ID_x__749 } else { __UNIQUE_ID_y__750 }) };
    }
    if (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((64 as i32)) as isize))).value) != 0 {
        max_bitrate = { let mut __UNIQUE_ID_x__752: u32 = max_bitrate;
let mut __UNIQUE_ID_y__753: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((175 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__752) < (__UNIQUE_ID_y__753)) { __UNIQUE_ID_x__752 } else { __UNIQUE_ID_y__753 }) };
    }
    if (((*(inst)).codec) == ((((2 as i32)) as u32))) {
        max_bitrate = { let mut __UNIQUE_ID_x__755: u32 = max_bitrate;
let mut __UNIQUE_ID_y__756: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((173 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__755) < (__UNIQUE_ID_y__756)) { __UNIQUE_ID_x__755 } else { __UNIQUE_ID_y__756 }) };
    } else {
        if (((*(inst)).codec) == ((((1 as i32)) as u32))) {
            if ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((41 as i32)) as isize))).value) == ((0 as i64))) {
                max_bitrate = { let mut __UNIQUE_ID_x__758: u32 = max_bitrate;
let mut __UNIQUE_ID_y__759: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((174 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__758) < (__UNIQUE_ID_y__759)) { __UNIQUE_ID_x__758 } else { __UNIQUE_ID_y__759 }) };
            } else {
                max_bitrate = { let mut __UNIQUE_ID_x__761: u32 = max_bitrate;
let mut __UNIQUE_ID_y__762: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((173 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__761) < (__UNIQUE_ID_y__762)) { __UNIQUE_ID_x__761 } else { __UNIQUE_ID_y__762 }) };
            }
        }
    }
    if ((((max_bitrate) == ((((2147483647 as i32)) as u32)))) || ((!((max_bitrate) != 0)))) {
        max_bitrate = { let mut __UNIQUE_ID_x__764: u32 = max_bitrate;
let mut __UNIQUE_ID_y__765: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((60 as i32)) as isize))).max) as u32);
{
    {
    }
}
(if ((__UNIQUE_ID_x__764) < (__UNIQUE_ID_y__765)) { __UNIQUE_ID_x__764 } else { __UNIQUE_ID_y__765 }) };
    }
    return max_bitrate;
}

// source line 5304
unsafe extern "C" fn msm_vidc_allow_image_encode_session(mut inst: *mut msm_vidc_inst) -> bool {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut fmt: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    let mut min_width: u32 = 0 as u32;
    let mut min_height: u32 = 0 as u32;
    let mut max_width: u32 = 0 as u32;
    let mut max_height: u32 = 0 as u32;
    let mut pix_fmt: u32 = 0 as u32;
    let mut profile: u32 = 0 as u32;
    let mut allow: bool = false;
    '__lbl_exit: {
        allow = ((0 as i32)) != 0;
        cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
        if (!(is_image_encode_session(inst))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not an image encode session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8)) };
                }
            }
            return ((0 as i32)) != 0;
        }
        pix_fmt = ((((*(cap).wrapping_offset(((76 as i32)) as isize))).value) as u32);
        profile = ((((*(cap).wrapping_offset(((58 as i32)) as isize))).value) as u32);
        min_width = ((((*(cap).wrapping_offset(((70 as i32)) as isize))).min) as u32);
        max_width = ((((*(cap).wrapping_offset(((70 as i32)) as isize))).max) as u32);
        min_height = ((((*(cap).wrapping_offset(((73 as i32)) as isize))).min) as u32);
        max_height = ((((*(cap).wrapping_offset(((73 as i32)) as isize))).max) as u32);
        fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))) as *mut v4l2_format);
        if (((!(((((min_width) <= (core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32)))) && (((core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32)) <= (max_width))))))) || ((!(((((min_height) <= (core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32)))) && (((core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32)) <= (max_height)))))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: unsupported wxh [%u x %u], allowed [%u x %u] to [%u x %u]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32), min_width, min_height, max_width, max_height) };
                }
            }
            allow = ((0 as i32)) != 0;
            break '__lbl_exit;
        }
        allow = is_linear_yuv_colorformat(pix_fmt);
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: compressed fmt: %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), pix_fmt) };
                }
            }
            break '__lbl_exit;
        }
        fmt = (((((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((1 as i32)) as isize))) as *mut v4l2_format);
        allow = ((((core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32)) as i64)) == (((*(cap).wrapping_offset(((123 as i32)) as isize))).value));
        { let __old = allow; let __nv = (__old & (((((core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32)) as i64)) == (((*(cap).wrapping_offset(((123 as i32)) as isize))).value)))); allow = __nv; __nv };
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: output is not a grid dimension: %u x %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(fmt)).fmt).pix_mp).height)) as *const u32)) };
                }
            }
            break '__lbl_exit;
        }
        allow = ((((*(cap).wrapping_offset(((110 as i32)) as isize))).value) == ((((2 as i32)) as i64)));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: bitrate mode is not CQ: %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset(((110 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!((((*(cap).wrapping_offset(((62 as i32)) as isize))).value) != 0));
        { let __old = allow; let __nv = (__old & ((!((((*(cap).wrapping_offset(((63 as i32)) as isize))).value) != 0)))); allow = __nv; __nv };
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not all intra: gop: %llu, bframe: %llu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset(((62 as i32)) as isize))).value, ((*(cap).wrapping_offset(((63 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!((((*(cap).wrapping_offset(((37 as i32)) as isize))).value) != 0));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: time delta based rc not disabled: %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset(((37 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
        allow = (!((((*(cap).wrapping_offset(((112 as i32)) as isize))).value) != 0));
        if (!(allow)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: frame skip mode not disabled: %#llx\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8), ((*(cap).wrapping_offset(((112 as i32)) as isize))).value) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    if (!(allow)) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: current session not allowed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_allow_image_encode_session\0".as_ptr()) as *const u8)) };
        }
    }
    return allow;
    false
}

// source line 5393
unsafe extern "C" fn msm_vidc_check_resolution_supported(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut cap: *mut msm_vidc_inst_cap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst_cap);
    let mut width: u32 = (0 as u32);
    let mut height: u32 = (0 as u32);
    let mut min_width: u32 = 0 as u32;
    let mut min_height: u32 = 0 as u32;
    let mut max_width: u32 = 0 as u32;
    let mut max_height: u32 = 0 as u32;
    let mut is_interlaced: bool = ((0 as i32)) != 0;
    cap = (((((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_vidc_inst_cap);
    if is_decode_session(inst) {
        width = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32);
        height = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(inst)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32);
    } else {
        if is_encode_session(inst) {
            width = ((*(inst)).crop).width;
            height = ((*(inst)).crop).height;
        }
    }
    if is_secure_session(inst) {
        min_width = ((((*(cap).wrapping_offset(((72 as i32)) as isize))).min) as u32);
        max_width = ((((*(cap).wrapping_offset(((72 as i32)) as isize))).max) as u32);
        min_height = ((((*(cap).wrapping_offset(((75 as i32)) as isize))).min) as u32);
        max_height = ((((*(cap).wrapping_offset(((75 as i32)) as isize))).max) as u32);
    } else {
        if (((((is_encode_session(inst)) as i32)) != 0) && ((((*(cap).wrapping_offset(((111 as i32)) as isize))).value) != 0)) {
            min_width = ((((*(cap).wrapping_offset(((71 as i32)) as isize))).min) as u32);
            max_width = ((((*(cap).wrapping_offset(((71 as i32)) as isize))).max) as u32);
            min_height = ((((*(cap).wrapping_offset(((74 as i32)) as isize))).min) as u32);
            max_height = ((((*(cap).wrapping_offset(((74 as i32)) as isize))).max) as u32);
        } else {
            min_width = ((((*(cap).wrapping_offset(((70 as i32)) as isize))).min) as u32);
            max_width = ((((*(cap).wrapping_offset(((70 as i32)) as isize))).max) as u32);
            min_height = ((((*(cap).wrapping_offset(((73 as i32)) as isize))).min) as u32);
            max_height = ((((*(cap).wrapping_offset(((73 as i32)) as isize))).max) as u32);
        }
    }
    if (((((is_decode_session(inst)) as i32)) != 0) || ((((is_encode_session(inst)) as i32)) != 0)) {
        if (((!(((((min_width) <= (width))) && (((width) <= (max_width))))))) || ((!(((((min_height) <= (height))) && (((height) <= (max_height)))))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported input wxh [%u x %u], allowed range: [%u x %u] to [%u x %u]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_resolution_supported\0".as_ptr()) as *const u8), width, height, min_width, min_height, max_width, max_height) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    is_interlaced = ((((*(cap).wrapping_offset(((155 as i32)) as isize))).value) == ((((1 as i32)) as i64)));
    if (((((is_interlaced) as i32)) != 0) && (((((((width) > ((((1920 as i32)) as u32)))) || (((height) > ((((1920 as i32)) as u32)))))) || ((((({ let __a: u32 = ((((width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = ((((height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) > ((((8160 as i32)) as u32))))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported interlace wxh [%u x %u], max [%u x %u]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_resolution_supported\0".as_ptr()) as *const u8), width, height, (1920 as i32), (1920 as i32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5451
unsafe extern "C" fn msm_vidc_check_max_sessions(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut width: u32 = (0 as u32);
    let mut height: u32 = (0 as u32);
    let mut num_1080p_sessions: u32 = (0 as u32);
    let mut num_4k_sessions: u32 = (0 as u32);
    let mut num_8k_sessions: u32 = (0 as u32);
    let mut i: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    core_lock(core, ((b"msm_vidc_check_max_sessions\0".as_ptr()) as *const u8));
    {
        i = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_vidc_inst = { {
}
(((((((((*(i)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) }; i = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(i)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if is_image_session(i) {
                continue '__kf_loop_1;
            }
            if is_decode_session(i) {
                width = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(i)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).width)) as *const u32);
                height = core::ptr::read_unaligned(((&raw mut ((((*((((&raw mut (*(i)).fmts)) as *mut v4l2_format)).wrapping_offset(((0 as i32)) as isize))).fmt).pix_mp).height)) as *const u32);
            } else {
                if is_encode_session(i) {
                    width = ((*(i)).crop).width;
                    height = ((*(i)).crop).height;
                }
            }
            if res_is_greater_than(width, height, (((6144 as i32)) as u32), (((3264 as i32)) as u32)) {
                { let __old = num_8k_sessions; let __nv = __old.wrapping_add((((1 as i32)) as u32)); num_8k_sessions = __nv; __nv };
                { let __old = num_4k_sessions; let __nv = __old.wrapping_add((((2 as i32)) as u32)); num_4k_sessions = __nv; __nv };
                { let __old = num_1080p_sessions; let __nv = __old.wrapping_add((((4 as i32)) as u32)); num_1080p_sessions = __nv; __nv };
            } else {
                if res_is_greater_than(width, height, (((2880 as i32)) as u32), (((1632 as i32)) as u32)) {
                    { let __old = num_4k_sessions; let __nv = __old.wrapping_add((((1 as i32)) as u32)); num_4k_sessions = __nv; __nv };
                    { let __old = num_1080p_sessions; let __nv = __old.wrapping_add((((2 as i32)) as u32)); num_1080p_sessions = __nv; __nv };
                } else {
                    if res_is_greater_than(width, height, (((1600 as i32)) as u32), (((920 as i32)) as u32)) {
                        { let __old = num_1080p_sessions; let __nv = __old.wrapping_add((((1 as i32)) as u32)); num_1080p_sessions = __nv; __nv };
                    }
                }
            }
        }
    }
    core_unlock(core, ((b"msm_vidc_check_max_sessions\0".as_ptr()) as *const u8));
    if ((((num_8k_sessions) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((7 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: total 8k sessions %d, exceeded max limit %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_max_sessions\0".as_ptr()) as *const u8), num_8k_sessions, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((7 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if ((((num_4k_sessions) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((6 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: total 4K sessions %d, exceeded max limit %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_max_sessions\0".as_ptr()) as *const u8), num_4k_sessions, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((6 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    if ((((num_1080p_sessions) as i64)) > (((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((5 as i32)) as isize))).value)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: total 1080p sessions %d, exceeded max limit %lld\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_max_sessions\0".as_ptr()) as *const u8), num_1080p_sessions, ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((5 as i32)) as isize))).value) };
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_check_session_supported(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut allow: bool = false;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        allow = ((0 as i32)) != 0;
        rc = (0 as i32);
        if (((((is_image_session(inst)) as i32)) != 0) && ((((is_secure_session(inst)) as i32)) != 0)) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: secure image session not supported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_session_supported\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_vidc_check_core_mbps(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_check_core_mbpf(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_check_inst_mbpf(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = msm_vidc_check_resolution_supported(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        if is_image_encode_session(inst) {
            allow = msm_vidc_allow_image_encode_session(inst);
            if (!(allow)) {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
        rc = msm_vidc_check_max_sessions(inst);
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: current session not supported\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_session_supported\0".as_ptr()) as *const u8)) };
            }
        }
        msm_vidc_print_running_instances_info((((*(inst)).core) as *mut msm_vidc_core));
    }
    return rc;
    0 as i32
}

// source line 5576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_check_scaling_supported(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut iwidth: u32 = 0 as u32;
    let mut owidth: u32 = 0 as u32;
    let mut iheight: u32 = 0 as u32;
    let mut oheight: u32 = 0 as u32;
    let mut ds_factor: u32 = 0 as u32;
    if (((((is_image_session(inst)) as i32)) != 0) || ((((is_decode_session(inst)) as i32)) != 0)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Scaling is supported for encode session only\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_scaling_supported\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    if (!(is_scaling_enabled(inst))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: Scaling not enabled. skip scaling check\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_scaling_supported\0".as_ptr()) as *const u8)) };
            }
        }
        return (0 as i32);
    }
    iwidth = ((*(inst)).crop).width;
    iheight = ((*(inst)).crop).height;
    owidth = ((*(inst)).compose).width;
    oheight = ((*(inst)).compose).height;
    ds_factor = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((88 as i32)) as isize))).value) as u32);
    if ((((owidth) > (iwidth))) || (((oheight) > (iheight)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: upscale not supported: input [%u x %u], output [%u x %u]\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_scaling_supported\0".as_ptr()) as *const u8), iwidth, iheight, owidth, oheight) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((iwidth) > (((owidth).wrapping_mul(ds_factor))))) || (((iheight) > (((oheight).wrapping_mul(ds_factor)))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported ratio: input [%u x %u], output [%u x %u], ratio %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_check_scaling_supported\0".as_ptr()) as *const u8), iwidth, iheight, owidth, oheight, ds_factor) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 5619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_properties(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    static fw_query_params: [msm_vidc_fw_query_params; 3] = unsafe { { let mut __init: [msm_vidc_fw_query_params; 3] = core::mem::zeroed();
__init[0].hfi_prop_name = (((50331914 as i32)) as u32);
__init[0].port = (0 as u32);
__init[1].hfi_prop_name = (((50331915 as i32)) as u32);
__init[1].port = (0 as u32);
__init[2].hfi_prop_name = (((50331976 as i32)) as u32);
__init[2].port = (((1 as i32)) as u32);
__init } };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((3 as u64)))) { break '__kf_loop_1; }
            if is_decode_session(inst) {
                if ((((*((((&raw const (fw_query_params))) as *const msm_vidc_fw_query_params)).wrapping_offset((i) as isize))).hfi_prop_name) == ((((50331976 as i32)) as u32))) {
                    continue '__kf_loop_1;
                }
            }
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: querying fw for property %#x\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_properties\0".as_ptr()) as *const u8), ((*((((&raw const (fw_query_params))) as *const msm_vidc_fw_query_params)).wrapping_offset((i) as isize))).hfi_prop_name) };
                }
            }
            rc = venus_hfi_session_property(inst, ((*((((&raw const (fw_query_params))) as *const msm_vidc_fw_query_params)).wrapping_offset((i) as isize))).hfi_prop_name, (((11 as i32)) as u32), ((*((((&raw const (fw_query_params))) as *const msm_vidc_fw_query_params)).wrapping_offset((i) as isize))).port, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return (0 as i32);
}

// source line 5656
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_context_bank_for_region(mut core: *mut msm_vidc_core, mut region: u32) -> *mut context_bank_info {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut r#match: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut cnt: u32 = (0 as u32);
    if (((!((region) != 0))) || (((region) >= ((((6 as i32)) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Invalid region %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), region) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    }
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).context_bank_tbl_count))) { break '__kf_loop_1; }
            cb = (((((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))) as *mut context_bank_info);
            if (((*(cb)).region) == (region)) {
                r#match = cb;
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(r#match).is_null())) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cb not found for region %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), region) };
        }
    }
    return r#match;
}

// source line 5680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_get_context_bank_for_device(mut core: *mut msm_vidc_core, mut dev: *mut device) -> *mut context_bank_info {
    let mut cb: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut r#match: *mut context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut context_bank_info);
    let mut cnt: u32 = (0 as u32);
    {
        cnt = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
            if !(((cnt) < ((*(core)).context_bank_tbl_count))) { break '__kf_loop_1; }
            cb = (((((*(core)).context_bank_tbl).wrapping_offset((cnt) as isize))) as *mut context_bank_info);
            if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), (*(cb)).name)) != 0 {
                r#match = cb;
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(r#match).is_null())) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: cb not found for dev %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), dev_name(((dev) as *const device))) };
        }
    }
    return r#match;
}

