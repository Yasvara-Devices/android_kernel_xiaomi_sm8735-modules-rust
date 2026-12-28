// ===========================================================================
// LAYER 1: Module Core Logic — wlan_mgmt_txrx_tgt_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/mgmt_txrx/dispatcher/src/wlan_mgmt_txrx_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 46
unsafe extern "C" fn mgmt_get_spec_mgmt_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (11 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (12 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (13 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (14 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (15 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 84
unsafe extern "C" fn mgmt_get_qos_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (16 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (17 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (18 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (19 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (20 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 122
unsafe extern "C" fn mgmt_get_dls_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (21 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (22 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (23 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 154
unsafe extern "C" fn mgmt_get_back_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (24 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (25 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (26 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 186
unsafe extern "C" fn mgmt_get_public_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (27 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (30 as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            frm_type = (31 as i32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            frm_type = (32 as i32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = (106 as i32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            frm_type = (107 as i32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            frm_type = (108 as i32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            frm_type = (109 as i32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            frm_type = (133 as i32);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            frm_type = (134 as i32);
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            frm_type = (135 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 242
unsafe extern "C" fn mgmt_get_rrm_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (33 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (34 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (35 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (36 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (37 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (38 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 274
unsafe extern "C" fn mgmt_get_ft_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        1 => '__kf_sw_1: {
            frm_type = (39 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (40 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (41 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (42 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 309
unsafe extern "C" fn mgmt_get_ht_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (43 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (44 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (45 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (46 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (47 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (48 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            frm_type = (49 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = (50 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 356
unsafe extern "C" fn mgmt_get_sa_query_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (51 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (52 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 385
unsafe extern "C" fn mgmt_get_pdpa_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        9 => '__kf_sw_1: {
            frm_type = (31 as i32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = (53 as i32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            frm_type = (54 as i32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            frm_type = (55 as i32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            frm_type = (56 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 423
unsafe extern "C" fn mgmt_get_wnm_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        6 => '__kf_sw_1: {
            frm_type = (57 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = (58 as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            frm_type = (59 as i32);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            frm_type = (60 as i32);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            frm_type = (61 as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            frm_type = (62 as i32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = (63 as i32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            frm_type = (64 as i32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            frm_type = (65 as i32);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            frm_type = (66 as i32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            frm_type = (67 as i32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            frm_type = (68 as i32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            frm_type = (64 as i32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            frm_type = (65 as i32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            frm_type = (71 as i32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            frm_type = (72 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 494
unsafe extern "C" fn mgmt_get_tdls_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (73 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (74 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (75 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (76 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (77 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (78 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            frm_type = (79 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = (80 as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            frm_type = (81 as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            frm_type = (82 as i32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = (83 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 550
unsafe extern "C" fn mgmt_get_mesh_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (84 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (85 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (86 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (87 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (88 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (89 as i32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            frm_type = (90 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = (91 as i32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            frm_type = (92 as i32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            frm_type = (93 as i32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = (94 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 606
unsafe extern "C" fn mgmt_get_self_prot_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        1 => '__kf_sw_1: {
            frm_type = (95 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (96 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (97 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (98 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (99 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 644
unsafe extern "C" fn mgmt_get_wmm_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (100 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (101 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (102 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 676
unsafe extern "C" fn mgmt_get_vht_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (103 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (104 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (105 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 708
unsafe extern "C" fn mgmt_get_fst_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (110 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (111 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (112 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (113 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (114 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (115 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 749
unsafe extern "C" fn mgmt_get_rvs_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (116 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (117 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (118 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (119 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (120 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (121 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 790
unsafe extern "C" fn mgmt_get_twt_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        6 => '__kf_sw_1: {
            frm_type = (124 as i32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = (125 as i32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            frm_type = (126 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 822
unsafe extern "C" fn mgmt_get_protected_eht_action_subtype(mut action_code: u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((action_code) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (127 as i32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = (128 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = (129 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = (130 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = (131 as i32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = (132 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 870
unsafe extern "C" fn mgmt_txrx_get_action_frm_subtype(mut mpdu_data_ptr: *mut u8) -> i32 {
    let mut action_hdr: *mut action_frm_hdr = ((mpdu_data_ptr) as *mut action_frm_hdr);
    let mut frm_type: i32 = 0 as i32;
    match (((((*(action_hdr)).action_category) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = mgmt_get_spec_mgmt_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            frm_type = mgmt_get_ft_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            frm_type = mgmt_get_qos_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            frm_type = mgmt_get_dls_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            frm_type = mgmt_get_back_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            frm_type = mgmt_get_public_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            frm_type = mgmt_get_rrm_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            frm_type = mgmt_get_ht_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            frm_type = mgmt_get_sa_query_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            frm_type = mgmt_get_pdpa_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            frm_type = mgmt_get_wnm_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            frm_type = mgmt_get_tdls_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            frm_type = mgmt_get_mesh_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            frm_type = mgmt_get_self_prot_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            frm_type = mgmt_get_wmm_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            frm_type = mgmt_get_vht_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        127 => '__kf_sw_1: {
            frm_type = (28 as i32);
            break '__kf_sw_1;
        },
        126 => '__kf_sw_1: {
            frm_type = (29 as i32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            frm_type = mgmt_get_fst_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            frm_type = mgmt_get_rvs_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            frm_type = mgmt_get_twt_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        37 => '__kf_sw_1: {
            frm_type = mgmt_get_protected_eht_action_subtype((*(action_hdr)).action_code);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 973
unsafe extern "C" fn mgmt_txrx_get_frm_type(mut mgmt_subtype: u8, mut mpdu_data_ptr: *mut u8) -> i32 {
    let mut frm_type: i32 = 0 as i32;
    match ((((mgmt_subtype) as i32)) as i128) {
        0 => '__kf_sw_1: {
            frm_type = (0 as i32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            frm_type = (1 as i32);
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            frm_type = (0 as i32);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            frm_type = (3 as i32);
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            frm_type = (4 as i32);
            break '__kf_sw_1;
        },
        80 => '__kf_sw_1: {
            frm_type = (5 as i32);
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            frm_type = (6 as i32);
            break '__kf_sw_1;
        },
        144 => '__kf_sw_1: {
            frm_type = (7 as i32);
            break '__kf_sw_1;
        },
        160 => '__kf_sw_1: {
            frm_type = (8 as i32);
            break '__kf_sw_1;
        },
        176 => '__kf_sw_1: {
            frm_type = (9 as i32);
            break '__kf_sw_1;
        },
        192 => '__kf_sw_1: {
            frm_type = (10 as i32);
            break '__kf_sw_1;
        },
        208 | 224 => '__kf_sw_1: {
            frm_type = mgmt_txrx_get_action_frm_subtype(mpdu_data_ptr);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            frm_type = ((-1i128) as i32);
            break '__kf_sw_1;
        },
    }
    return frm_type;
}

// source line 1023
unsafe extern "C" fn mgmt_txrx_get_frm_type_string(mut frm_type: i32) -> *mut u8 {
    match ((frm_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"MGMT_ASSOC_REQ\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"MGMT_ASSOC_RESP\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"MGMT_REASSOC_REQ\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"MGMT_REASSOC_RESP\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"MGMT_PROBE_REQ\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"MGMT_PROBE_RESP\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"MGMT_BEACON\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"MGMT_ATIM\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"MGMT_DISASSOC\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"MGMT_AUTH\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"MGMT_DEAUTH\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MEAS_REQUEST\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MEAS_REPORT\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TPC_REQUEST\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TPC_REPORT\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_CHAN_SWITCH\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_QOS_ADD_TS_REQ\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_QOS_ADD_TS_RSP\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_QOS_DEL_TS_REQ\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_QOS_SCHEDULE\0".as_ptr()) as *mut u8);
        },
        20 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_QOS_MAP_CONFIGURE\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_DLS_REQUEST\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_DLS_RESPONSE\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_DLS_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_BA_ADDBA_REQUEST\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_BA_ADDBA_RESPONSE\0".as_ptr()) as *mut u8);
        },
        26 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_BA_DELBA\0".as_ptr()) as *mut u8);
        },
        27 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_2040_BSS_COEXISTENCE\0".as_ptr()) as *mut u8);
        },
        28 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_CATEGORY_VENDOR_SPECIFIC\0".as_ptr()) as *mut u8);
        },
        29 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_CATEGORY_VENDOR_SPECIFIC_PROTECTED\0".as_ptr()) as *mut u8);
        },
        30 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EXT_CHANNEL_SWITCH_ID\0".as_ptr()) as *mut u8);
        },
        31 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_VENDOR_SPECIFIC\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_DISCRESP\0".as_ptr()) as *mut u8);
        },
        33 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_RADIO_MEASURE_REQ\0".as_ptr()) as *mut u8);
        },
        34 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_RADIO_MEASURE_RPT\0".as_ptr()) as *mut u8);
        },
        35 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_LINK_MEASUREMENT_REQ\0".as_ptr()) as *mut u8);
        },
        36 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_LINK_MEASUREMENT_RPT\0".as_ptr()) as *mut u8);
        },
        37 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_NEIGHBOR_REQ\0".as_ptr()) as *mut u8);
        },
        38 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_RRM_NEIGHBOR_RPT\0".as_ptr()) as *mut u8);
        },
        39 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FT_REQUEST\0".as_ptr()) as *mut u8);
        },
        40 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FT_RESPONSE\0".as_ptr()) as *mut u8);
        },
        41 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FT_CONFIRM\0".as_ptr()) as *mut u8);
        },
        42 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FT_ACK\0".as_ptr()) as *mut u8);
        },
        43 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_NOTIFY_CHANWIDTH\0".as_ptr()) as *mut u8);
        },
        44 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_SMPS\0".as_ptr()) as *mut u8);
        },
        45 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_PSMP\0".as_ptr()) as *mut u8);
        },
        46 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_PCO_PHASE\0".as_ptr()) as *mut u8);
        },
        47 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_CSI\0".as_ptr()) as *mut u8);
        },
        48 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_NONCOMPRESSED_BF\0".as_ptr()) as *mut u8);
        },
        49 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_COMPRESSED_BF\0".as_ptr()) as *mut u8);
        },
        50 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_HT_ASEL_IDX_FEEDBACK\0".as_ptr()) as *mut u8);
        },
        51 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SA_QUERY_REQUEST\0".as_ptr()) as *mut u8);
        },
        52 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SA_QUERY_RESPONSE\0".as_ptr()) as *mut u8);
        },
        53 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_PDPA_GAS_INIT_REQ\0".as_ptr()) as *mut u8);
        },
        54 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_PDPA_GAS_INIT_RSP\0".as_ptr()) as *mut u8);
        },
        55 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_PDPA_GAS_COMEBACK_REQ\0".as_ptr()) as *mut u8);
        },
        56 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_PDPA_GAS_COMEBACK_RSP\0".as_ptr()) as *mut u8);
        },
        57 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_BSS_TM_QUERY\0".as_ptr()) as *mut u8);
        },
        58 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_BSS_TM_REQUEST\0".as_ptr()) as *mut u8);
        },
        59 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_BSS_TM_RESPONSE\0".as_ptr()) as *mut u8);
        },
        60 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_NOTIF_REQUEST\0".as_ptr()) as *mut u8);
        },
        61 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_NOTIF_RESPONSE\0".as_ptr()) as *mut u8);
        },
        62 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_FMS_REQ\0".as_ptr()) as *mut u8);
        },
        63 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_FMS_RESP\0".as_ptr()) as *mut u8);
        },
        64 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_TFS_REQ\0".as_ptr()) as *mut u8);
        },
        65 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_TFS_RESP\0".as_ptr()) as *mut u8);
        },
        66 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_TFS_NOTIFY\0".as_ptr()) as *mut u8);
        },
        67 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_SLEEP_REQ\0".as_ptr()) as *mut u8);
        },
        68 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_SLEEP_RESP\0".as_ptr()) as *mut u8);
        },
        69 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_TIM_REQ\0".as_ptr()) as *mut u8);
        },
        70 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WNM_TIM_RESP\0".as_ptr()) as *mut u8);
        },
        73 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_SETUP_REQ\0".as_ptr()) as *mut u8);
        },
        74 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_SETUP_RSP\0".as_ptr()) as *mut u8);
        },
        75 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_SETUP_CNF\0".as_ptr()) as *mut u8);
        },
        76 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        77 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_PEER_TRAFFIC_IND\0".as_ptr()) as *mut u8);
        },
        78 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_CH_SWITCH_REQ\0".as_ptr()) as *mut u8);
        },
        79 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_CH_SWITCH_RSP\0".as_ptr()) as *mut u8);
        },
        80 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_PEER_PSM_REQUEST\0".as_ptr()) as *mut u8);
        },
        81 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_PEER_PSM_RESPONSE\0".as_ptr()) as *mut u8);
        },
        82 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_PEER_TRAFFIC_RSP\0".as_ptr()) as *mut u8);
        },
        83 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TDLS_DIS_REQ\0".as_ptr()) as *mut u8);
        },
        84 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_LINK_METRIC_REPORT\0".as_ptr()) as *mut u8);
        },
        85 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_HWMP_PATH_SELECTION\0".as_ptr()) as *mut u8);
        },
        86 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_GATE_ANNOUNCEMENT\0".as_ptr()) as *mut u8);
        },
        87 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_CONGESTION_CONTROL_NOTIFICATION\0".as_ptr()) as *mut u8);
        },
        88 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_MCCA_SETUP_REQUEST\0".as_ptr()) as *mut u8);
        },
        89 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_MCCA_SETUP_REPLY\0".as_ptr()) as *mut u8);
        },
        90 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_MCCA_ADVERTISEMENT_REQUEST\0".as_ptr()) as *mut u8);
        },
        91 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_MCCA_ADVERTISEMENT\0".as_ptr()) as *mut u8);
        },
        92 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_MCCA_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        93 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_TBTT_ADJUSTMENT_REQUEST\0".as_ptr()) as *mut u8);
        },
        94 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MESH_TBTT_ADJUSTMENT_RESPONSE\0".as_ptr()) as *mut u8);
        },
        95 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SP_MESH_PEERING_OPEN\0".as_ptr()) as *mut u8);
        },
        96 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SP_MESH_PEERING_CONFIRM\0".as_ptr()) as *mut u8);
        },
        97 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SP_MESH_PEERING_CLOSE\0".as_ptr()) as *mut u8);
        },
        98 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SP_MGK_INFORM\0".as_ptr()) as *mut u8);
        },
        99 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SP_MGK_ACK\0".as_ptr()) as *mut u8);
        },
        100 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WMM_QOS_SETUP_REQ\0".as_ptr()) as *mut u8);
        },
        101 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WMM_QOS_SETUP_RESP\0".as_ptr()) as *mut u8);
        },
        102 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_WMM_QOS_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        103 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_VHT_COMPRESSED_BF\0".as_ptr()) as *mut u8);
        },
        104 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_VHT_GID_NOTIF\0".as_ptr()) as *mut u8);
        },
        105 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_VHT_OPMODE_NOTIF\0".as_ptr()) as *mut u8);
        },
        106 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GAS_INITIAL_REQUEST\0".as_ptr()) as *mut u8);
        },
        107 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GAS_INITIAL_RESPONSE\0".as_ptr()) as *mut u8);
        },
        108 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GAS_COMEBACK_REQUEST\0".as_ptr()) as *mut u8);
        },
        109 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GAS_COMEBACK_RESPONSE\0".as_ptr()) as *mut u8);
        },
        110 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_SETUP_REQ\0".as_ptr()) as *mut u8);
        },
        111 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_SETUP_RSP\0".as_ptr()) as *mut u8);
        },
        112 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_TEAR_DOWN\0".as_ptr()) as *mut u8);
        },
        113 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_ACK_REQ\0".as_ptr()) as *mut u8);
        },
        114 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_ACK_RSP\0".as_ptr()) as *mut u8);
        },
        115 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FST_ON_CHANNEL_TUNNEL\0".as_ptr()) as *mut u8);
        },
        116 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SCS_REQ\0".as_ptr()) as *mut u8);
        },
        117 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_SCS_RSP\0".as_ptr()) as *mut u8);
        },
        118 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GROUP_MEMBERSHIP_REQ\0".as_ptr()) as *mut u8);
        },
        119 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_GROUP_MEMBERSHIP_RSP\0".as_ptr()) as *mut u8);
        },
        120 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MCSC_REQ\0".as_ptr()) as *mut u8);
        },
        121 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_MCSC_RSP\0".as_ptr()) as *mut u8);
        },
        122 => '__kf_sw_1: {
            return ((b"MGMT_FRAME_TYPE_ALL\0".as_ptr()) as *mut u8);
        },
        123 => '__kf_sw_1: {
            return ((b"MGMT_CTRL_FRAME\0".as_ptr()) as *mut u8);
        },
        124 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TWT_SETUP\0".as_ptr()) as *mut u8);
        },
        125 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TWT_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        126 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_TWT_INFORMATION\0".as_ptr()) as *mut u8);
        },
        127 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_T2LM_REQUEST\0".as_ptr()) as *mut u8);
        },
        128 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_T2LM_RESPONSE\0".as_ptr()) as *mut u8);
        },
        129 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_T2LM_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        130 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_EPCS_REQUEST\0".as_ptr()) as *mut u8);
        },
        131 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_EPCS_RESPONSE\0".as_ptr()) as *mut u8);
        },
        132 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_EHT_EPCS_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        133 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FTM_REQUEST\0".as_ptr()) as *mut u8);
        },
        134 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FTM_RESPONSE\0".as_ptr()) as *mut u8);
        },
        135 => '__kf_sw_1: {
            return ((b"MGMT_ACTION_FILS_DISCOVERY\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"MGMT_UNKNOWN\0".as_ptr()) as *mut u8);
}

// source line 1167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mgmt_txrx_frame_hex_dump(mut frame_data: *mut core::ffi::c_void, mut frame_len: i32, mut is_tx: bool) {
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut mgmt_type: u8 = 0 as u8;
    let mut mgmt_subtype: u8 = 0 as u8;
    let mut frm_type: i32 = 0 as i32;
    let mut mpdu_data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((((frame_len) as u64)) < ((24u64))) {
        __qdf_trace_noop((((75 as i32)) as u32), ((b"frame len %d less than hdr size\0".as_ptr()) as *const u8), frame_len);
        return;
    }
    wh = ((frame_data) as *mut ieee80211_frame);
    mgmt_type = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) as u8);
    mgmt_subtype = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as u8);
    if ((((mgmt_type) as i32)) != ((0 as i32))) {
        __qdf_trace_noop((((75 as i32)) as u32), ((b"frame type %d not mgmt type\0".as_ptr()) as *const u8), ((mgmt_type) as i32));
        return;
    }
    mpdu_data_ptr = (((frame_data) as *mut u8)).wrapping_offset(((24u64)) as isize);
    frm_type = mgmt_txrx_get_frm_type(mgmt_subtype, mpdu_data_ptr);
    __qdf_trace_noop((((75 as i32)) as u32), ((b"%s MGMT: %s(%d) seq %d len %d:\0".as_ptr()) as *const u8), (if (((is_tx) as i32)) != 0 { ((b"TX\0".as_ptr()) as *mut u8) } else { ((b"RX\0".as_ptr()) as *mut u8) }), mgmt_txrx_get_frm_type_string(frm_type), frm_type, (((((*((((((&raw mut (*(wh)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) >> (((4 as i32)) as u32)), frame_len);
    qdf_trace_hex_dump((((75 as i32)) as u32), (((8 as i32)) as u32), frame_data, frame_len);
}

// source line 1250
unsafe extern "C" fn simulation_frame_update(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut sk_buff, mut rx_param: *mut mgmt_rx_event_params) -> u32 {
    return (0 as u32);
}

// source line 1269
unsafe extern "C" fn wlan_mgmt_rx_beacon_rate_limit(mut psoc: *mut wlan_objmgr_psoc, mut mgmt_rx_params: *mut mgmt_rx_event_params) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    pdev = wlan_objmgr_get_pdev_by_id(psoc, (*(mgmt_rx_params)).pdev_id, (((3 as i32)) as u32));
    if ((!(pdev).is_null()) && (((((((*(pdev)).pdev_objmgr).bcn).bcn_rate_limit) as i32)) != 0)) {
        let mut b_limit: u64 = qdf_do_div(((wlan_pdev_get_max_beacon_count(pdev)).wrapping_mul(wlan_pdev_get_max_beacon_limit(pdev))), (((100 as i32)) as u32));
        wlan_pdev_incr_wlan_beacon_count(pdev);
        if ((wlan_pdev_get_wlan_beacon_count(pdev)) >= (wlan_pdev_get_max_beacon_count(pdev))) {
            wlan_pdev_set_wlan_beacon_count(pdev, (0 as u64));
        }
        if ((wlan_pdev_get_wlan_beacon_count(pdev)) >= (b_limit)) {
            wlan_pdev_incr_dropped_beacon_count(pdev);
            wlan_objmgr_pdev_release_ref(pdev, (((3 as i32)) as u32));
            return (((1 as i32)) as u32);
        }
    }
    if !(pdev).is_null() {
        wlan_objmgr_pdev_release_ref(pdev, (((3 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1312
unsafe extern "C" fn wlan_mgmt_txrx_rx_handler_list_copy(mut rx_handler: *mut mgmt_rx_handler, mut rx_handler_head: *mut *mut mgmt_rx_handler, mut rx_handler_tail: *mut *mut mgmt_rx_handler) -> u32 {
    let mut rx_handler_node: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    '__kf_loop_1: while !(rx_handler).is_null() {
        rx_handler_node = ((qdf_mem_malloc_atomic_fl((24u64), ((b"wlan_mgmt_txrx_rx_handler_list_copy\0".as_ptr()) as *const u8), (((1321 as i32)) as u32))) as *mut mgmt_rx_handler);
        if (!(!(rx_handler_node).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't allocate memory for rx handler node\0".as_ptr()) as *const u8), ((b"wlan_mgmt_txrx_rx_handler_list_copy\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return (((2 as i32)) as u32);
        }
        (*(rx_handler_node)).comp_id = (*(rx_handler)).comp_id;
        (*(rx_handler_node)).rx_cb = (*(rx_handler)).rx_cb;
        (*(rx_handler_node)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
        if (!(!((*(rx_handler_head))).is_null())) {
            (*(rx_handler_head)) = rx_handler_node;
            (*(rx_handler_tail)) = (*(rx_handler_head));
        } else {
            (*((*(rx_handler_tail)))).next = rx_handler_node;
            (*(rx_handler_tail)) = (*((*(rx_handler_tail)))).next;
        }
        rx_handler = (*(rx_handler)).next;
    }
    return (0 as u32);
}

// source line 1345
unsafe extern "C" fn mgmt_rx_is_bssid_valid(mut mac_addr: *mut qdf_mac_addr) -> bool {
    if (((((qdf_is_macaddr_group(mac_addr)) as i32)) != 0) || ((((qdf_is_macaddr_zero(((mac_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_rx_frame_handler(mut psoc: *mut wlan_objmgr_psoc, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params) -> u32 {
    let mut mgmt_txrx_psoc_ctx: *mut mgmt_txrx_priv_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_psoc_context);
    let mut wh: *mut ieee80211_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_frame);
    let mut copy_buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut mgmt_type: u8 = 0 as u8;
    let mut mgmt_subtype: u8 = 0 as u8;
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mpdu_data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut frm_type: i32 = 0 as i32;
    let mut rx_handler: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    let mut rx_handler_head: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    let mut rx_handler_tail: *mut mgmt_rx_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ivp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buflen: u16 = 0 as u16;
    let mut len: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut is_from_addr_valid: bool = false;
    let mut is_bssid_valid: bool = false;
    let mut curr_pn: u64 = 0 as u64;
    let mut prev_pn: u64 = 0 as u64;
    let mut pn: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_rx_handler_mem_free: {
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        rx_handler_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
        rx_handler_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_rx_handler);
        ivp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as u16);
        status = (0 as u32);
        if (!(!(buf).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buffer passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_rx_frame_handler\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ctx passed is NULL\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_rx_frame_handler\0".as_ptr()) as *const u8));
            qdf_nbuf_free(buf);
            return (((4 as i32)) as u32);
        }
        data = qdf_nbuf_data(buf);
        wh = ((data) as *mut ieee80211_frame);
        buflen = ((qdf_nbuf_len(buf)) as u16);
        mgmt_type = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((12 as i32)))) as u8);
        mgmt_subtype = (((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) as u8);
        if ((((((mgmt_type) as i32)) != ((0 as i32)))) && (((((mgmt_type) as i32)) != ((4 as i32))))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rx event doesn't contain a mgmt/ctrl packet, %d\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_rx_frame_handler\0".as_ptr()) as *const u8), ((mgmt_type) as i32));
            qdf_nbuf_free(buf);
            return (((16 as i32)) as u32);
        }
        is_from_addr_valid = mgmt_rx_is_bssid_valid((((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *mut qdf_mac_addr));
        is_bssid_valid = mgmt_rx_is_bssid_valid((((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *mut qdf_mac_addr));
        if (((!(is_from_addr_valid))) && ((!(is_bssid_valid)))) {
            __qdf_trace_noop_ret((((75 as i32)) as u32), ((b"from addr %pM bssid addr %pM both not valid, dropping them\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
            qdf_nbuf_free(buf);
            return (((16 as i32)) as u32);
        }
        if ((((((((mgmt_type) as i32)) == ((0 as i32)))) && (((((((mgmt_subtype) as i32)) == ((128 as i32)))) || (((((mgmt_subtype) as i32)) == ((80 as i32)))))))) && ((!((((((is_from_addr_valid) as i32)) != 0) && ((((is_bssid_valid) as i32)) != 0)))))) {
            __qdf_trace_noop_ret((((75 as i32)) as u32), ((b"from addr %pM bssid addr %pM not valid, modifying them\0".as_ptr()) as *const u8), (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((&raw mut (*(wh)).i_addr3)) as *mut u8));
            if (!(is_from_addr_valid)) {
                qdf_mem_copy((((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                qdf_mem_copy((((((&raw mut (*(wh)).i_addr3)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            }
        }
        mpdu_data_ptr = (qdf_nbuf_data(buf)).wrapping_offset(((24u64)) as isize);
        if ((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((128 as i32)))) != 0 {
            { let __old = mpdu_data_ptr; let __nv = __old.wrapping_offset(((4 as i32)) as isize); mpdu_data_ptr = __nv; __nv };
            len = (((4 as i32)) as u16);
            __qdf_trace_noop_ret((((75 as i32)) as u32), ((b"HT control field present!\0".as_ptr()) as *const u8));
        }
        if ((((((((((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0) && ((!(qdf_is_macaddr_group((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr))))))) && ((!(qdf_is_macaddr_broadcast((((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
            if ((((buflen) as u64)) > ((28 as u64))) {
                ivp = ((data).wrapping_offset(((24u64)) as isize)).wrapping_offset((((len) as i32)) as isize);
            }
            if ((!(ivp).is_null()) && (((((((*(ivp).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32 as i32)))) != 0)) {
                if ((((buflen) as u64)) <= ((32 as u64))) {
                    qdf_nbuf_free(buf);
                    return (((16 as i32)) as u32);
                }
                { let __old = mpdu_data_ptr; let __nv = __old.wrapping_offset(((8 as i32)) as isize); mpdu_data_ptr = __nv; __nv };
            } else {
                if ((((buflen) as u64)) <= ((28 as u64))) {
                    qdf_nbuf_free(buf);
                    return (((16 as i32)) as u32);
                }
                { let __old = mpdu_data_ptr; let __nv = __old.wrapping_offset(((4 as i32)) as isize); mpdu_data_ptr = __nv; __nv };
            }
        }
        if ((((mgmt_type) as i32)) == ((0 as i32))) {
            frm_type = mgmt_txrx_get_frm_type(mgmt_subtype, mpdu_data_ptr);
            if ((frm_type) == (((-1i128) as i32))) {
                __qdf_trace_noop_ret((((75 as i32)) as u32), ((b"Unspecified mgmt frame type fc: %x %x\0".as_ptr()) as *const u8), (((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(wh)).i_fc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32));
                qdf_nbuf_free(buf);
                return (((16 as i32)) as u32);
            }
        } else {
            frm_type = (123 as i32);
        }
        if ((((((mgmt_type) as i32)) == ((0 as i32)))) && ((!(((((((((mgmt_subtype) as i32)) == ((128 as i32)))) || (((((mgmt_subtype) as i32)) == ((80 as i32)))))) || (((((mgmt_subtype) as i32)) == ((64 as i32))))))))) {
            __qdf_trace_noop((((75 as i32)) as u32), ((b"Rcvd mgmt frame subtype %x (frame type %u) from %pM, seq_num = %d, rssi = %d tsf_delta: %u\0".as_ptr()) as *const u8), ((mgmt_subtype) as i32), frm_type, (((&raw mut (*(wh)).i_addr2)) as *mut u8), (((((*((((((&raw mut (*(wh)).i_seq)) as *mut u8)) as *mut u16)))) as i32)) >> (((4 as i32)) as u32)), (*(mgmt_rx_params)).rssi, (*(mgmt_rx_params)).tsf_delta);
        }
        if ((((((mgmt_type) as i32)) == ((0 as i32)))) && (((((((((((((((*(mgmt_rx_params)).status) as i32)) & ((128 as i32)))) != 0) || (((((((*(mgmt_rx_params)).status) as i32)) & ((1 as i32)))) != 0))) || (((((((*(mgmt_rx_params)).status) as i32)) & ((8 as i32)))) != 0))) || (((((((*(mgmt_rx_params)).status) as i32)) & ((16 as i32)))) != 0))) || (((((((*(mgmt_rx_params)).status) as i32)) & ((32 as i32)))) != 0)))) {
            pn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            pn = (((&raw mut ((*(mgmt_rx_params)).pn_params).curr_pn)) as *mut u8);
            curr_pn = (*(((pn) as *mut u64)));
            pn = (((&raw mut ((*(mgmt_rx_params)).pn_params).prev_pn)) as *mut u8);
            prev_pn = (*(((pn) as *mut u64)));
            __qdf_trace_noop((((75 as i32)) as u32), ((b"Current PN=0x%llx Previous PN=0x%llx. Packet dumped below\0".as_ptr()) as *const u8), curr_pn, prev_pn);
            qdf_trace_hex_dump((((75 as i32)) as u32), (((8 as i32)) as u32), ((data) as *mut core::ffi::c_void), ((buflen) as i32));
        }
        if (simulation_frame_update(psoc, buf, mgmt_rx_params)) != 0 {
            return (((16 as i32)) as u32);
        }
        mgmt_txrx_psoc_ctx = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_psoc_context);
        qdf_spin_lock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock), ((b"tgt_mgmt_txrx_rx_frame_handler\0".as_ptr()) as *const u8));
        rx_handler = (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset((frm_type) as isize));
        if !(rx_handler).is_null() {
            status = wlan_mgmt_txrx_rx_handler_list_copy(rx_handler, (((&raw mut (rx_handler_head))) as *mut *mut mgmt_rx_handler), (((&raw mut (rx_handler_tail))) as *mut *mut mgmt_rx_handler));
            if ((status) != ((0 as u32))) {
                qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
                qdf_nbuf_free(buf);
                break '__lbl_rx_handler_mem_free;
            }
        }
        if ((((mgmt_type) as i32)) == ((0 as i32))) {
            rx_handler = (*((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_rx_comp_cb)) as *mut *mut mgmt_rx_handler)).wrapping_offset(((122 as i32)) as isize));
            if !(rx_handler).is_null() {
                status = wlan_mgmt_txrx_rx_handler_list_copy(rx_handler, (((&raw mut (rx_handler_head))) as *mut *mut mgmt_rx_handler), (((&raw mut (rx_handler_tail))) as *mut *mut mgmt_rx_handler));
                if ((status) != ((0 as u32))) {
                    qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
                    qdf_nbuf_free(buf);
                    break '__lbl_rx_handler_mem_free;
                }
            }
        }
        if (!(!(rx_handler_head).is_null())) {
            qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
            __qdf_trace_noop((((75 as i32)) as u32), ((b"No rx callback registered for frm_type: %d\0".as_ptr()) as *const u8), frm_type);
            qdf_nbuf_free(buf);
            return (((16 as i32)) as u32);
        }
        qdf_spin_unlock_bh((((&raw mut (*(mgmt_txrx_psoc_ctx)).mgmt_txrx_psoc_ctx_lock)) as *mut qdf_spinlock));
        if ((((((mgmt_subtype) as i32)) == ((128 as i32)))) && (((((((*(mgmt_rx_params)).is_conn_ap).is_conn_ap_frm) as i32)) == ((0 as i32))))) {
            status = wlan_mgmt_rx_beacon_rate_limit(psoc, mgmt_rx_params);
            if (((0 as u32)) != (status)) {
                qdf_nbuf_free(buf);
                break '__lbl_rx_handler_mem_free;
            }
        }
        mac_addr = (((&raw mut (*(wh)).i_addr2)) as *mut u8);
        peer = wlan_objmgr_get_peer(psoc, (*(mgmt_rx_params)).pdev_id, ((mac_addr) as *const u8), (((3 as i32)) as u32));
        if (((!(!(peer).is_null()))) && ((!(qdf_is_macaddr_broadcast((((((((&raw mut (*(wh)).i_addr1)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
            mac_addr = (((&raw mut (*(wh)).i_addr1)) as *mut u8);
            peer = wlan_objmgr_get_peer(psoc, (*(mgmt_rx_params)).pdev_id, ((mac_addr) as *const u8), (((3 as i32)) as u32));
        }
        rx_handler = rx_handler_head;
        '__kf_loop_1: while !((*(rx_handler)).next).is_null() {
            copy_buf = qdf_nbuf_clone(buf);
            if (!(!(copy_buf).is_null())) {
                rx_handler = (*(rx_handler)).next;
                continue '__kf_loop_1;
            }
            (((*(rx_handler)).rx_cb).unwrap_unchecked())(psoc, peer, copy_buf, mgmt_rx_params, frm_type);
            rx_handler = (*(rx_handler)).next;
        }
        (((*(rx_handler)).rx_cb).unwrap_unchecked())(psoc, peer, buf, mgmt_rx_params, frm_type);
        if !(peer).is_null() {
            wlan_objmgr_peer_release_ref(peer, (((3 as i32)) as u32));
        }
    } // label: rx_handler_mem_free
    '__kf_loop_2: while !(rx_handler_head).is_null() {
        rx_handler = rx_handler_head;
        rx_handler_head = (*(rx_handler_head)).next;
        __qdf_mem_free(((rx_handler) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 1625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_tx_completion_handler(mut pdev: *mut wlan_objmgr_pdev, mut desc_id: u32, mut status: u32, mut tx_compl_params: *mut core::ffi::c_void) -> u32 {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut cb_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_compl_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, bool) -> u32>::None);
    let mut ota_comp_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut sk_buff, u32, *mut core::ffi::c_void) -> u32>::None);
    let mut nbuf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_no_registered_cb: {
        mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt txrx context empty for pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_tx_completion_handler\0".as_ptr()) as *const u8), pdev);
            return (((29 as i32)) as u32);
        }
        if ((desc_id) >= ((((64 as i32)) as u32))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc_id:%u is out of bounds\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_tx_completion_handler\0".as_ptr()) as *const u8), desc_id);
            return (((4 as i32)) as u32);
        }
        mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((desc_id) as isize))) as *mut mgmt_txrx_desc_elem_t);
        if (((!(!(mgmt_desc).is_null()))) || ((!((*(mgmt_desc)).in_use)))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt desc empty for id %d pdev %pK \0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_tx_completion_handler\0".as_ptr()) as *const u8), desc_id, pdev);
            return (((29 as i32)) as u32);
        }
        tx_compl_cb = (*(mgmt_desc)).tx_dwnld_cmpl_cb;
        ota_comp_cb = (*(mgmt_desc)).tx_ota_cmpl_cb;
        nbuf = (*(mgmt_desc)).nbuf;
        if !((*(mgmt_desc)).context).is_null() {
            cb_context = (*(mgmt_desc)).context;
        } else {
            cb_context = (((*(mgmt_desc)).peer) as *mut core::ffi::c_void);
        }
        if (((!((tx_compl_cb).is_some()))) && ((!((ota_comp_cb).is_some())))) {
            qdf_nbuf_free(nbuf);
            break '__lbl_no_registered_cb;
        }
        if (tx_compl_cb).is_some() {
            ((tx_compl_cb).unwrap_unchecked())(cb_context, nbuf, (status) != 0);
        }
        if (ota_comp_cb).is_some() {
            ((ota_comp_cb).unwrap_unchecked())(cb_context, nbuf, status, tx_compl_params);
        }
    } // label: no_registered_cb
    wlan_objmgr_peer_release_ref((*(mgmt_desc)).peer, (((4 as i32)) as u32));
    wlan_mgmt_txrx_desc_put(mgmt_txrx_pdev_ctx, desc_id);
    return (0 as u32);
    0 as u32
}

// source line 1700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_get_nbuf_from_desc_id(mut pdev: *mut wlan_objmgr_pdev, mut desc_id: u32) -> *mut sk_buff {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_fail: {
        mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt txrx context empty for pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_nbuf_from_desc_id\0".as_ptr()) as *const u8), pdev);
            break '__lbl_fail;
        }
        if ((desc_id) >= ((((64 as i32)) as u32))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc_id:%u is out of bounds\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_nbuf_from_desc_id\0".as_ptr()) as *const u8), desc_id);
            break '__lbl_fail;
        }
        mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((desc_id) as isize))) as *mut mgmt_txrx_desc_elem_t);
        if (((!(!(mgmt_desc).is_null()))) || ((!((*(mgmt_desc)).in_use)))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt descriptor unavailable for id %d pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_nbuf_from_desc_id\0".as_ptr()) as *const u8), desc_id, pdev);
            break '__lbl_fail;
        }
        buf = (*(mgmt_desc)).nbuf;
        return buf;
    } // label: fail
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff)
}

// source line 1734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_get_peer_from_desc_id(mut pdev: *mut wlan_objmgr_pdev, mut desc_id: u32) -> *mut wlan_objmgr_peer {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    '__lbl_fail: {
        mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt txrx context empty for pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_peer_from_desc_id\0".as_ptr()) as *const u8), pdev);
            break '__lbl_fail;
        }
        mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((desc_id) as isize))) as *mut mgmt_txrx_desc_elem_t);
        if (((!(!(mgmt_desc).is_null()))) || ((!((*(mgmt_desc)).in_use)))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt descriptor unavailable for id %d pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_peer_from_desc_id\0".as_ptr()) as *const u8), desc_id, pdev);
            break '__lbl_fail;
        }
        peer = (*(mgmt_desc)).peer;
        return peer;
    } // label: fail
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer)
}

// source line 1764
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_get_vdev_id_from_desc_id(mut pdev: *mut wlan_objmgr_pdev, mut desc_id: u32) -> u8 {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut mgmt_desc: *mut mgmt_txrx_desc_elem_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_desc_elem_t);
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_fail: {
        mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt txrx context empty for pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_vdev_id_from_desc_id\0".as_ptr()) as *const u8), pdev);
            break '__lbl_fail;
        }
        if ((desc_id) >= ((((64 as i32)) as u32))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: desc_id:%u is out of bounds\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_vdev_id_from_desc_id\0".as_ptr()) as *const u8), desc_id);
            break '__lbl_fail;
        }
        mgmt_desc = ((((((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).pool).wrapping_offset((desc_id) as isize))) as *mut mgmt_txrx_desc_elem_t);
        if (((!(!(mgmt_desc).is_null()))) || ((!((*(mgmt_desc)).in_use)))) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt descriptor unavailable for id %d pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_vdev_id_from_desc_id\0".as_ptr()) as *const u8), desc_id, pdev);
            break '__lbl_fail;
        }
        vdev_id = (*(mgmt_desc)).vdev_id;
        return vdev_id;
    } // label: fail
    return (((255 as i32)) as u8);
    0 as u8
}

// source line 1798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_get_free_desc_pool_count(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut mgmt_txrx_pdev_ctx: *mut mgmt_txrx_priv_pdev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mgmt_txrx_priv_pdev_context);
    let mut free_desc_count: u32 = 0 as u32;
    '__lbl_fail: {
        free_desc_count = (4294967295 as u32);
        mgmt_txrx_pdev_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((1 as i32)) as u32))) as *mut mgmt_txrx_priv_pdev_context);
        if (!(!(mgmt_txrx_pdev_ctx).is_null())) {
            qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Mgmt txrx context empty for pdev %pK\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_get_free_desc_pool_count\0".as_ptr()) as *const u8), pdev);
            break '__lbl_fail;
        }
        free_desc_count = qdf_list_size((((&raw mut ((*(mgmt_txrx_pdev_ctx)).mgmt_desc_pool).free_list)) as *mut qdf_list_s));
    } // label: fail
    return free_desc_count;
    0 as u32
}

// source line 1820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_register_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mgmt_txrx_tx_ops: *mut wlan_lmac_if_mgmt_txrx_tx_ops = wlan_psoc_get_mgmt_txrx_txops(psoc);
    if (!(!(mgmt_txrx_tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txops is null for mgmt txrx module\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_register_ev_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((*(mgmt_txrx_tx_ops)).reg_ev_handler).is_some() {
        return (((*(mgmt_txrx_tx_ops)).reg_ev_handler).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 1837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_unregister_ev_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mgmt_txrx_tx_ops: *mut wlan_lmac_if_mgmt_txrx_tx_ops = wlan_psoc_get_mgmt_txrx_txops(psoc);
    if (!(!(mgmt_txrx_tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txops is null for mgmt txrx module\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_unregister_ev_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if ((*(mgmt_txrx_tx_ops)).unreg_ev_handler).is_some() {
        return (((*(mgmt_txrx_tx_ops)).unreg_ev_handler).unwrap_unchecked())(psoc);
    }
    return (0 as u32);
}

// source line 1853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_process_rx_frame(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mgmt_txrx_tx_ops: *mut wlan_lmac_if_mgmt_txrx_tx_ops = wlan_pdev_get_mgmt_txrx_txops(pdev);
    if (!(!(mgmt_txrx_tx_ops).is_null())) {
        qdf_trace_msg((((75 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: txops is null for mgmt txrx module\0".as_ptr()) as *const u8), ((b"tgt_mgmt_txrx_process_rx_frame\0".as_ptr()) as *const u8));
        qdf_nbuf_free(buf);
        free_mgmt_rx_event_params(mgmt_rx_params);
        return (((29 as i32)) as u32);
    }
    status = (((*(mgmt_txrx_tx_ops)).rx_frame_legacy_handler).unwrap_unchecked())(pdev, buf, mgmt_rx_params);
    free_mgmt_rx_event_params(mgmt_rx_params);
    return status;
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mgmt_txrx_rx_frame_entry(mut pdev: *mut wlan_objmgr_pdev, mut buf: *mut sk_buff, mut mgmt_rx_params: *mut mgmt_rx_event_params) -> u32 {
    return tgt_mgmt_rx_reo_frame_handler(pdev, buf, mgmt_rx_params);
}

