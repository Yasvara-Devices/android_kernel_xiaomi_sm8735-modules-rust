// ===========================================================================
// LAYER 1: Module Core Logic — sde_edid_parser
// Source: qcom/opensource/display-drivers/msm/sde_edid_parser.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn sde_find_edid_extension(mut edid: *mut edid, mut ext_id: i32) -> *mut u8 {
    let mut edid_ext: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    if ((((edid) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut edid)))) || (((((core::ptr::read_unaligned(((&raw mut (*(edid)).extensions)) as *const u8)) as i32)) == ((0 as i32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((core::ptr::read_unaligned(((&raw mut (*(edid)).extensions)) as *const u8)) as i32)))) { break '__kf_loop_1; }
            edid_ext = (((edid) as *mut u8)).wrapping_offset(((((128 as i32)).wrapping_mul(((i).wrapping_add((1 as i32)))))) as isize);
            if (((((*(edid_ext).wrapping_offset(((0 as i32)) as isize))) as i32)) == (ext_id)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (((core::ptr::read_unaligned(((&raw mut (*(edid)).extensions)) as *const u8)) as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return edid_ext;
}

// source line 53
unsafe extern "C" fn sde_find_cea_extension(mut edid: *mut edid) -> *mut u8 {
    return sde_find_edid_extension(edid, (2 as i32));
}

// source line 59
unsafe extern "C" fn sde_cea_db_payload_len(mut db: *const u8) -> i32 {
    return (((((*(db).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((31 as i32)));
}

// source line 65
unsafe extern "C" fn sde_cea_db_tag(mut db: *const u8) -> i32 {
    return (((((*(db).wrapping_offset(((0 as i32)) as isize))) as i32)) >> (((5 as i32)) as u32));
}

// source line 71
unsafe extern "C" fn sde_cea_revision(mut cea: *const u8) -> i32 {
    return (((*(cea).wrapping_offset(((1 as i32)) as isize))) as i32);
}

// source line 77
unsafe extern "C" fn sde_cea_db_offsets(mut cea: *const u8, mut start: *mut i32, mut end: *mut i32) -> i32 {
    (*(start)) = (4 as i32);
    (*(end)) = (((*(cea).wrapping_offset(((2 as i32)) as isize))) as i32);
    if (((*(end))) == ((0 as i32))) {
        (*(end)) = (127 as i32);
    }
    if (((((*(end))) < ((4 as i32)))) || ((((*(end))) > ((127 as i32))))) {
        return ((34 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 94
unsafe extern "C" fn sde_cea_db_is_hdmi_vsdb(mut db: *const u8) -> bool {
    let mut hdmi_id: i32 = 0 as i32;
    if ((sde_cea_db_tag(db)) != ((3 as i32))) {
        return ((0 as i32)) != 0;
    }
    if ((sde_cea_db_payload_len(db)) < ((6 as i32))) {
        return ((0 as i32)) != 0;
    }
    hdmi_id = (((((((*(db).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(db).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))));
    return ((hdmi_id) == ((3075 as i32)));
}

// source line 109
unsafe extern "C" fn sde_cea_db_is_hdmi_hf_vsdb(mut db: *const u8) -> bool {
    let mut hdmi_id: i32 = 0 as i32;
    if ((sde_cea_db_tag(db)) != ((3 as i32))) {
        return ((0 as i32)) != 0;
    }
    if ((sde_cea_db_payload_len(db)) < ((7 as i32))) {
        return ((0 as i32)) != 0;
    }
    hdmi_id = (((((((*(db).wrapping_offset(((1 as i32)) as isize))) as i32)) | ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(db).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))));
    return ((hdmi_id) == ((12869080 as i32)));
}

// source line 124
unsafe extern "C" fn _sde_edid_find_block(mut in_buf: *const u8, mut start_offset: u32, mut r#type: u8, mut len: *mut u8) -> *const u8 {
    let mut offset: u32 = start_offset;
    let mut dbc_offset: u32 = (((*(in_buf).wrapping_offset(((2 as i32)) as isize))) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"_sde_edid_find_block\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if ((((dbc_offset) == ((0 as u32)))) || (((dbc_offset) == ((((4 as i32)) as u32))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"EDID: no DTD or non-DTD data present\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    '__kf_loop_1: while ((offset) < (dbc_offset)) {
        let mut block_len: u8 = (((((((*(in_buf).wrapping_offset((offset) as isize))) as i32)) & ((31 as i32)))) as u8);
        if ((((((offset).wrapping_add(((block_len) as u32)))) <= (dbc_offset))) && ((((((((*(in_buf).wrapping_offset((offset) as isize))) as i32)) >> (((5 as i32)) as u32))) == (((r#type) as i32))))) {
            (*(len)) = block_len;
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"block=%d found @ 0x%x w/ len=%d\n\0".as_ptr()) as *const u8), ((r#type) as i32), offset, ((block_len) as i32));
                } else {
                    (0 as i32);
                }
            }
            return (in_buf).wrapping_offset((offset) as isize);
        }
        { let __old = offset; let __nv = __old.wrapping_add((((((1 as i32)).wrapping_add(((block_len) as i32)))) as u32)); offset = __nv; __nv };
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
}

// source line 161
unsafe extern "C" fn sde_edid_extract_vendor_id(mut edid_ctrl: *mut sde_edid_ctrl) {
    let mut vendor_id: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut id_codes: u32 = 0 as u32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"sde_edid_extract_vendor_id\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (!(!(edid_ctrl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid input\n\0".as_ptr()) as *const u8), ((b"sde_edid_extract_vendor_id\0".as_ptr()) as *const u8), (168 as i32), ((b"sde_edid_extract_vendor_id\0".as_ptr()) as *const u8)) };
        return;
    }
    vendor_id = (((&raw mut (*(edid_ctrl)).vendor_id)) as *mut u8);
    id_codes = (((((((*((((&raw mut (*((*(edid_ctrl)).edid)).mfg_id)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))).wrapping_add((((*((((&raw mut (*((*(edid_ctrl)).edid)).mfg_id)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)));
    (*(vendor_id).wrapping_offset(((0 as i32)) as isize)) = (((((((64 as i32)) as u32)).wrapping_add(((((id_codes) >> (((10 as i32)) as u32))) & ((((31 as i32)) as u32)))))) as u8);
    (*(vendor_id).wrapping_offset(((1 as i32)) as isize)) = (((((((64 as i32)) as u32)).wrapping_add(((((id_codes) >> (((5 as i32)) as u32))) & ((((31 as i32)) as u32)))))) as u8);
    (*(vendor_id).wrapping_offset(((2 as i32)) as isize)) = (((((((64 as i32)) as u32)).wrapping_add(((id_codes) & ((((31 as i32)) as u32)))))) as u8);
    (*(vendor_id).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"vendor id is %s \0".as_ptr()) as *const u8), vendor_id);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\0".as_ptr()) as *const u8), ((b"sde_edid_extract_vendor_id\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 184
unsafe extern "C" fn _sde_edid_extract_audio_data_blocks(mut edid_ctrl: *mut sde_edid_ctrl) {
    let mut len: u8 = (0 as u8);
    let mut adb_max: u8 = (0 as u8);
    let mut adb: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut offset: u32 = (((4 as i32)) as u32);
    let mut cea: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(edid_ctrl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid edid_ctrl\n\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_audio_data_blocks\0".as_ptr()) as *const u8), (194 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_audio_data_blocks\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    cea = sde_find_cea_extension((*(edid_ctrl)).edid);
    if (!(!(cea).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"CEA extension not found\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    (*(edid_ctrl)).adb_size = (0 as i32);
    memset((((((&raw mut (*(edid_ctrl)).audio_data_block)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (150u64));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            len = (0 as u8);
            adb = _sde_edid_find_block(((cea) as *const u8), offset, (((1 as i32)) as u8), (((&raw mut (len))) as *mut u8));
            if ((((adb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) || (((((((len) as i32)) > ((30 as i32)))) || (((((adb_max) as i32)) >= ((5 as i32))))))) {
                if (!(((*(edid_ctrl)).adb_size) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"No/Invalid Audio Data Block\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    return;
                }
                break '__kf_dw_1;
            }
            memcpy(((((((&raw mut (*(edid_ctrl)).audio_data_block)) as *mut u8)).wrapping_offset(((*(edid_ctrl)).adb_size) as isize)) as *mut core::ffi::c_void), (((adb).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((len) as u64));
            offset = ((((((((((((adb) as usize as isize).wrapping_sub((cea) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add((((1 as i32)) as i64)))).wrapping_add(((len) as i64)))) as u32);
            { let __lp = ((&raw mut (*(edid_ctrl)).adb_size)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i32)); *__lp = __nv; __nv };
            { let __old = adb_max; let __nv = (__old).wrapping_add(1); adb_max = __nv; __old };
        }
        if !(!(adb).is_null()) { break '__kf_loop_1; }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_audio_data_blocks\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 234
unsafe extern "C" fn sde_edid_parse_hdr_plus_info(mut connector: *mut drm_connector, mut db: *const u8) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(c_conn)).hdr_plus_app_ver = (((((((*(db).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((3 as i32)))) as u8);
}

// source line 243
unsafe extern "C" fn sde_edid_parse_vsvdb_info(mut connector: *mut drm_connector, mut db: *const u8) {
    let mut db_len: u8 = (0 as u8);
    let mut ieee_code: u32 = (0 as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\n\0".as_ptr()) as *const u8), ((b"sde_edid_parse_vsvdb_info\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    db_len = ((sde_cea_db_payload_len(db)) as u8);
    if ((((db_len) as i32)) < ((5 as i32))) {
        return;
    }
    ieee_code = (((((((((*(db).wrapping_offset(((2 as i32)) as isize))) as i32)) | ((((((*(db).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((((*(db).wrapping_offset(((4 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) as u32);
    if ((ieee_code) == ((((9471115 as i32)) as u32))) {
        sde_edid_parse_hdr_plus_info(connector, db);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\n\0".as_ptr()) as *const u8), ((b"sde_edid_parse_vsvdb_info\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 265
unsafe extern "C" fn sde_edid_is_luminance_value_present(mut block_length: u32, mut value: u32) -> bool {
    return ((((block_length) > ((((3 as i32)) as u32)))) && (((value) <= (block_length))));
}

// source line 279
unsafe extern "C" fn sde_edid_parse_hdr_db(mut connector: *mut drm_connector, mut db: *const u8) {
    let mut len: u8 = (0 as u8);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(db).is_null())) {
        return;
    }
    len = (((((((*(db).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((31 as i32)))) as u8);
    (*(c_conn)).hdr_eotf = (((((((*(db).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((63 as i32)))) as u32);
    (*(c_conn)).hdr_metadata_type_one = ((((((*(db).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0;
    if sde_edid_is_luminance_value_present(((len) as u32), (((4 as i32)) as u32)) {
        (*(c_conn)).hdr_max_luminance = (((*(db).wrapping_offset(((4 as i32)) as isize))) as u32);
    }
    if sde_edid_is_luminance_value_present(((len) as u32), (((5 as i32)) as u32)) {
        (*(c_conn)).hdr_avg_luminance = (((*(db).wrapping_offset(((5 as i32)) as isize))) as u32);
    }
    if sde_edid_is_luminance_value_present(((len) as u32), (((6 as i32)) as u32)) {
        (*(c_conn)).hdr_min_luminance = (((*(db).wrapping_offset(((6 as i32)) as isize))) as u32);
    }
    (*(c_conn)).hdr_supported = ((1 as i32)) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"HDR electro-optical %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_eotf);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"metadata desc 1 %d\n\0".as_ptr()) as *const u8), (((*(c_conn)).hdr_metadata_type_one) as i32));
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"max luminance %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_max_luminance);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"avg luminance %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_avg_luminance);
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"min luminance %d\n\0".as_ptr()) as *const u8), (*(c_conn)).hdr_min_luminance);
        } else {
            (0 as i32);
        }
    }
}

// source line 326
unsafe extern "C" fn sde_parse_clrmetry_db(mut connector: *mut drm_connector, mut db: *const u8) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(db).is_null())) {
        __drm_err(((b"invalid db\n\0".as_ptr()) as *const u8));
        return;
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((4 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((8 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((16 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((32 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((64 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((128 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(db).wrapping_offset(((3 as i32)) as isize))) as u64)) & ((128 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(c_conn)).color_enc_fmt)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((2 as i32)) as u32), ((b"colorimetry fmts = 0x%x\n\0".as_ptr()) as *const u8), (*(c_conn)).color_enc_fmt);
}

// source line 376
unsafe extern "C" fn sde_edid_parse_extended_blk_info(mut connector: *mut drm_connector, mut edid: *mut edid) {
    let mut cea: *const u8 = ((sde_find_cea_extension(edid)) as *const u8);
    let mut db: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    if ((!(cea).is_null()) && (((sde_cea_revision(cea)) >= ((3 as i32))))) {
        let mut i: i32 = 0 as i32;
        let mut start: i32 = 0 as i32;
        let mut end: i32 = 0 as i32;
        if (sde_cea_db_offsets(cea, (((&raw mut (start))) as *mut i32), (((&raw mut (end))) as *mut i32))) != 0 {
            return;
        }
        {
            i = start;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add(((sde_cea_db_payload_len(((((cea).wrapping_offset((i) as isize))) as *const u8))).wrapping_add((1 as i32)))); i = __nv; __nv }; }
                if !(((((i) < (end))) && (((((i).wrapping_add(sde_cea_db_payload_len(((((cea).wrapping_offset((i) as isize))) as *const u8))))) < (end))))) { break '__kf_loop_1; }
                db = ((((cea).wrapping_offset((i) as isize))) as *const u8);
                if ((sde_cea_db_tag(db)) == ((7 as i32))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found ext tag block = %d\n\0".as_ptr()) as *const u8), (((*(db).wrapping_offset(((1 as i32)) as isize))) as i32));
                        } else {
                            (0 as i32);
                        }
                    }
                    match (((((*(db).wrapping_offset(((1 as i32)) as isize))) as i32)) as i128) {
                        1 => '__kf_sw_2: {
                            sde_edid_parse_vsvdb_info(connector, db);
                            break '__kf_sw_2;
                        },
                        6 => '__kf_sw_2: {
                            sde_edid_parse_hdr_db(connector, db);
                            break '__kf_sw_2;
                        },
                        5 => '__kf_sw_2: {
                            sde_parse_clrmetry_db(connector, db);
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                }
            }
        }
    }
}

// source line 413
unsafe extern "C" fn _sde_edid_extract_speaker_allocation_data(mut edid_ctrl: *mut sde_edid_ctrl) {
    let mut len: u8 = 0 as u8;
    let mut sadb: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cea: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(edid_ctrl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid edid_ctrl\n\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_speaker_allocation_data\0".as_ptr()) as *const u8), (421 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_speaker_allocation_data\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    cea = sde_find_cea_extension((*(edid_ctrl)).edid);
    if (!(!(cea).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"CEA extension not found\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sadb = _sde_edid_find_block(((cea) as *const u8), (((4 as i32)) as u32), (((4 as i32)) as u8), (((&raw mut (len))) as *mut u8));
    if ((((sadb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) || (((((len) as i32)) != ((3 as i32))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"No/Invalid Speaker Allocation Data Block\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    memcpy((((((&raw mut (*(edid_ctrl)).spkr_alloc_data_block)) as *mut u8)) as *mut core::ffi::c_void), (((sadb).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((len) as u64));
    (*(edid_ctrl)).sadb_size = ((len) as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"speaker alloc data SP byte = %08x %s%s%s%s%s%s%s\n\0".as_ptr()) as *const u8), (((*(sadb).wrapping_offset(((1 as i32)) as isize))) as i32), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0 { ((b"FL/FR,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((2 as u64)))) != 0 { ((b"LFE,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((4 as u64)))) != 0 { ((b"FC,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((8 as u64)))) != 0 { ((b"RL/RR,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((16 as u64)))) != 0 { ((b"RC,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((32 as u64)))) != 0 { ((b"FLC/FRC,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((((((*(sadb).wrapping_offset(((1 as i32)) as isize))) as u64)) & ((64 as u64)))) != 0 { ((b"RLC/RRC,\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_speaker_allocation_data\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_edid_init() -> *mut sde_edid_ctrl {
    let mut edid_ctrl: *mut sde_edid_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_edid_ctrl);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\n\0".as_ptr()) as *const u8), ((b"sde_edid_init\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    edid_ctrl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((216u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((216u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_edid_ctrl);
    if (!(!(edid_ctrl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]edid_ctrl alloc failed\n\0".as_ptr()) as *const u8), ((b"sde_edid_init\0".as_ptr()) as *const u8), (460 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_edid_ctrl);
    }
    memset(((edid_ctrl) as *mut core::ffi::c_void), (0 as i32), (216u64));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\n\0".as_ptr()) as *const u8), ((b"sde_edid_init\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return edid_ctrl;
}

// source line 468
unsafe extern "C" fn _sde_edid_extract_hdmi_vsdb_block(mut connector: *mut drm_connector, mut edid_ctrl: *mut sde_edid_ctrl) {
    let mut i: i32 = 0 as i32;
    let mut start: i32 = 0 as i32;
    let mut end: i32 = 0 as i32;
    let mut cea: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut info: *mut drm_display_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_info);
    '__lbl_out: {
        info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_info);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\n\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_hdmi_vsdb_block\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        if (((!(!(edid_ctrl).is_null()))) || ((!(!(connector).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input\n\0".as_ptr()) as *const u8), ((b"_sde_edid_extract_hdmi_vsdb_block\0".as_ptr()) as *const u8), (478 as i32)) };
            return;
        }
        if (!(!((*(edid_ctrl)).edid).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"EDID not present\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
        info = (((&raw mut (*(connector)).display_info)) as *mut drm_display_info);
        cea = sde_find_cea_extension((*(edid_ctrl)).edid);
        if (!(!(cea).is_null())) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no cea extension\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_out;
        }
        if (sde_cea_db_offsets(((cea) as *const u8), (((&raw mut (start))) as *mut i32), (((&raw mut (end))) as *mut i32))) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"HDMI VSDB block NOT present\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_out;
        }
        {
            i = start;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add(((sde_cea_db_payload_len(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8))).wrapping_add((1 as i32)))); i = __nv; __nv }; }
                if !(((((i) < (end))) && (((((i).wrapping_add(sde_cea_db_payload_len(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8))))) < (end))))) { break '__kf_loop_1; }
                if sde_cea_db_is_hdmi_vsdb(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8)) {
                    if ((sde_cea_db_payload_len(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8))) <= ((6 as i32))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"No HDMI 1.4x VSDB Max TMDS BLK\n\0".as_ptr()) as *const u8));
                            } else {
                                (0 as i32);
                            }
                        }
                        (*(info)).max_tmds_clock = (300000 as i32);
                    }
                }
                if sde_cea_db_is_hdmi_hf_vsdb(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8)) {
                    if ((sde_cea_db_payload_len(((((((cea).wrapping_offset((i) as isize))) as *mut u8)) as *const u8))) <= ((6 as i32))) {
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"No HDMI 2.x VSDB Max TMDS BLK\n\0".as_ptr()) as *const u8));
                            } else {
                                (0 as i32);
                            }
                        }
                        (*(info)).max_tmds_clock = (600000 as i32);
                    }
                    break '__kf_loop_1;
                }
            }
        }
    } // label: out
    if (((*(info)).max_tmds_clock) == ((0 as i32))) {
        (*(info)).max_tmds_clock = (300000 as i32);
    }
}

// source line 526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_free_edid(mut input: *mut *mut core::ffi::c_void) {
    let mut edid_ctrl: *mut sde_edid_ctrl = (((*(input))) as *mut sde_edid_ctrl);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"sde_free_edid\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    kfree((((*(edid_ctrl)).edid) as *const core::ffi::c_void));
    (*(edid_ctrl)).edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_edid_deinit(mut input: *mut *mut core::ffi::c_void) {
    let mut edid_ctrl: *mut sde_edid_ctrl = (((*(input))) as *mut sde_edid_ctrl);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"sde_edid_deinit\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    sde_free_edid((((((((&raw mut (edid_ctrl))) as *mut *mut sde_edid_ctrl)) as *mut core::ffi::c_void)) as *mut *mut core::ffi::c_void));
    kfree(((edid_ctrl) as *const core::ffi::c_void));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\0".as_ptr()) as *const u8), ((b"sde_edid_deinit\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_edid_update_modes(mut connector: *mut drm_connector, mut input: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut edid_ctrl: *mut sde_edid_ctrl = ((input) as *mut sde_edid_ctrl);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\0".as_ptr()) as *const u8), ((b"_sde_edid_update_modes\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if !((*(edid_ctrl)).edid).is_null() {
        drm_connector_update_edid_property(connector, (((*(edid_ctrl)).edid) as *const edid));
        rc = drm_add_edid_modes(connector, (*(edid_ctrl)).edid);
        sde_edid_parse_extended_blk_info(connector, (*(edid_ctrl)).edid);
        _sde_edid_extract_hdmi_vsdb_block(connector, edid_ctrl);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\0".as_ptr()) as *const u8), ((b"_sde_edid_update_modes\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return rc;
    }
    drm_connector_update_edid_property(connector, (core::ptr::null_mut::<core::ffi::c_void>() as *const edid));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s null edid -\0".as_ptr()) as *const u8), ((b"_sde_edid_update_modes\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_get_edid_checksum(mut input: *mut core::ffi::c_void) -> u8 {
    let mut edid_ctrl: *mut sde_edid_ctrl = ((input) as *mut sde_edid_ctrl);
    let mut edid: *mut edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    let mut last_block: *mut edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut edid);
    let mut raw_edid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(edid_ctrl).is_null()))) || ((!(!((*(edid_ctrl)).edid).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid edid input\n\0".as_ptr()) as *const u8), ((b"sde_get_edid_checksum\0".as_ptr()) as *const u8), (576 as i32)) };
        return (0 as u8);
    }
    edid = (*(edid_ctrl)).edid;
    raw_edid = ((edid) as *mut u8);
    { let __old = raw_edid; let __nv = __old.wrapping_offset((((((core::ptr::read_unaligned(((&raw mut (*(edid)).extensions)) as *const u8)) as i32)).wrapping_mul((128 as i32)))) as isize); raw_edid = __nv; __nv };
    last_block = ((raw_edid) as *mut edid);
    if !(last_block).is_null() {
        return core::ptr::read_unaligned(((&raw mut (*(last_block)).checksum)) as *const u8);
    }
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid block, no checksum\n\0".as_ptr()) as *const u8), ((b"sde_get_edid_checksum\0".as_ptr()) as *const u8), (589 as i32)) };
    return (0 as u8);
}

// source line 593
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_detect_hdmi_monitor(mut input: *mut core::ffi::c_void) -> bool {
    let mut edid_ctrl: *mut sde_edid_ctrl = ((input) as *mut sde_edid_ctrl);
    return drm_detect_hdmi_monitor((((*(edid_ctrl)).edid) as *const edid));
}

// source line 600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_parse_edid(mut input: *mut core::ffi::c_void) {
    let mut edid_ctrl: *mut sde_edid_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_edid_ctrl);
    if (!(!(input).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid input\n\0".as_ptr()) as *const u8), ((b"sde_parse_edid\0".as_ptr()) as *const u8), (605 as i32)) };
        return;
    }
    edid_ctrl = ((input) as *mut sde_edid_ctrl);
    if !((*(edid_ctrl)).edid).is_null() {
        sde_edid_extract_vendor_id(edid_ctrl);
        _sde_edid_extract_audio_data_blocks(edid_ctrl);
        _sde_edid_extract_speaker_allocation_data(edid_ctrl);
    } else {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]edid not present\n\0".as_ptr()) as *const u8), ((b"sde_parse_edid\0".as_ptr()) as *const u8), (616 as i32)) };
    }
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_get_edid(mut connector: *mut drm_connector, mut adapter: *mut i2c_adapter, mut input: *mut *mut core::ffi::c_void) {
    let mut edid_ctrl: *mut sde_edid_ctrl = (((*(input))) as *mut sde_edid_ctrl);
    (*(edid_ctrl)).edid = drm_get_edid(connector, adapter);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s +\n\0".as_ptr()) as *const u8), ((b"sde_get_edid\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (!(!((*(edid_ctrl)).edid).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]EDID read failed\n\0".as_ptr()) as *const u8), ((b"sde_get_edid\0".as_ptr()) as *const u8), (629 as i32)) };
    }
    if !((*(edid_ctrl)).edid).is_null() {
        sde_parse_edid(((edid_ctrl) as *mut core::ffi::c_void));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s -\n\0".as_ptr()) as *const u8), ((b"sde_get_edid\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
}

