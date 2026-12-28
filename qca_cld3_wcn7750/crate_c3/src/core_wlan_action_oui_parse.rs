// ===========================================================================
// LAYER 1: Module Core Logic — wlan_action_oui_parse
// Source: qcom/opensource/wlan/qcacld-3.0/components/action_oui/core/src/wlan_action_oui_parse.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
unsafe extern "C" fn action_oui_string_to_hex(mut token: *mut u8, mut hex: *mut u8, mut no_of_lengths: u32, mut possible_lengths: *mut u32) -> bool {
    let mut token_len: u32 = ((qdf_str_len(((token) as *const u8))) as u32);
    let mut hex_str_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (((!((token_len) != 0))) || ((((token_len) & ((((1 as i32)) as u32)))) != 0)) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Token len is not multiple of 2\0".as_ptr()) as *const u8), ((b"action_oui_string_to_hex\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (no_of_lengths))) { break '__kf_loop_1; }
            if ((token_len) == ((*(possible_lengths).wrapping_offset((i) as isize)))) {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == (no_of_lengths)) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Token len doesn't match with expected len\0".as_ptr()) as *const u8), ((b"action_oui_string_to_hex\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    hex_str_len = { let __a: u32 = token_len; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    ret = qdf_hex_str_to_binary(hex, ((token) as *const u8), ((hex_str_len) as u64));
    if (ret) != 0 {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Token doesn't contain hex digits\0".as_ptr()) as *const u8), ((b"action_oui_string_to_hex\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 91
unsafe extern "C" fn action_oui_token_string(mut token_id: u32) -> *mut u8 {
    match ((token_id) as i128) {
        1 => '__kf_sw_1: {
            return ((b"ACTION_OUI_TOKEN\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"ACTION_OUI_DATA_LENGTH_TOKEN\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"ACTION_OUI_DATA_TOKEN\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"ACTION_OUI_DATA_MASK_TOKEN\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"ACTION_OUI_INFO_MASK_TOKEN\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"ACTION_OUI_MAC_ADDR_TOKEN\0".as_ptr()) as *mut u8);
        },
        64 => '__kf_sw_1: {
            return ((b"ACTION_OUI_MAC_MASK_TOKEN\0".as_ptr()) as *mut u8);
        },
        128 => '__kf_sw_1: {
            return ((b"ACTION_OUI_CAPABILITY_TOKEN\0".as_ptr()) as *mut u8);
        },
        256 => '__kf_sw_1: {
            return ((b"ACTION_OUI_END_TOKEN\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 122
unsafe extern "C" fn validate_and_convert_oui(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut valid: bool = false;
    let mut expected_token_len: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((6 as i32)) as u32);
__init[1] = (((10 as i32)) as u32);
__init };
    valid = action_oui_string_to_hex(token, (((&raw mut (*(ext)).oui)) as *mut u8), (((2 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    (*(ext)).oui_length = (({ let __a: u64 = qdf_str_len(((token) as *const u8)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    (*(action_token)) = (((2 as i32)) as u32);
    return valid;
}

// source line 155
unsafe extern "C" fn validate_and_convert_data_length(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut token_len: u32 = ((qdf_str_len(((token) as *const u8))) as u32);
    let mut ret: i32 = 0 as i32;
    let mut len: u8 = (0 as u8);
    if ((((token_len) != ((((1 as i32)) as u32)))) && (((token_len) != ((((2 as i32)) as u32))))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid str token len for action OUI data len\0".as_ptr()) as *const u8), ((b"validate_and_convert_data_length\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ret = kstrtou8(((token) as *const u8), (((16 as i32)) as u32), (((&raw mut (len))) as *mut u8));
    if (ret) != 0 {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid char in action OUI data len str token\0".as_ptr()) as *const u8), ((b"validate_and_convert_data_length\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((len) as u32)) > ((((20 as i32)) as u32))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action OUI data len %d is more than %u\0".as_ptr()) as *const u8), ((b"validate_and_convert_data_length\0".as_ptr()) as *const u8), ((len) as i32), (20 as i32));
        return ((0 as i32)) != 0;
    }
    (*(ext)).data_length = ((len) as u32);
    if (!(((*(ext)).data_length) != 0)) {
        (*(action_token)) = (((16 as i32)) as u32);
    } else {
        (*(action_token)) = (((4 as i32)) as u32);
    }
    return ((1 as i32)) != 0;
}

// source line 204
unsafe extern "C" fn validate_and_convert_data(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut valid: bool = false;
    let mut expected_token_len: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((((2 as i32)) as u32)).wrapping_mul((*(ext)).data_length));
__init };
    valid = action_oui_string_to_hex(token, (((&raw mut (*(ext)).data)) as *mut u8), (((1 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    (*(action_token)) = (((8 as i32)) as u32);
    return ((1 as i32)) != 0;
}

// source line 235
unsafe extern "C" fn validate_and_convert_data_mask(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut valid: bool = false;
    let mut expected_token_len: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut data_mask_length: u32 = 0 as u32;
    let mut data_length: u32 = (*(ext)).data_length;
    if (({ let __a: u32 = data_length; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))) {
        data_mask_length = { let __a: u32 = data_length; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        data_mask_length = (({ let __a: u32 = data_length; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)));
    }
    if ((data_mask_length) > ((((3 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    (*((((&raw mut (expected_token_len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((((2 as i32)) as u32)).wrapping_mul(data_mask_length));
    valid = action_oui_string_to_hex(token, (((&raw mut (*(ext)).data_mask)) as *mut u8), (((1 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    (*(ext)).data_mask_length = data_mask_length;
    (*(action_token)) = (((16 as i32)) as u32);
    return valid;
}

// source line 280
unsafe extern "C" fn validate_and_convert_info_mask(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut token_len: u32 = ((qdf_str_len(((token) as *const u8))) as u32);
    let mut hex_value: u8 = (0 as u8);
    let mut info_mask: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if ((token_len) != ((((2 as i32)) as u32))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action OUI info mask str token len is not of 2 chars\0".as_ptr()) as *const u8), ((b"validate_and_convert_info_mask\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ret = kstrtou8(((token) as *const u8), (((16 as i32)) as u32), (((&raw mut (hex_value))) as *mut u8));
    if (ret) != 0 {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid char in action OUI info mask str token\0".as_ptr()) as *const u8), ((b"validate_and_convert_info_mask\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    info_mask = ((hex_value) as u32);
    (*(ext)).info_mask = info_mask;
    if (((!((info_mask) != 0))) || ((!((((info_mask) & ((((!((1 as i32)))) as u32)))) != 0)))) {
        (*(action_token)) = (((256 as i32)) as u32);
        return ((1 as i32)) != 0;
    }
    if (((info_mask) & ((((!((63 as i32)))) as u32)))) != 0 {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bits are set in action OUI info mask\0".as_ptr()) as *const u8), ((b"validate_and_convert_info_mask\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((info_mask) & ((((1 as i32)) as u32)))) != 0)) {
        (*(ext)).oui_length = (0 as u32);
        (*(ext)).data_length = (0 as u32);
        (*(ext)).data_mask_length = (0 as u32);
    }
    if (((info_mask) & ((((2 as i32)) as u32)))) != 0 {
        (*(action_token)) = (((32 as i32)) as u32);
        return ((1 as i32)) != 0;
    }
    (*(action_token)) = (((128 as i32)) as u32);
    return ((1 as i32)) != 0;
}

// source line 347
unsafe extern "C" fn validate_and_convert_mac_addr(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut expected_token_len: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((12 as i32)) as u32);
__init };
    let mut valid: bool = action_oui_string_to_hex(token, (((&raw mut (*(ext)).mac_addr)) as *mut u8), (((1 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    (*(ext)).mac_addr_length = (((6 as i32)) as u32);
    (*(action_token)) = (((64 as i32)) as u32);
    return ((1 as i32)) != 0;
}

// source line 380
unsafe extern "C" fn validate_and_convert_mac_mask(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut expected_token_len: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u32);
__init };
    let mut info_mask: u32 = (*(ext)).info_mask;
    let mut valid: bool = false;
    let mut mac_mask_length: u32 = 0 as u32;
    valid = action_oui_string_to_hex(token, (((&raw mut (*(ext)).mac_mask)) as *mut u8), (((1 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    mac_mask_length = (({ let __a: u64 = qdf_str_len(((token) as *const u8)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if ((mac_mask_length) > ((((1 as i32)) as u32))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action OUI mac mask str token len is more than %u chars\0".as_ptr()) as *const u8), ((b"validate_and_convert_mac_mask\0".as_ptr()) as *const u8), (*((((&raw mut (expected_token_len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        return ((0 as i32)) != 0;
    }
    (*(ext)).mac_mask_length = mac_mask_length;
    if (((((((((info_mask) & ((((4 as i32)) as u32)))) != 0) || ((((info_mask) & ((((8 as i32)) as u32)))) != 0))) || ((((info_mask) & ((((16 as i32)) as u32)))) != 0))) || ((((info_mask) & ((((32 as i32)) as u32)))) != 0)) {
        (*(action_token)) = (((128 as i32)) as u32);
        return ((1 as i32)) != 0;
    }
    (*(action_token)) = (((256 as i32)) as u32);
    return ((1 as i32)) != 0;
}

// source line 429
unsafe extern "C" fn validate_and_convert_capability(mut token: *mut u8, mut ext: *mut action_oui_extension, mut action_token: *mut u32) -> bool {
    let mut expected_token_len: [u32; 1] = { let mut __init: [u32; 1] = core::mem::zeroed();
__init[0] = (((2 as i32)) as u32);
__init };
    let mut info_mask: u32 = (*(ext)).info_mask;
    let mut capability_length: u32 = 0 as u32;
    let mut caps_0: u8 = 0 as u8;
    let mut valid: bool = action_oui_string_to_hex(token, (((&raw mut (*(ext)).capability)) as *mut u8), (((1 as i32)) as u32), (((&raw mut (expected_token_len))) as *mut u32));
    if (!(valid)) {
        return ((0 as i32)) != 0;
    }
    capability_length = (({ let __a: u64 = qdf_str_len(((token) as *const u8)); let __b: u64 = (((2 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if ((capability_length) > ((((1 as i32)) as u32))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action OUI capability str token len is more than %u chars\0".as_ptr()) as *const u8), ((b"validate_and_convert_capability\0".as_ptr()) as *const u8), (*((((&raw mut (expected_token_len))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
        return ((0 as i32)) != 0;
    }
    caps_0 = (*((((&raw mut (*(ext)).capability)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
    if (((((info_mask) & ((((4 as i32)) as u32)))) != 0) && ((!((((((caps_0) as i32)) & ((15 as i32)))) != 0)))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Info presence for NSS is set but respective bits in capability are not set\0".as_ptr()) as *const u8), ((b"validate_and_convert_capability\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (((((info_mask) & ((((32 as i32)) as u32)))) != 0) && ((!((((((caps_0) as i32)) & ((192 as i32)))) != 0)))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Info presence for BAND is set but respective bits in capability are not set\0".as_ptr()) as *const u8), ((b"validate_and_convert_capability\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    (*(ext)).capability_length = capability_length;
    (*(action_token)) = (((256 as i32)) as u32);
    return ((1 as i32)) != 0;
}

// source line 484
unsafe extern "C" fn action_oui_extension_store(mut psoc_priv: *mut action_oui_psoc_priv, mut oui_priv: *mut action_oui_priv, mut ext: action_oui_extension) -> u32 {
    let mut ext_priv: *mut action_oui_extension_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
    qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    if ((qdf_list_size((((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s))) == ((((10 as i32)) as u32))) {
        qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Reached maximum OUI extensions\0".as_ptr()) as *const u8), ((b"action_oui_extension_store\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ext_priv = ((__qdf_mem_malloc((80u64), ((b"action_oui_extension_store\0".as_ptr()) as *const u8), (((498 as i32)) as u32))) as *mut action_oui_extension_priv);
    if (!(!(ext_priv).is_null())) {
        qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        return (((2 as i32)) as u32);
    }
    (*(ext_priv)).extension = ext;
    qdf_list_insert_back((((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s), (((&raw mut (*(ext_priv)).item)) as *mut list_head));
    { let __lp = ((&raw mut (*(psoc_priv)).total_extensions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_parse(mut psoc_priv: *mut action_oui_psoc_priv, mut oui_string: *mut u8, mut action_id: u32) -> u32 {
    let mut ext: action_oui_extension = { let mut __init: action_oui_extension = core::mem::zeroed();
__init.info_mask = (0 as u32);
__init };
    let mut action_token: u32 = (((1 as i32)) as u32);
    let mut str1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut str2: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut valid: bool = ((1 as i32)) != 0;
    let mut oui_count_exceed: bool = ((0 as i32)) != 0;
    let mut oui_index: u32 = (0 as u32);
    let mut status: u32 = (0 as u32);
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    if (!(!(oui_string).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid string for action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_id);
        return (((4 as i32)) as u32);
    }
    oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((action_id) as isize));
    if (!(!(oui_priv).is_null())) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: action oui priv not allocated\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((*(psoc_priv)).action_oui_enable)) {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: action_oui is not enable\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    str1 = qdf_str_trim(oui_string);
    '__kf_loop_1: while !(str1).is_null() {
        str2 = ((qdf_str_left_trim(((str1) as *const u8))) as *mut u8);
        if (((((*(str2).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid spaces in action oui: %u at extension: %u for token: %s\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_id, ((oui_index).wrapping_add((((1 as i32)) as u32))), action_oui_token_string(action_token));
            valid = ((0 as i32)) != 0;
            break '__kf_loop_1;
        }
        token = strsep((((&raw mut (str2))) as *mut *mut u8), ((b" \0".as_ptr()) as *const u8));
        if (!(!(token).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid string for token: %s at extension: %u in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_oui_token_string(action_token), ((oui_index).wrapping_add((((1 as i32)) as u32))), action_id);
            valid = ((0 as i32)) != 0;
            break '__kf_loop_1;
        }
        str1 = str2;
        match ((action_token) as i128) {
            1 => '__kf_sw_2: {
                valid = validate_and_convert_oui(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                valid = validate_and_convert_data_length(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                valid = validate_and_convert_data(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            8 => '__kf_sw_2: {
                valid = validate_and_convert_data_mask(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            16 => '__kf_sw_2: {
                valid = validate_and_convert_info_mask(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            32 => '__kf_sw_2: {
                valid = validate_and_convert_mac_addr(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            64 => '__kf_sw_2: {
                valid = validate_and_convert_mac_mask(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            128 => '__kf_sw_2: {
                valid = validate_and_convert_capability(token, (((&raw mut (ext))) as *mut action_oui_extension), (((&raw mut (action_token))) as *mut u32));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                valid = ((0 as i32)) != 0;
                break '__kf_sw_2;
            },
        }
        if (!(valid)) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid string for token: %s at extension: %u in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_oui_token_string(action_token), ((oui_index).wrapping_add((((1 as i32)) as u32))), action_id);
            break '__kf_loop_1;
        }
        if ((action_token) != ((((256 as i32)) as u32))) {
            continue '__kf_loop_1;
        }
        status = action_oui_extension_store(psoc_priv, oui_priv, ext);
        if (!((((0 as u32)) == (status)))) {
            valid = ((0 as i32)) != 0;
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme set of extension: %u for action oui: %u failed\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), ((oui_index).wrapping_add((((1 as i32)) as u32))), action_id);
            break '__kf_loop_1;
        }
        if ((action_id) >= ((((18 as i32)) as u32))) {
            qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
            { let __lp = ((&raw mut (*(psoc_priv)).host_only_extensions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        }
        { let __old = oui_index; let __nv = (__old).wrapping_add(1); oui_index = __nv; __old };
        if ((oui_index) == ((((10 as i32)) as u32))) {
            if !(str1).is_null() {
                oui_count_exceed = ((1 as i32)) != 0;
            }
            break '__kf_loop_1;
        }
        action_token = (((1 as i32)) as u32);
        qdf_mem_zero((((((&raw mut (ext))) as *mut action_oui_extension)) as *mut core::ffi::c_void), (((64u64)) as u32));
    }
    if oui_count_exceed {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Reached Maximum extensions: %u in action_oui: %u, ignoring the rest\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), (10 as i32), action_id);
        return (0 as u32);
    }
    if ((((((((action_token) != ((((1 as i32)) as u32)))) && (((action_token) != ((((256 as i32)) as u32)))))) && ((((valid) as i32)) != 0))) && ((!(!(str1).is_null())))) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No string for token: %s at extension: %u in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_oui_token_string(action_token), ((oui_index).wrapping_add((((1 as i32)) as u32))), action_id);
        valid = ((0 as i32)) != 0;
    }
    if (!((oui_index) != 0)) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not able to parse any extension in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), action_id);
        return (((4 as i32)) as u32);
    }
    if valid {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: All extensions: %u parsed successfully in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), oui_index, action_id);
    } else {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: First %u extensions parsed successfully in action oui: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse\0".as_ptr()) as *const u8), oui_index, action_id);
    }
    return (0 as u32);
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_parse_string(mut psoc: *mut wlan_objmgr_psoc, mut in_str: *const u8, mut action_id: u32) -> u32 {
    let mut psoc_priv: *mut action_oui_psoc_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_psoc_priv);
    let mut status: u32 = 0 as u32;
    let mut oui_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    '__lbl_exit: {
        status = (((4 as i32)) as u32);
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: enter\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8));
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        if ((action_id) >= ((((26 as i32)) as u32))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid action_oui id: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8), action_id);
            break '__lbl_exit;
        }
        psoc_priv = action_oui_psoc_get_priv(psoc);
        if (!(!(psoc_priv).is_null())) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc priv is NULL\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8));
            break '__lbl_exit;
        }
        len = ((qdf_str_len(in_str)) as i32);
        if ((((len) <= ((0 as i32)))) || (((len) > ((839 as i32))))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid string length: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8), action_id);
            break '__lbl_exit;
        }
        oui_str = ((__qdf_mem_malloc(((((len).wrapping_add((1 as i32)))) as u64), ((b"action_oui_parse_string\0".as_ptr()) as *const u8), (((717 as i32)) as u32))) as *mut u8);
        if (!(!(oui_str).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_exit;
        }
        qdf_mem_copy(((oui_str) as *mut core::ffi::c_void), ((in_str) as *const core::ffi::c_void), ((len) as u32));
        (*(oui_str).wrapping_offset((len) as isize)) = (0 as u8);
        status = action_oui_parse(psoc_priv, oui_str, action_id);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse: %u\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8), action_id);
        }
        __qdf_mem_free(((oui_str) as *mut core::ffi::c_void));
    } // label: exit
    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: exit\0".as_ptr()) as *const u8), ((b"action_oui_parse_string\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_send(mut psoc_priv: *mut action_oui_psoc_priv, mut action_id: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut action_oui_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_request);
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut extension: *mut action_oui_extension = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension);
    let mut ext_priv: *mut action_oui_extension_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut extension_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut len: u32 = 0 as u32;
    let mut no_oui_extensions: u32 = 0 as u32;
    oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((action_id) as isize));
    if (!(!(oui_priv).is_null())) {
        return (0 as u32);
    }
    if (!((*(psoc_priv)).action_oui_enable)) {
        qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: action_oui is not enable\0".as_ptr()) as *const u8), ((b"action_oui_send\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    extension_list = (((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s);
    qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    if (((((*(psoc_priv)).total_extensions).wrapping_sub((*(psoc_priv)).host_only_extensions))) > ((*(psoc_priv)).max_extensions)) {
        qdf_trace_msg((((99 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: total configured extensions: %d exceeds max_extensions: %d, do not update\0".as_ptr()) as *const u8), ((b"action_oui_send\0".as_ptr()) as *const u8), (((*(psoc_priv)).total_extensions).wrapping_sub((*(psoc_priv)).host_only_extensions)), (*(psoc_priv)).max_extensions);
        qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        return (((16 as i32)) as u32);
    }
    no_oui_extensions = qdf_list_size(extension_list);
    len = (((((12u64)).wrapping_add(((((no_oui_extensions) as u64)).wrapping_mul((64u64)))))) as u32);
    req = ((__qdf_mem_malloc(((len) as u64), ((b"action_oui_send\0".as_ptr()) as *const u8), (((775 as i32)) as u32))) as *mut action_oui_request);
    if (!(!(req).is_null())) {
        qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        return (((2 as i32)) as u32);
    }
    (*(req)).action_id = (*(oui_priv)).id;
    (*(req)).no_oui_extensions = no_oui_extensions;
    (*(req)).total_no_oui_extensions = (*(psoc_priv)).max_extensions;
    extension = (((&raw mut (*(req)).extension)) as *mut action_oui_extension);
    qdf_list_peek_front(extension_list, (((&raw mut (node))) as *mut *mut list_head));
    '__kf_loop_1: while !(node).is_null() {
        ext_priv = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_oui_extension_priv) };
        (*(extension)) = (*(ext_priv)).extension;
        status = qdf_list_peek_next(extension_list, node, (((&raw mut (next_node))) as *mut *mut list_head));
        if (!((((0 as u32)) == (status)))) {
            break '__kf_loop_1;
        }
        node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        { let __old = extension; let __nv = (__old).wrapping_offset(1); extension = __nv; __old };
    }
    qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    status = tgt_action_oui_send((*(psoc_priv)).psoc, req);
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
}

// source line 818
unsafe extern "C" fn check_for_vendor_oui_data(mut extension: *mut action_oui_extension, mut oui_ptr: *const u8) -> bool {
    let mut data: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut data_len: u8 = 0 as u8;
    let mut data_mask: u8 = (((128 as i32)) as u8);
    if (!(!(oui_ptr).is_null())) {
        return ((0 as i32)) != 0;
    }
    elem_len = (*(oui_ptr).wrapping_offset(((1 as i32)) as isize));
    if ((((elem_len) as u32)) < ((*(extension)).oui_length)) {
        return ((0 as i32)) != 0;
    }
    data_len = ((((((elem_len) as u32)).wrapping_sub((*(extension)).oui_length))) as u8);
    if ((((data_len) as u32)) < ((*(extension)).data_length)) {
        return ((0 as i32)) != 0;
    }
    data = ((((oui_ptr).wrapping_offset(((((((2 as i32)) as u32)).wrapping_add((*(extension)).oui_length))) as isize))) as *const u8);
    {
        { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as i32)) < (((data_len) as i32)))) && (((((j) as u32)) < ((*(extension)).data_mask_length))))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(extension)).data_mask)) as *mut u8)).wrapping_offset((j) as isize))) as i32)) & (((data_mask) as i32)))) != 0) && ((!((((((*((((&raw mut (*(extension)).data)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*(data).wrapping_offset((i) as isize))) as i32))))))) {
                return ((0 as i32)) != 0;
            }
            data_mask = ((((((data_mask) as i32)) >> (((1 as i32)) as u32))) as u8);
            if (!((data_mask) != 0)) {
                data_mask = (((128 as i32)) as u8);
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 862
unsafe extern "C" fn check_for_vendor_ap_mac(mut extension: *mut action_oui_extension, mut attr: *mut action_oui_search_attr) -> bool {
    let mut i: u8 = 0 as u8;
    let mut mac_mask: u8 = (((128 as i32)) as u8);
    let mut mac_addr: *mut u8 = (*(attr)).mac_addr;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((((((*((((&raw mut (*(extension)).mac_mask)) as *mut u8)))) as i32)) & (((mac_mask) as i32)))) != 0) && ((!((((((*((((&raw mut (*(extension)).mac_addr)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*(mac_addr).wrapping_offset((i) as isize))) as i32))))))) {
                return ((0 as i32)) != 0;
            }
            mac_mask = ((((((mac_mask) as i32)) >> (((1 as i32)) as u32))) as u8);
        }
    }
    return ((1 as i32)) != 0;
}

// source line 889
unsafe extern "C" fn check_for_vendor_ap_capabilities(mut extension: *mut action_oui_extension, mut attr: *mut action_oui_search_attr) -> bool {
    let mut nss_mask: u8 = 0 as u8;
    if ((((*(extension)).info_mask) & ((((4 as i32)) as u32)))) != 0 {
        nss_mask = (((((1 as i32)) << (((((*(attr)).nss).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u8);
        if (!(((((((((*((((&raw mut (*(extension)).capability)) as *mut u8)))) as i32)) & ((15 as i32)))) & (((nss_mask) as i32)))) != 0)) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((*(extension)).info_mask) & ((((8 as i32)) as u32)))) != 0 {
        if ((((((*((((&raw mut (*(extension)).capability)) as *mut u8)))) as i32)) & ((16 as i32)))) != 0 {
            if (!((*(attr)).ht_cap)) {
                return ((0 as i32)) != 0;
            }
        } else {
            if (*(attr)).ht_cap {
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((*(extension)).info_mask) & ((((16 as i32)) as u32)))) != 0 {
        if ((((((*((((&raw mut (*(extension)).capability)) as *mut u8)))) as i32)) & ((32 as i32)))) != 0 {
            if (!((*(attr)).vht_cap)) {
                return ((0 as i32)) != 0;
            }
        } else {
            if (*(attr)).vht_cap {
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((((*(extension)).info_mask) & ((((32 as i32)) as u32)))) != 0) && (((((((((*(attr)).enable_5g) as i32)) != 0) && ((!(((((((*((((&raw mut (*(extension)).capability)) as *mut u8)))) as i32)) & ((128 as i32)))) != 0))))) || (((((((*(attr)).enable_2g) as i32)) != 0) && ((!(((((((*((((&raw mut (*(extension)).capability)) as *mut u8)))) as i32)) & ((64 as i32)))) != 0)))))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 935
unsafe extern "C" fn action_oui_get_oui_ptr(mut extension: *mut action_oui_extension, mut attr: *mut action_oui_search_attr) -> *const u8 {
    if (((!(!((*(attr)).ie_data).is_null()))) || ((!(((*(attr)).ie_length) != 0)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    return wlan_get_vendor_ie_ptr_from_oui((((((&raw mut (*(extension)).oui)) as *mut u8)) as *const u8), (((*(extension)).oui_length) as u8), (((*(attr)).ie_data) as *const u8), (((*(attr)).ie_length) as u16));
}

// source line 948
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_is_empty(mut psoc_priv: *mut action_oui_psoc_priv, mut action_id: u32) -> bool {
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut extension_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((action_id) as isize));
    if (!(!(oui_priv).is_null())) {
        return ((1 as i32)) != 0;
    }
    extension_list = (((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s);
    qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    if qdf_list_empty(extension_list) {
        qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
        return ((1 as i32)) != 0;
    }
    qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
    return ((0 as i32)) != 0;
}

// source line 969
unsafe extern "C" fn validate_vendor_oui_data(mut extension: *mut action_oui_extension, mut attr: *mut action_oui_search_attr) -> bool {
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u8 = 0 as u8;
    let mut left: i32 = 0 as i32;
    let mut eid: u8 = (((221 as i32)) as u8);
    let mut ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut oui: *const u8 = (((((&raw mut (*(extension)).oui)) as *mut u8)) as *const u8);
    if (((((!(!((*(attr)).ie_data).is_null()))) || ((!(((*(attr)).ie_length) != 0))))) || ((!(!(oui).is_null())))) {
        return ((0 as i32)) != 0;
    }
    ptr = (((*(attr)).ie_data) as *const u8);
    left = (((*(attr)).ie_length) as i32);
    '__kf_loop_1: while ((left) >= ((2 as i32))) {
        elem_id = (*(ptr).wrapping_offset(((0 as i32)) as isize));
        elem_len = (*(ptr).wrapping_offset(((1 as i32)) as isize));
        { let __old = left; let __nv = __old.wrapping_sub((2 as i32)); left = __nv; __nv };
        if ((((elem_len) as i32)) > (left)) {
            return ((0 as i32)) != 0;
        }
        if ((((eid) as i32)) == (((elem_id) as i32))) {
            if (((*(extension)).oui_length) > (((left) as u32))) {
                return ((0 as i32)) != 0;
            }
            if ((((qdf_mem_cmp(((((((ptr).wrapping_offset(((2 as i32)) as isize))) as *const u8)) as *const core::ffi::c_void), (((((&raw mut (*(extension)).oui)) as *mut u8)) as *const core::ffi::c_void), (((*(extension)).oui_length) as u64))) == ((0 as i32)))) && ((((check_for_vendor_oui_data(extension, ptr)) as i32)) != 0)) {
                return ((1 as i32)) != 0;
            }
        }
        { let __old = left; let __nv = __old.wrapping_sub(((elem_len) as i32)); left = __nv; __nv };
        { let __old = ptr; let __nv = __old.wrapping_offset((((((elem_len) as i32)).wrapping_add((2 as i32)))) as isize); ptr = __nv; __nv };
    }
    return ((0 as i32)) != 0;
}

// source line 1014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn action_oui_search(mut psoc_priv: *mut action_oui_psoc_priv, mut attr: *mut action_oui_search_attr, mut action_id: u32) -> bool {
    let mut oui_priv: *mut action_oui_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_priv);
    let mut priv_ext: *mut action_oui_extension_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension_priv);
    let mut extension: *mut action_oui_extension = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_oui_extension);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut extension_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut qdf_status: u32 = 0 as u32;
    let mut oui_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut wildcard_oui: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                wildcard_oui = ((0 as i32)) != 0;
                oui_priv = (*((((&raw mut (*(psoc_priv)).oui_priv)) as *mut *mut action_oui_priv)).wrapping_offset((action_id) as isize));
                if (!(!(oui_priv).is_null())) {
                    qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: action oui for id %d is empty\0".as_ptr()) as *const u8), ((b"action_oui_search\0".as_ptr()) as *const u8), action_id);
                    return ((0 as i32)) != 0;
                }
                extension_list = (((&raw mut (*(oui_priv)).extension_list)) as *mut qdf_list_s);
                qdf_mutex_acquire((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
                if qdf_list_empty(extension_list) {
                    qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
                    return ((0 as i32)) != 0;
                }
                qdf_list_peek_front(extension_list, (((&raw mut (node))) as *mut *mut list_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                priv_ext = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut action_oui_extension_priv) };
                extension = (((&raw mut (*(priv_ext)).extension)) as *mut action_oui_extension);
                if (!(((((*(extension)).info_mask) & ((((1 as i32)) as u32)))) != 0)) {
                    wildcard_oui = ((1 as i32)) != 0;
                }
                oui_ptr = action_oui_get_oui_ptr(extension, attr);
                if (((!(!(oui_ptr).is_null()))) && ((!(wildcard_oui)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((((*(extension)).data_length) != 0) && ((!(wildcard_oui))))) && ((!(validate_vendor_oui_data(extension, attr))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((((((*(extension)).info_mask) & ((((2 as i32)) as u32)))) != 0) && ((!(check_for_vendor_ap_mac(extension, attr))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(check_for_vendor_ap_capabilities(extension, attr))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                qdf_trace_msg((((99 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Vendor AP/STA found for OUI\0".as_ptr()) as *const u8), ((b"action_oui_search\0".as_ptr()) as *const u8));
                qdf_trace_hex_dump((((53 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(extension)).oui)) as *mut u8)) as *mut core::ffi::c_void), (((*(extension)).oui_length) as i32));
                qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
                return ((1 as i32)) != 0;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                qdf_status = qdf_list_peek_next(extension_list, node, (((&raw mut (next_node))) as *mut *mut list_head));
                if (!((((0 as u32)) == (qdf_status)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                wildcard_oui = ((0 as i32)) != 0;
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                qdf_mutex_release((((&raw mut (*(oui_priv)).extension_lock)) as *mut qdf_lock_s));
                return ((0 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

