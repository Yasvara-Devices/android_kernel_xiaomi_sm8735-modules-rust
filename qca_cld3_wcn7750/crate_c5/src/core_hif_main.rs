// ===========================================================================
// LAYER 1: Module Core Logic — hif_main
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/hif/src/hif_main.c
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
    pub static qwlan_hw_list: [qwlan_hw; 40] = unsafe { { let mut __init: [qwlan_hw; 40] = core::mem::zeroed();
__init[0].id = (((83886080 as i32)) as u32);
__init[0].subid = (0 as u32);
__init[0].name = ((b"QCA6174_REV1\0".as_ptr()) as *const u8);
__init[1].id = (((83886081 as i32)) as u32);
__init[1].subid = (((1 as i32)) as u32);
__init[1].name = ((b"QCA6174_REV1_1\0".as_ptr()) as *const u8);
__init[2].id = (((83886083 as i32)) as u32);
__init[2].subid = (((2 as i32)) as u32);
__init[2].name = ((b"QCA6174_REV1_3\0".as_ptr()) as *const u8);
__init[3].id = (((83951616 as i32)) as u32);
__init[3].subid = (((4 as i32)) as u32);
__init[3].name = ((b"QCA6174_REV2_1\0".as_ptr()) as *const u8);
__init[4].id = (((83951616 as i32)) as u32);
__init[4].subid = (((5 as i32)) as u32);
__init[4].name = ((b"QCA6174_REV2_2\0".as_ptr()) as *const u8);
__init[5].id = (((84017152 as i32)) as u32);
__init[5].subid = (((6 as i32)) as u32);
__init[5].name = ((b"QCA6174_REV2.3\0".as_ptr()) as *const u8);
__init[6].id = (((84017152 as i32)) as u32);
__init[6].subid = (((8 as i32)) as u32);
__init[6].name = ((b"QCA6174_REV3\0".as_ptr()) as *const u8);
__init[7].id = (((84017152 as i32)) as u32);
__init[7].subid = (((9 as i32)) as u32);
__init[7].name = ((b"QCA6174_REV3_1\0".as_ptr()) as *const u8);
__init[8].id = (((84082688 as i32)) as u32);
__init[8].subid = (((10 as i32)) as u32);
__init[8].name = ((b"AR6320_REV3_2_VERSION\0".as_ptr()) as *const u8);
__init[9].id = (((1342439424 as i32)) as u32);
__init[9].subid = (0 as u32);
__init[9].name = ((b"QCA6390_V1\0".as_ptr()) as *const u8);
__init[10].id = (((1342570496 as i32)) as u32);
__init[10].subid = (0 as u32);
__init[10].name = ((b"QCA6490_V1\0".as_ptr()) as *const u8);
__init[11].id = (((1073741824 as i32)) as u32);
__init[11].subid = (0 as u32);
__init[11].name = ((b"WCN3990_V1\0".as_ptr()) as *const u8);
__init[12].id = (((1073807360 as i32)) as u32);
__init[12].subid = (0 as u32);
__init[12].name = ((b"WCN3990_V2\0".as_ptr()) as *const u8);
__init[13].id = (((1073807362 as i32)) as u32);
__init[13].subid = (0 as u32);
__init[13].name = ((b"WCN3990_V2.1\0".as_ptr()) as *const u8);
__init[14].id = (((1073938433 as i32)) as u32);
__init[14].subid = (0 as u32);
__init[14].name = ((b"WCN3998\0".as_ptr()) as *const u8);
__init[15].id = (((84148224 as i32)) as u32);
__init[15].subid = (((12 as i32)) as u32);
__init[15].name = ((b"QCA9379_REV1\0".as_ptr()) as *const u8);
__init[16].id = (((84148224 as i32)) as u32);
__init[16].subid = (((13 as i32)) as u32);
__init[16].name = ((b"QCA9379_REV1_1\0".as_ptr()) as *const u8);
__init[17].id = (3735928559 as u32);
__init[17].subid = (((15 as i32)) as u32);
__init[17].name = ((b"MANGO_V1\0".as_ptr()) as *const u8);
__init[18].id = (((1075904768 as i32)) as u32);
__init[18].subid = (0 as u32);
__init[18].name = ((b"PEACH_V1\0".as_ptr()) as *const u8);
__init[19].id = (((1075905024 as i32)) as u32);
__init[19].subid = (0 as u32);
__init[19].name = ((b"PEACH_V2\0".as_ptr()) as *const u8);
__init[20].id = (((1075249408 as i32)) as u32);
__init[20].subid = (0 as u32);
__init[20].name = ((b"KIWI_V1\0".as_ptr()) as *const u8);
__init[21].id = (((1075249664 as i32)) as u32);
__init[21].subid = (0 as u32);
__init[21].name = ((b"KIWI_V2\0".as_ptr()) as *const u8);
__init[22].id = (((1075052816 as i32)) as u32);
__init[22].subid = (0 as u32);
__init[22].name = ((b"WCN6750_V1\0".as_ptr()) as *const u8);
__init[23].id = (((1075052832 as i32)) as u32);
__init[23].subid = (0 as u32);
__init[23].name = ((b"WCN6750_V2\0".as_ptr()) as *const u8);
__init[24].id = (((1076232448 as i32)) as u32);
__init[24].subid = (0 as u32);
__init[24].name = ((b"WCN7750_V1\0".as_ptr()) as *const u8);
__init[25].id = (((1076429056 as i32)) as u32);
__init[25].subid = (0 as u32);
__init[25].name = ((b"QCC2072_V1\0".as_ptr()) as *const u8);
__init[26].id = (((1075839232 as i32)) as u32);
__init[26].subid = (0 as u32);
__init[26].name = ((b"WCN6450_V1\0".as_ptr()) as *const u8);
__init[27].id = (((1074532881 as i32)) as u32);
__init[27].subid = (0 as u32);
__init[27].name = ((b"QCA6490\0".as_ptr()) as *const u8);
__init[28].id = (((1074528768 as i32)) as u32);
__init[28].subid = (0 as u32);
__init[28].name = ((b"QCA6490\0".as_ptr()) as *const u8);
__init[29].id = (((1074528784 as i32)) as u32);
__init[29].subid = (0 as u32);
__init[29].name = ((b"QCA6490\0".as_ptr()) as *const u8);
__init[30].id = (((1080492032 as i32)) as u32);
__init[30].subid = (0 as u32);
__init[30].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[31].id = (((1074331648 as i32)) as u32);
__init[31].subid = (0 as u32);
__init[31].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[32].id = (((1074462720 as i32)) as u32);
__init[32].subid = (0 as u32);
__init[32].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[33].id = (((1074528256 as i32)) as u32);
__init[33].subid = (0 as u32);
__init[33].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[34].id = (((1074593792 as i32)) as u32);
__init[34].subid = (0 as u32);
__init[34].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[35].id = (((1080623104 as i32)) as u32);
__init[35].subid = (0 as u32);
__init[35].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[36].id = (((1080557568 as i32)) as u32);
__init[36].subid = (0 as u32);
__init[36].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[37].id = (((1074659328 as i32)) as u32);
__init[37].subid = (0 as u32);
__init[37].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[38].id = (((1074724864 as i32)) as u32);
__init[38].subid = (0 as u32);
__init[38].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init[39].id = (((1080688640 as i32)) as u32);
__init[39].subid = (0 as u32);
__init[39].name = ((b"WCN3990\0".as_ptr()) as *const u8);
__init } };
}
use __globals::qwlan_hw_list;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_save_htc_htt_config_endpoint: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_save_htc_htt_config_endpoint ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_dev_ba: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_dev_ba ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_dev_ba_ce: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_dev_ba_ce ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_dev_ba_pmm: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_dev_ba_pmm ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_soc_version: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_soc_version ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_dev_ba_cmem: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_dev_ba_cmem ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_display_stats: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_display_stats ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_read_phy_mem_base: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_read_phy_mem_base ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_target_info_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_target_info_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_offld_flush_cb_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_offld_flush_cb_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_offld_flush_cb_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_offld_flush_cb_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_target_status: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_target_status ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_update_pipe_callback: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_update_pipe_callback ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_is_target_ready: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_is_target_ready ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_get_bandwidth_level: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_get_bandwidth_level ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_batch_send: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_batch_send ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_update_tx_ring: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_update_tx_ring ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_send_single: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_send_single ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_reg_write: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_reg_write ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_hif_reg_read: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad hif_reg_read ; .previous");

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_dump(mut hif_ctx: *mut hif_opaque_softc, mut cmd_id: u8, mut start: bool) {
    hif_trigger_dump(hif_ctx, cmd_id, start);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_target_id(mut scn: *mut hif_softc) -> *mut core::ffi::c_void {
    return (*(scn)).mem;
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_targetdef(mut hif_ctx: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (((*(scn)).targetdef) as *mut core::ffi::c_void);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_srng_init_phase(mut hif_ctx: *mut hif_opaque_softc, mut init_phase: bool) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ce_srng_based(scn) {
        hal_set_init_phase((((*(scn)).hal_soc) as *mut hal_soc_handle), init_phase);
    }
}

// source line 117
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_shutdown_notifier_cb(mut hif_ctx: *mut core::ffi::c_void) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    (*(scn)).recovery = ((1 as i32)) != 0;
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_target_recovery_in_progress(mut hif_ctx: *mut hif_opaque_softc) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (*(scn)).recovery;
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_vote_link_down(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    {
        if (!(!(scn).is_null())) {
        }
    }
    if (((*(scn)).linkstate_vote) == ((0 as i32))) {
    }
    { let __lp = ((&raw mut (*(scn)).linkstate_vote)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Down_linkstate_vote %d\0".as_ptr()) as *const u8), ((b"hif_vote_link_down\0".as_ptr()) as *const u8), (*(scn)).linkstate_vote);
    if (((*(scn)).linkstate_vote) == ((0 as i32))) {
        hif_bus_prevent_linkdown(scn, ((0 as i32)) != 0);
    }
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_vote_link_up(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    {
        if (!(!(scn).is_null())) {
        }
    }
    { let __lp = ((&raw mut (*(scn)).linkstate_vote)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Up_linkstate_vote %d\0".as_ptr()) as *const u8), ((b"hif_vote_link_up\0".as_ptr()) as *const u8), (*(scn)).linkstate_vote);
    if (((*(scn)).linkstate_vote) == ((1 as i32))) {
        hif_bus_prevent_linkdown(scn, ((1 as i32)) != 0);
    }
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_can_suspend_link(mut hif_ctx: *mut hif_opaque_softc) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    {
        if (!(!(scn).is_null())) {
        }
    }
    return (((*(scn)).linkstate_vote) == ((0 as i32)));
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_hia_item_address(mut target_type: u32, mut item_offset: u32) -> u32 {
    match ((target_type) as i128) {
        2 => '__kf_sw_1: {
            return (((((5243904 as i32)) as u32)).wrapping_add(item_offset));
        },
        3 => '__kf_sw_1: {
            return (((((5506560 as i32)) as u32)).wrapping_add(item_offset));
        },
        5 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        6 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        7 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        8 | 12 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        19 => '__kf_sw_1: {
            return (0 as u32);
        },
        9 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        15 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        17 => '__kf_sw_1: {
            return (((((4196352 as i32)) as u32)).wrapping_add(item_offset));
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_max_num_receives_reached(mut scn: *mut hif_softc, mut count: u32) -> bool {
    if ((hif_get_conparam(scn)) == ((((8 as i32)) as u32))) {
        return ((count) > ((((120 as i32)) as u32)));
    } else {
        return ((count) > ((((1024 as i32)) as u32)));
    }
    false
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn init_buffer_count(mut maxSize: u64) -> u64 {
    return maxSize;
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_save_htc_htt_config_endpoint(mut hif_ctx: *mut hif_opaque_softc, mut htc_htt_tx_endpoint: i32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn or scn->hif_sc is NULL!\0".as_ptr()) as *const u8), ((b"hif_save_htc_htt_config_endpoint\0".as_ptr()) as *const u8));
        return;
    }
    (*(scn)).htc_htt_tx_endpoint = htc_htt_tx_endpoint;
}

// source line 507
unsafe extern "C" fn hif_get_hw_name(mut info: *mut hif_target_info) -> *const u8 {
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((61 as i32)) as u32), ((b"target version = %d, target revision = %d\0".as_ptr()) as *const u8), (*(info)).target_version, (*(info)).target_revision);
    if !((*(info)).hw_name).is_null() {
        return (((*(info)).hw_name) as *const u8);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((40 as u64)))) { break '__kf_loop_1; }
            if (((((*(info)).target_version) == (((*((((&raw const (qwlan_hw_list))) as *const qwlan_hw)).wrapping_offset((i) as isize))).id))) && ((((*(info)).target_revision) == (((*((((&raw const (qwlan_hw_list))) as *const qwlan_hw)).wrapping_offset((i) as isize))).subid)))) {
                return ((*((((&raw const (qwlan_hw_list))) as *const qwlan_hw)).wrapping_offset((i) as isize))).name;
            }
        }
    }
    (*(info)).hw_name = ((__qdf_mem_malloc((((64 as i32)) as u64), ((b"hif_get_hw_name\0".as_ptr()) as *const u8), (((525 as i32)) as u32))) as *mut u8);
    if (!(!((*(info)).hw_name).is_null())) {
        return ((b"Unknown Device (nomem)\0".as_ptr()) as *const u8);
    }
    i = snprintf((*(info)).hw_name, (((64 as i32)) as u64), ((b"HW_VERSION=%x.\0".as_ptr()) as *const u8), (*(info)).target_version);
    if ((i) < ((0 as i32))) {
        return ((b"Unknown Device (snprintf failure)\0".as_ptr()) as *const u8);
    } else {
        return (((*(info)).hw_name) as *const u8);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_hw_info(mut scn: *mut hif_opaque_softc, mut version: *mut u32, mut revision: *mut u32, mut target_name: *mut *const u8) {
    let mut info: *mut hif_target_info = hif_get_target_info_handle(scn);
    let mut sc: *mut hif_softc = ((scn) as *mut hif_softc);
    if (((*(sc)).bus_type) == ((5 as i32))) {
        hif_usb_get_hw_info(sc);
    }
    (*(version)) = (*(info)).target_version;
    (*(revision)) = (*(info)).target_revision;
    (*(target_name)) = hif_get_hw_name(info);
}

// source line 566
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_dev_ba(mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    return (*(scn)).mem;
}

// source line 580
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_dev_ba_ce(mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    return (*(scn)).mem_ce;
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_dev_ba_pmm(mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    return (*(scn)).mem_pmm_base;
}

// source line 605
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_soc_version(mut hif_handle: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    return ((*(scn)).target_info).soc_version;
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_dev_ba_cmem(mut hif_handle: *mut hif_opaque_softc) -> *mut core::ffi::c_void {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    return (*(scn)).mem_cmem;
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_runtime_prevent_linkdown(mut scn: *mut hif_softc, mut is_get: bool) {
    if is_get {
        qdf_runtime_pm_prevent_suspend((((&raw mut (*(scn)).prevent_linkdown_lock)) as *mut qdf_runtime_lock));
    } else {
        qdf_runtime_pm_allow_suspend((((&raw mut (*(scn)).prevent_linkdown_lock)) as *mut qdf_runtime_lock));
    }
}

// source line 639
#[inline(always)]
unsafe extern "C" fn hif_rtpm_lock_init(mut scn: *mut hif_softc) {
    __qdf_runtime_lock_init((((&raw mut (*(scn)).prevent_linkdown_lock)) as *mut qdf_runtime_lock), ((b"&scn->prevent_linkdown_lock\0".as_ptr()) as *const u8));
}

// source line 645
#[inline(always)]
unsafe extern "C" fn hif_rtpm_lock_deinit(mut scn: *mut hif_softc) {
    qdf_runtime_lock_deinit((((&raw mut (*(scn)).prevent_linkdown_lock)) as *mut qdf_runtime_lock));
}

// source line 670
#[inline(always)]
unsafe extern "C" fn hif_get_interrupt_threshold_cfg_from_psoc(mut scn: *mut hif_softc, mut psoc: *mut wlan_objmgr_psoc) {
    if !(psoc).is_null() {
        ((*(scn)).ini_cfg).ce_status_ring_timer_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_CE_STATUS_RING_TIMER_THRESHOLD_internal) as u16);
        ((*(scn)).ini_cfg).ce_status_ring_batch_count_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_CE_STATUS_RING_BATCH_COUNT_THRESHOLD_internal) as u8);
    }
}

// source line 698
#[inline(always)]
unsafe extern "C" fn hif_get_cfg_from_psoc(mut scn: *mut hif_softc, mut psoc: *mut wlan_objmgr_psoc) {
    if !(psoc).is_null() {
        ((*(scn)).ini_cfg).disable_wake_irq = (*(cfg_psoc_get_values(psoc))).__CFG_DISABLE_WAKE_IRQ_internal;
        if pld_is_one_msi((*((*(scn)).qdf_dev)).dev) {
            __qdf_trace_noop((((61 as i32)) as u32), ((b"Disable wake IRQ once it is one MSI mode\0".as_ptr()) as *const u8));
            ((*(scn)).ini_cfg).disable_wake_irq = ((1 as i32)) != 0;
        }
        hif_get_interrupt_threshold_cfg_from_psoc(scn, psoc);
    }
}

// source line 731
unsafe extern "C" fn hif_recovery_notifier_cb(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut notif_data: *mut qdf_notifer_data = ((data) as *mut qdf_notifer_data);
    let mut notif_block: *mut qdf_notif_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_notif_block);
    let mut hif_handle: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut bus_id_invalid: bool = false;
    if (((!(!(data).is_null()))) || ((!(!(block).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    notif_block = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_notif_block) };
    hif_handle = (((*(notif_block)).priv_data) as *mut hif_softc);
    if (!(!(hif_handle).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    bus_id_invalid = hif_log_bus_info(hif_handle, (*(notif_data)).hang_data, (((&raw mut (*(notif_data)).offset)) as *mut u32));
    if bus_id_invalid {
        return (32768 as i32);
    }
    hif_log_ce_info(hif_handle, (*(notif_data)).hang_data, (((&raw mut (*(notif_data)).offset)) as *mut u32));
    return (0 as i32);
}

// source line 766
unsafe extern "C" fn hif_register_recovery_notifier(mut hif_handle: *mut hif_softc) -> u32 {
    let mut hif_notifier: *mut qdf_notif_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_notif_block);
    if (!(!(hif_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    hif_notifier = (((&raw mut (*(hif_handle)).hif_recovery_notifier)) as *mut qdf_notif_block);
    ((*(hif_notifier)).notif_block).notifier_call = Some(hif_recovery_notifier_cb);
    (*(hif_notifier)).priv_data = ((hif_handle) as *mut core::ffi::c_void);
    return qdf_hang_event_register_notifier(hif_notifier);
}

// source line 787
unsafe extern "C" fn hif_unregister_recovery_notifier(mut hif_handle: *mut hif_softc) -> u32 {
    let mut hif_notifier: *mut qdf_notif_block = (((&raw mut (*(hif_handle)).hif_recovery_notifier)) as *mut qdf_notif_block);
    return qdf_hang_event_unregister_notifier(hif_notifier);
}

// source line 888
unsafe extern "C" fn hif_cpuhp_register(mut scn: *mut hif_softc) {
}

// source line 892
unsafe extern "C" fn hif_cpuhp_unregister(mut scn: *mut hif_softc) {
}

// source line 1230
#[inline(always)]
unsafe extern "C" fn hif_latency_detect_init(mut scn: *mut hif_softc) {
}

// source line 1233
#[inline(always)]
unsafe extern "C" fn hif_latency_detect_deinit(mut scn: *mut hif_softc) {
}

// source line 1240
#[inline(always)]
unsafe extern "C" fn hif_affinity_mgr_init(mut scn: *mut hif_softc, mut psoc: *mut wlan_objmgr_psoc) {
    let mut cpus: u32 = 0 as u32;
    let mut allowed_mask: cpumask = { let mut __init: cpumask = core::mem::zeroed();
__init };
    (*(scn)).affinity_mgr_supported = ((((((*(cfg_psoc_get_values(psoc))).__CFG_IRQ_AFFINE_AUDIO_USE_CASE_internal) as i32)) != 0) && ((((qdf_walt_get_cpus_taken_supported()) as i32)) != 0));
    qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Affinity Manager supported: %d\0".as_ptr()) as *const u8), ((b"hif_affinity_mgr_init\0".as_ptr()) as *const u8), (((*(scn)).affinity_mgr_supported) as i32));
    if (!((*(scn)).affinity_mgr_supported)) {
        return;
    }
    (*(scn)).time_threshold = (((5000000 as i32)) as u64);
    {
        cpus = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((qdf_topology_physical_package_id(cpus)) == ((0 as i32))) {
                qdf_cpumask_set_cpu(cpus, (((&raw mut (allowed_mask))) as *mut cpumask));
            }
        }
    }
    qdf_cpumask_copy((((&raw mut (*(scn)).allowed_mask)) as *mut cpumask), (((((&raw mut (allowed_mask))) as *mut cpumask)) as *const cpumask));
}

// source line 1262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_supported(mut hif_ctx: *mut hif_opaque_softc) -> bool {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (*(scn)).affinity_mgr_supported;
}

// source line 1284
#[inline(always)]
unsafe extern "C" fn hif_init_direct_link_rcv_pipe_num(mut scn: *mut hif_softc) {
    (*(scn)).dl_recv_pipe_num = ((1 as i32)).wrapping_neg();
}

// source line 1295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_open(mut qdf_ctx: *mut __qdf_device, mut mode: u32, mut bus_type: i32, mut cbk: *mut hif_driver_state_callbacks, mut psoc: *mut wlan_objmgr_psoc) -> *mut hif_opaque_softc {
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    let mut status: u32 = 0 as u32;
    let mut bus_context_size: i32 = 0 as i32;
    '__lbl_out: {
        status = (0 as u32);
        bus_context_size = hif_bus_get_context_size(bus_type);
        if ((bus_context_size) == ((0 as i32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: context size 0 not allowed\0".as_ptr()) as *const u8), ((b"hif_open\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc);
        }
        scn = ((__qdf_mem_malloc(((bus_context_size) as u64), ((b"hif_open\0".as_ptr()) as *const u8), (((1310 as i32)) as u32))) as *mut hif_softc);
        if (!(!(scn).is_null())) {
            return ((scn) as *mut hif_opaque_softc);
        }
        (*(scn)).qdf_dev = qdf_ctx;
        (*(scn)).hif_con_param = mode;
        qdf_atomic_init((((&raw mut (*(scn)).active_tasklet_cnt)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(scn)).active_oom_work_cnt)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(scn)).link_suspended)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(scn)).tasklet_from_intr)) as *mut atomic_t));
        hif_system_pm_set_state_on(((scn) as *mut hif_opaque_softc));
        qdf_mem_copy((((((&raw mut (*(scn)).callbacks)) as *mut hif_driver_state_callbacks)) as *mut core::ffi::c_void), ((cbk) as *const core::ffi::c_void), (((88u64)) as u32));
        (*(scn)).bus_type = bus_type;
        hif_allow_ep_vote_access(((scn) as *mut hif_opaque_softc));
        hif_get_cfg_from_psoc(scn, psoc);
        hif_set_event_hist_mask(((scn) as *mut hif_opaque_softc));
        status = hif_bus_open(scn, bus_type);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_bus_open error = %d, bus_type = %d\0".as_ptr()) as *const u8), ((b"hif_open\0".as_ptr()) as *const u8), status, bus_type);
            __qdf_mem_free(((scn) as *mut core::ffi::c_void));
            scn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
            break '__lbl_out;
        }
        hif_rtpm_lock_init(scn);
        hif_cpuhp_register(scn);
        hif_latency_detect_init(scn);
        hif_affinity_mgr_init(scn, psoc);
        hif_init_direct_link_rcv_pipe_num(scn);
        hif_ce_desc_history_log_register(scn);
        hif_desc_history_log_register();
        qdf_ssr_driver_dump_register_region(((b"hif\0".as_ptr()) as *mut u8), ((scn) as *mut core::ffi::c_void), (25128u64));
    } // label: out
    return ((scn) as *mut hif_opaque_softc);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_opaque_softc)
}

// source line 1378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_close(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_opaque_softc is NULL\0".as_ptr()) as *const u8), ((b"hif_close\0".as_ptr()) as *const u8));
        return;
    }
    qdf_ssr_driver_dump_unregister_region(((b"hif\0".as_ptr()) as *mut u8));
    hif_desc_history_log_unregister();
    hif_ce_desc_history_log_unregister();
    hif_latency_detect_deinit(scn);
    if (*(scn)).athdiag_procfs_inited {
        athdiag_procfs_remove();
        (*(scn)).athdiag_procfs_inited = ((0 as i32)) != 0;
    }
    if !(((*(scn)).target_info).hw_name).is_null() {
        let mut hw_name: *mut u8 = ((*(scn)).target_info).hw_name;
        ((*(scn)).target_info).hw_name = ((b"ErrUnloading\0".as_ptr()) as *mut u8);
        __qdf_mem_free(((hw_name) as *mut core::ffi::c_void));
    }
    hif_uninit_rri_on_ddr(scn);
    hif_cpuhp_unregister(scn);
    hif_rtpm_lock_deinit(scn);
    hif_bus_close(scn);
    __qdf_mem_free(((scn) as *mut core::ffi::c_void));
}

// source line 1420
#[inline(always)]
unsafe extern "C" fn hif_get_num_active_grp_tasklets(mut scn: *mut hif_softc) -> i32 {
    return qdf_atomic_read((((&raw mut (*(scn)).active_grp_tasklet_cnt)) as *mut atomic_t));
}

// source line 1440
#[inline(always)]
unsafe extern "C" fn hif_get_num_pending_work(mut scn: *mut hif_softc) -> i32 {
    return hal_get_reg_write_pending_work((*(scn)).hal_soc);
}

// source line 1457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_try_complete_tasks(mut scn: *mut hif_softc) -> u32 {
    let mut task_drain_wait_cnt: u32 = (0 as u32);
    let mut tasklet: i32 = (0 as i32);
    let mut grp_tasklet: i32 = (0 as i32);
    let mut work: i32 = (0 as i32);
    let mut oom_work: i32 = (0 as i32);
    '__kf_loop_1: while ((((((({ let __v: i32 = hif_get_num_active_tasklets(scn); tasklet = __v; __v }) != 0) || (({ let __v: i32 = hif_get_num_active_grp_tasklets(scn); grp_tasklet = __v; __v }) != 0))) || (({ let __v: i32 = hif_get_num_pending_work(scn); work = __v; __v }) != 0))) || (({ let __v: i32 = hif_get_num_active_oom_work(scn); oom_work = __v; __v }) != 0)) {
        if (({ let __old = task_drain_wait_cnt; let __nv = (__old).wrapping_add(1); task_drain_wait_cnt = __nv; __nv }) > ((((25 as i32)) as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pending tasklets %d grp tasklets %d work %d oom work %d\0".as_ptr()) as *const u8), ((b"hif_try_complete_tasks\0".as_ptr()) as *const u8), tasklet, grp_tasklet, work, oom_work);
            if (oom_work) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OOM thread is still pending %d tasklets %d grp tasklets %d work %d\0".as_ptr()) as *const u8), ((b"hif_try_complete_tasks\0".as_ptr()) as *const u8), oom_work, tasklet, grp_tasklet, work);
            } else {
            }
            return (((5 as i32)) as u32);
        }
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: waiting for tasklets %d grp tasklets %d work %d oom_work %d\0".as_ptr()) as *const u8), ((b"hif_try_complete_tasks\0".as_ptr()) as *const u8), tasklet, grp_tasklet, work, oom_work);
        msleep((((10 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_try_complete_dp_tasks(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut task_drain_wait_cnt: u32 = (0 as u32);
    let mut grp_tasklet: i32 = (0 as i32);
    let mut work: i32 = (0 as i32);
    '__kf_loop_1: while ((({ let __v: i32 = hif_get_num_active_grp_tasklets(scn); grp_tasklet = __v; __v }) != 0) || (({ let __v: i32 = hif_get_num_pending_work(scn); work = __v; __v }) != 0)) {
        if (({ let __old = task_drain_wait_cnt; let __nv = (__old).wrapping_add(1); task_drain_wait_cnt = __nv; __nv }) > ((((25 as i32)) as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pending grp tasklets %d work %d\0".as_ptr()) as *const u8), ((b"hif_try_complete_dp_tasks\0".as_ptr()) as *const u8), grp_tasklet, work);
            {
            }
            return (((5 as i32)) as u32);
        }
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: waiting for grp tasklets %d work %d\0".as_ptr()) as *const u8), ((b"hif_try_complete_dp_tasks\0".as_ptr()) as *const u8), grp_tasklet, work);
        msleep((((10 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_try_prevent_ep_vote_access(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut work_drain_wait_cnt: u32 = (0 as u32);
    let mut wait_cnt: u32 = (0 as u32);
    let mut work: i32 = (0 as i32);
    qdf_atomic_set((((&raw mut (*(scn)).dp_ep_vote_access)) as *mut atomic_t), (2 as i32));
    qdf_atomic_set((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t), (2 as i32));
    '__kf_loop_1: while ({ let __v: i32 = hif_get_num_pending_work(scn); work = __v; __v }) != 0 {
        if (({ let __old = work_drain_wait_cnt; let __nv = (__old).wrapping_add(1); work_drain_wait_cnt = __nv; __nv }) > ((((50 as i32)) as u32))) {
            qdf_atomic_set((((&raw mut (*(scn)).dp_ep_vote_access)) as *mut atomic_t), (0 as i32));
            qdf_atomic_set((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t), (0 as i32));
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timeout wait for pending work %d \0".as_ptr()) as *const u8), ((b"hif_try_prevent_ep_vote_access\0".as_ptr()) as *const u8), work);
            return (((5 as i32)) as u32);
        }
        qdf_sleep((((10 as i32)) as u32));
    }
    if ((pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) == (((524 as i32)).wrapping_neg())) {
        return (0 as u32);
    }
    '__kf_loop_2: while (pld_is_pci_ep_awake((*((*(scn)).qdf_dev)).dev)) != 0 {
        if (({ let __old = wait_cnt; let __nv = (__old).wrapping_add(1); wait_cnt = __nv; __nv }) > ((((10 as i32)) as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Release EP vote is not proceed by Fw\0".as_ptr()) as *const u8), ((b"hif_try_prevent_ep_vote_access\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        qdf_sleep((((5 as i32)) as u32));
    }
    return (0 as u32);
}

// source line 1570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_ep_intermediate_vote_access(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    let mut vote_access: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    vote_access = ((qdf_atomic_read((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t))) as u8);
    if ((((vote_access) as i32)) != ((2 as i32))) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: EP vote changed from:%u to intermediate state\0".as_ptr()) as *const u8), ((b"hif_set_ep_intermediate_vote_access\0".as_ptr()) as *const u8), ((vote_access) as i32));
    }
    status = hif_try_prevent_ep_vote_access(hif_ctx);
    if (((0 as u32)) == (status)) {
        qdf_atomic_set((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t), (1 as i32));
    }
    return status;
}

// source line 1590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_allow_ep_vote_access(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    qdf_atomic_set((((&raw mut (*(scn)).dp_ep_vote_access)) as *mut atomic_t), (0 as i32));
    qdf_atomic_set((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t), (0 as i32));
}

// source line 1600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_ep_vote_access(mut hif_ctx: *mut hif_opaque_softc, mut r#type: u8, mut access: u8) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ((((r#type) as i32)) == ((0 as i32))) {
        qdf_atomic_set((((&raw mut (*(scn)).dp_ep_vote_access)) as *mut atomic_t), ((access) as i32));
    } else {
        qdf_atomic_set((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t), ((access) as i32));
    }
}

// source line 1611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_ep_vote_access(mut hif_ctx: *mut hif_opaque_softc, mut r#type: u8) -> u8 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if ((((r#type) as i32)) == ((0 as i32))) {
        return ((qdf_atomic_read((((&raw mut (*(scn)).dp_ep_vote_access)) as *mut atomic_t))) as u8);
    } else {
        return ((qdf_atomic_read((((&raw mut (*(scn)).ep_vote_access)) as *mut atomic_t))) as u8);
    }
    0 as u8
}

// source line 1965
#[inline(always)]
unsafe extern "C" fn hif_delayed_reg_write_init(mut scn: *mut hif_softc) -> u32 {
    return (0 as u32);
}

// source line 1970
#[inline(always)]
unsafe extern "C" fn hif_delayed_reg_write_deinit(mut scn: *mut hif_softc) {
}

// source line 2001
unsafe extern "C" fn hif_hal_attach(mut scn: *mut hif_softc) -> u32 {
    if ce_srng_based(scn) {
        (*(scn)).hal_soc = hal_attach(hif_softc_to_hif_opaque_softc(scn), (*(scn)).qdf_dev);
        if (!(!((*(scn)).hal_soc).is_null())) {
            return (((16 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 2014
unsafe extern "C" fn hif_hal_detach(mut scn: *mut hif_softc) -> u32 {
    if ce_srng_based(scn) {
        hal_detach((*(scn)).hal_soc);
        (*(scn)).hal_soc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (0 as u32);
}

// source line 2035
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_init_dma_mask(mut dev: *mut device, mut bus_type: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    match ((bus_type) as i128) {
        6 => '__kf_sw_1: {
            ret = qdf_set_dma_coherent_mask(dev, (((37 as i32)) as u8));
            if (ret) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set dma mask error = %d\0".as_ptr()) as *const u8), ((b"hif_init_dma_mask\0".as_ptr()) as *const u8), ret);
                return ret;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 2068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_enable(mut hif_ctx: *mut hif_opaque_softc, mut dev: *mut device, mut bdev: *mut core::ffi::c_void, mut bid: *const hif_bus_id, mut bus_type: i32, mut r#type: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut scn: *mut hif_softc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_softc);
    '__lbl_disable_bus: {
        '__lbl_hal_detach: {
            scn = ((hif_ctx) as *mut hif_softc);
            if (!(!(scn).is_null())) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_ctx = NULL\0".as_ptr()) as *const u8), ((b"hif_enable\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = hif_enable_bus(scn, dev, bdev, bid, r#type);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif_enable_bus error = %d\0".as_ptr()) as *const u8), ((b"hif_enable\0".as_ptr()) as *const u8), status);
                return status;
            }
            status = hif_hal_attach(scn);
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hal attach failed\0".as_ptr()) as *const u8), ((b"hif_enable\0".as_ptr()) as *const u8));
                break '__lbl_disable_bus;
            }
            if ((hif_delayed_reg_write_init(scn)) != ((0 as u32))) {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to initialize delayed reg write\0".as_ptr()) as *const u8), ((b"hif_enable\0".as_ptr()) as *const u8));
                break '__lbl_hal_detach;
            }
            if (hif_bus_configure(scn)) != 0 {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target probe failed\0".as_ptr()) as *const u8), ((b"hif_enable\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
                break '__lbl_hal_detach;
            }
            hif_ut_suspend_init(scn);
            hif_register_recovery_notifier(scn);
            hif_latency_detect_timer_start(hif_ctx);
            (*(scn)).hif_init_done = ((1 as i32)) != 0;
            __qdf_trace_noop((((61 as i32)) as u32), ((b"OK\0".as_ptr()) as *const u8));
            return (0 as u32);
        } // label: hal_detach
        hif_hal_detach(scn);
    } // label: disable_bus
    hif_disable_bus(scn);
    return status;
    0 as u32
}

// source line 2130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_disable(mut hif_ctx: *mut hif_opaque_softc, mut r#type: u32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    if (!(!(scn).is_null())) {
        return;
    }
    hif_delayed_reg_write_deinit(scn);
    hif_set_enable_detection(hif_ctx, ((0 as i32)) != 0);
    hif_latency_detect_timer_stop(hif_ctx);
    hif_unregister_recovery_notifier(scn);
    hif_nointrs(scn);
    if (((((*(scn)).hif_init_done) as i32)) == ((0 as i32))) {
        hif_shutdown_device(hif_ctx);
    } else {
        hif_stop(hif_ctx);
    }
    hif_hal_detach(scn);
    hif_disable_bus(scn);
    hif_wlan_disable(scn);
    (*(scn)).notice_send = ((0 as i32)) != 0;
    __qdf_trace_noop((((61 as i32)) as u32), ((b"X\0".as_ptr()) as *const u8));
}

// source line 2172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_display_stats(mut hif_ctx: *mut hif_opaque_softc) {
    hif_display_bus_stats(hif_ctx);
}

// source line 2179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_clear_stats(mut hif_ctx: *mut hif_opaque_softc) {
    hif_clear_bus_stats(hif_ctx);
}

// source line 2246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_crash_shutdown(mut hif_ctx: *mut hif_opaque_softc) {
    __qdf_trace_noop((((61 as i32)) as u32), ((b"Collecting target RAM dump disabled\0".as_ptr()) as *const u8));
}

// source line 2272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_read_phy_mem_base(mut scn: *mut hif_softc, mut phy_mem_base: *mut u64) {
    (*(phy_mem_base)) = (*(scn)).mem_pa;
}

// source line 2287
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_device_type(mut device_id: u32, mut revision_id: u32, mut hif_type: *mut u32, mut target_type: *mut u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_end: {
        ret = (0 as i32);
        match ((device_id) as i128) {
            28705 => '__kf_sw_1: {
                (*(hif_type)) = (((10 as i32)) as u32);
                (*(target_type)) = (((19 as i32)) as u32);
                break '__kf_sw_1;
            },
            60 => '__kf_sw_1: {
                (*(hif_type)) = (((6 as i32)) as u32);
                (*(target_type)) = (((7 as i32)) as u32);
                break '__kf_sw_1;
            },
            62 => '__kf_sw_1: {
                match ((revision_id) as i128) {
                    17 | 19 => '__kf_sw_2: {
                        (*(hif_type)) = (((7 as i32)) as u32);
                        (*(target_type)) = (((8 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    32 | 48 | 50 => '__kf_sw_2: {
                        (*(hif_type)) = (((8 as i32)) as u32);
                        (*(target_type)) = (((12 as i32)) as u32);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev_id = 0x%x, rev_id = 0x%x\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8), device_id, revision_id);
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_end;
                    },
                }
                break '__kf_sw_1;
            },
            80 => '__kf_sw_1: {
                (*(hif_type)) = (((6 as i32)) as u32);
                (*(target_type)) = (((7 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** AR9887 **************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            70 => '__kf_sw_1: {
                (*(hif_type)) = (((12 as i32)) as u32);
                (*(target_type)) = (((15 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA9984 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            86 => '__kf_sw_1: {
                (*(hif_type)) = (((14 as i32)) as u32);
                (*(target_type)) = (((17 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA9888 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            64 => '__kf_sw_1: {
                (*(hif_type)) = (((11 as i32)) as u32);
                (*(target_type)) = (((9 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** AR900B *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65535 => '__kf_sw_1: {
                (*(hif_type)) = (((15 as i32)) as u32);
                (*(target_type)) = (((20 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA8074  *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            43981 | 4352 => '__kf_sw_1: {
                (*(hif_type)) = (((16 as i32)) as u32);
                (*(target_type)) = (((21 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA6290EMU *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4356 => '__kf_sw_1: {
                (*(hif_type)) = (((21 as i32)) as u32);
                (*(target_type)) = (((26 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN9000 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4361 => '__kf_sw_1: {
                (*(hif_type)) = (((27 as i32)) as u32);
                (*(target_type)) = (((32 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN9224 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65531 => '__kf_sw_1: {
                (*(hif_type)) = (((25 as i32)) as u32);
                (*(target_type)) = (((30 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN6122 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65528 => '__kf_sw_1: {
                (*(hif_type)) = (((31 as i32)) as u32);
                (*(target_type)) = (((36 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN9160 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65527 => '__kf_sw_1: {
                (*(hif_type)) = (((34 as i32)) as u32);
                (*(target_type)) = (((39 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN6432 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65526 => '__kf_sw_1: {
                (*(hif_type)) = (((36 as i32)) as u32);
                (*(target_type)) = (((41 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA5424 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4354 | 39169 | 39168 | 39170 | 39171 => '__kf_sw_1: {
                (*(hif_type)) = (((17 as i32)) as u32);
                (*(target_type)) = (((22 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCN7605 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4353 | 264 => '__kf_sw_1: {
                (*(hif_type)) = (((18 as i32)) as u32);
                (*(target_type)) = (((23 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA6390 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4355 | 266 => '__kf_sw_1: {
                (*(hif_type)) = (((22 as i32)) as u32);
                (*(target_type)) = (((27 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA6490 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4357 | 268 => '__kf_sw_1: {
                (*(hif_type)) = (((23 as i32)) as u32);
                (*(target_type)) = (((28 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA6750 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4368 => '__kf_sw_1: {
                (*(hif_type)) = (((35 as i32)) as u32);
                (*(target_type)) = (((40 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** WCN7750 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4370 => '__kf_sw_1: {
                (*(hif_type)) = (((37 as i32)) as u32);
                (*(target_type)) = (((42 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCC2072 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4359 => '__kf_sw_1: {
                (*(hif_type)) = (((26 as i32)) as u32);
                (*(target_type)) = (((31 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** KIWI *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4362 => '__kf_sw_1: {
                (*(hif_type)) = (((29 as i32)) as u32);
                (*(target_type)) = (((34 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** MANGO *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4366 => '__kf_sw_1: {
                (*(hif_type)) = (((32 as i32)) as u32);
                (*(target_type)) = (((37 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** PEACH *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65534 => '__kf_sw_1: {
                (*(hif_type)) = (((19 as i32)) as u32);
                (*(target_type)) = (((24 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA8074V2 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65533 | 43968 | 43969 | 43970 | 43971 | 43536 | 43537 => '__kf_sw_1: {
                (*(hif_type)) = (((20 as i32)) as u32);
                (*(target_type)) = (((25 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA6018 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65532 => '__kf_sw_1: {
                (*(hif_type)) = (((24 as i32)) as u32);
                (*(target_type)) = (((29 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** qca5018 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65529 => '__kf_sw_1: {
                (*(hif_type)) = (((30 as i32)) as u32);
                (*(target_type)) = (((35 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA5332 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            65530 => '__kf_sw_1: {
                (*(hif_type)) = (((28 as i32)) as u32);
                (*(target_type)) = (((33 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** QCA9574 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            4360 => '__kf_sw_1: {
                (*(hif_type)) = (((33 as i32)) as u32);
                (*(target_type)) = (((38 as i32)) as u32);
                qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s:  *********** WCN6450 *************\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported device ID = 0x%x!\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8), device_id);
                ret = ((19 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        if (((*(target_type))) == ((0 as u32))) {
            qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unsupported target_type!\0".as_ptr()) as *const u8), ((b"hif_get_device_type\0".as_ptr()) as *const u8));
            ret = ((19 as i32)).wrapping_neg();
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 2524
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_bus_type(mut hif_hdl: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = ((hif_hdl) as *mut hif_softc);
    return (*(scn)).bus_type;
}

// source line 2545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_ini_handle(mut hif_ctx: *mut hif_opaque_softc) -> *mut hif_config_info {
    let mut sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (((&raw mut (*(sc)).hif_config)) as *mut hif_config_info);
}

// source line 2558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_target_info_handle(mut hif_ctx: *mut hif_opaque_softc) -> *mut hif_target_info {
    let mut sc: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (((&raw mut (*(sc)).target_info)) as *mut hif_target_info);
}

// source line 2569
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_offld_flush_cb_register(mut scn: *mut hif_opaque_softc, mut offld_flush_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>) {
    if (hif_napi_enabled(scn, ((1 as i32)).wrapping_neg())) != 0 {
        hif_napi_rx_offld_flush_cb_register(scn, offld_flush_handler);
    } else {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI not enabled\0".as_ptr()) as *const u8), ((b"hif_offld_flush_cb_register\0".as_ptr()) as *const u8));
    }
}

// source line 2579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_offld_flush_cb_deregister(mut scn: *mut hif_opaque_softc) {
    if (hif_napi_enabled(scn, ((1 as i32)).wrapping_neg())) != 0 {
        hif_napi_rx_offld_flush_cb_deregister(scn);
    } else {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAPI not enabled\0".as_ptr()) as *const u8), ((b"hif_offld_flush_cb_deregister\0".as_ptr()) as *const u8));
    }
}

// source line 2588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_rx_ctx_id(mut ctx_id: i32, mut hif_hdl: *mut hif_opaque_softc) -> i32 {
    if (hif_napi_enabled(hif_hdl, ((1 as i32)).wrapping_neg())) != 0 {
        return ((ctx_id).wrapping_add((1 as i32)));
    } else {
        return ctx_id;
    }
    0 as i32
}

// source line 2631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_target_status(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (*(scn)).target_status;
}

// source line 2646
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_target_status(mut hif_ctx: *mut hif_opaque_softc, mut status: u32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    (*(scn)).target_status = status;
}

// source line 2661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_init_ini_config(mut hif_ctx: *mut hif_opaque_softc, mut cfg: *mut hif_config_info) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    qdf_mem_copy((((((&raw mut (*(scn)).hif_config)) as *mut hif_config_info)) as *mut core::ffi::c_void), ((cfg) as *const core::ffi::c_void), (((16u64)) as u32));
}

// source line 2675
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_conparam(mut scn: *mut hif_softc) -> u32 {
    if (!(!(scn).is_null())) {
        return (0 as u32);
    }
    return (*(scn)).hif_con_param;
}

// source line 2689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_callbacks_handle(mut scn: *mut hif_softc) -> *mut hif_driver_state_callbacks {
    return (((&raw mut (*(scn)).callbacks)) as *mut hif_driver_state_callbacks);
}

// source line 2701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_is_driver_unloading(mut scn: *mut hif_softc) -> bool {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).is_driver_unloading).is_some())) {
        return (((*(cbk)).is_driver_unloading).unwrap_unchecked())((*(cbk)).context);
    }
    return ((0 as i32)) != 0;
}

// source line 2718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_is_load_or_unload_in_progress(mut scn: *mut hif_softc) -> bool {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).is_load_unload_in_progress).is_some())) {
        return (((*(cbk)).is_load_unload_in_progress).unwrap_unchecked())((*(cbk)).context);
    }
    return ((0 as i32)) != 0;
}

// source line 2735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_is_recovery_in_progress(mut scn: *mut hif_softc) -> bool {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).is_recovery_in_progress).is_some())) {
        return (((*(cbk)).is_recovery_in_progress).unwrap_unchecked())((*(cbk)).context);
    }
    return ((0 as i32)) != 0;
}

// source line 2757
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_update_pipe_callback(mut osc: *mut hif_opaque_softc, mut pipeid: u8, mut callbacks: *mut hif_msg_callbacks) {
    let mut scn: *mut hif_softc = ((osc) as *mut hif_softc);
    let mut hif_state: *mut HIF_CE_state = ((scn) as *mut HIF_CE_state);
    let mut pipe_info: *mut HIF_CE_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_pipe_info);
    {
        if (!(((((pipeid) as i32)) < ((12 as i32))))) {
        }
    }
    __qdf_trace_noop((((61 as i32)) as u32), ((b"pipeid: %d\0".as_ptr()) as *const u8), ((pipeid) as i32));
    pipe_info = (((((((&raw mut (*(hif_state)).pipe_info)) as *mut HIF_CE_pipe_info)).wrapping_offset((pipeid) as isize))) as *mut HIF_CE_pipe_info);
    qdf_mem_copy((((((&raw mut (*(pipe_info)).pipe_callbacks)) as *mut hif_msg_callbacks)) as *mut core::ffi::c_void), ((callbacks) as *const core::ffi::c_void), (((48u64)) as u32));
}

// source line 2783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_is_target_ready(mut scn: *mut hif_softc) -> bool {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).is_target_ready).is_some())) {
        return (((*(cbk)).is_target_ready).unwrap_unchecked())((*(cbk)).context);
    }
    return ((1 as i32)) != 0;
}

// source line 2798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_bandwidth_level(mut hif_handle: *mut hif_opaque_softc) -> i32 {
    let mut scn: *mut hif_softc = ((hif_handle) as *mut hif_softc);
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).get_bandwidth_level).is_some())) {
        return (((*(cbk)).get_bandwidth_level).unwrap_unchecked())((*(cbk)).context);
    }
    return (0 as i32);
}

// source line 2812
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_mem_alloc_consistent_unaligned(mut scn: *mut hif_softc, mut size: u64, mut paddr: *mut u64, mut ring_type: u32, mut is_mem_prealloc: *mut u8) -> *mut core::ffi::c_void {
    let mut vaddr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cbk: *mut hif_driver_state_callbacks = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_driver_state_callbacks);
    '__lbl_end: {
        vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        cbk = hif_get_callbacks_handle(scn);
        (*(is_mem_prealloc)) = (0 as u8);
        if ((!(cbk).is_null()) && (((*(cbk)).prealloc_get_consistent_mem_unaligned).is_some())) {
            vaddr = (((*(cbk)).prealloc_get_consistent_mem_unaligned).unwrap_unchecked())(size, paddr, ring_type);
            if !(vaddr).is_null() {
                (*(is_mem_prealloc)) = (((1 as i32)) as u8);
                break '__lbl_end;
            }
        }
        vaddr = __qdf_mem_alloc_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), size, paddr, ((b"hif_mem_alloc_consistent_unaligned\0".as_ptr()) as *const u8), (((2836 as i32)) as u32));
    } // label: end
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: %s va_unaligned %pK pa_unaligned %pK size %d ring_type %d\0".as_ptr()) as *const u8), ((b"hif_mem_alloc_consistent_unaligned\0".as_ptr()) as *const u8), (if ((((*(is_mem_prealloc))) as i32)) != 0 { ((b"pre-alloc\0".as_ptr()) as *mut u8) } else { ((b"dynamic-alloc\0".as_ptr()) as *mut u8) }), vaddr, (((*(paddr))) as *mut core::ffi::c_void), ((size) as i32), ring_type);
    return vaddr;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 2845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_mem_free_consistent_unaligned(mut scn: *mut hif_softc, mut size: u64, mut vaddr: *mut core::ffi::c_void, mut paddr: u64, mut memctx: u64, mut is_mem_prealloc: u8) {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if (is_mem_prealloc) != 0 {
        if ((!(cbk).is_null()) && (((*(cbk)).prealloc_put_consistent_mem_unaligned).is_some())) {
            (((*(cbk)).prealloc_put_consistent_mem_unaligned).unwrap_unchecked())(vaddr);
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: dp_prealloc_put_consistent_unligned NULL\0".as_ptr()) as *const u8), ((b"hif_mem_free_consistent_unaligned\0".as_ptr()) as *const u8));
            {
                {
                }
            }
        }
    } else {
        __qdf_mem_free_consistent((*(scn)).qdf_dev, (((*((*(scn)).qdf_dev)).dev) as *mut core::ffi::c_void), size, vaddr, paddr, memctx);
    }
}

// source line 2868
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_prealloc_get_multi_pages(mut scn: *mut hif_softc, mut desc_type: u32, mut elem_size: u64, mut elem_num: u16, mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((!(cbk).is_null()) && (((*(cbk)).prealloc_get_multi_pages).is_some())) {
        (((*(cbk)).prealloc_get_multi_pages).unwrap_unchecked())(desc_type, elem_size, elem_num, pages, cacheable);
    }
    if (!(((*(pages)).num_pages) != 0)) {
        qdf_mem_multi_pages_alloc((*(scn)).qdf_dev, pages, elem_size, ((elem_num) as u32), (0 as u64), cacheable);
    }
}

// source line 2885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_prealloc_put_multi_pages(mut scn: *mut hif_softc, mut desc_type: u32, mut pages: *mut qdf_mem_multi_page_t, mut cacheable: bool) {
    let mut cbk: *mut hif_driver_state_callbacks = hif_get_callbacks_handle(scn);
    if ((((!(cbk).is_null()) && (((*(cbk)).prealloc_put_multi_pages).is_some()))) && (((((*(pages)).is_mem_prealloc) as i32)) != 0)) {
        (((*(cbk)).prealloc_put_multi_pages).unwrap_unchecked())(desc_type, pages);
    }
    if (!(((*(pages)).is_mem_prealloc) != 0)) {
        qdf_mem_multi_pages_free((*(scn)).qdf_dev, pages, (0 as u64), cacheable);
    }
}

// source line 2913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_batch_send(mut osc: *mut hif_opaque_softc, mut msdu: *mut sk_buff, mut transfer_id: u32, mut len: u32, mut sendhead: u32) -> *mut sk_buff {
    let mut ce_tx_hdl: *mut core::ffi::c_void = hif_get_ce_handle(osc, (4 as i32));
    if (!(!(ce_tx_hdl).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    return ce_batch_send(((ce_tx_hdl) as *mut CE_handle), msdu, transfer_id, len, sendhead);
}

// source line 2934
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_update_tx_ring(mut osc: *mut hif_opaque_softc, mut num_htt_cmpls: u32) {
    let mut ce_tx_hdl: *mut core::ffi::c_void = hif_get_ce_handle(osc, (4 as i32));
    ce_update_tx_ring(((ce_tx_hdl) as *mut CE_handle), num_htt_cmpls);
}

// source line 2953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_send_single(mut osc: *mut hif_opaque_softc, mut msdu: *mut sk_buff, mut transfer_id: u32, mut len: u32) -> u32 {
    let mut ce_tx_hdl: *mut core::ffi::c_void = hif_get_ce_handle(osc, (4 as i32));
    if (!(!(ce_tx_hdl).is_null())) {
        return (((29 as i32)) as u32);
    }
    return ce_send_single(((ce_tx_hdl) as *mut CE_handle), msdu, transfer_id, len);
}

// source line 2976
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_reg_write(mut hif_ctx: *mut hif_opaque_softc, mut offset: u32, mut value: u32) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    iowrite32(value, ((((((*(scn)).mem) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
}

// source line 2994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_reg_read(mut hif_ctx: *mut hif_opaque_softc, mut offset: u32) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return ioread32(((((((*(scn)).mem) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
}

// source line 3009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_ramdump_handler(mut scn: *mut hif_opaque_softc) {
    if ((hif_get_bus_type(scn)) == ((5 as i32))) {
        hif_usb_ramdump_handler(scn);
    }
}

// source line 3015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_pm_get_wake_irq_type(mut hif_ctx: *mut hif_opaque_softc) -> u32 {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    return (*(scn)).wake_irq_type;
}

// source line 3022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_wake_interrupt_handler(mut irq: i32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut scn: *mut hif_softc = ((context) as *mut hif_softc);
    qdf_trace_msg((((61 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: wake interrupt received on irq %d\0".as_ptr()) as *const u8), ((b"hif_wake_interrupt_handler\0".as_ptr()) as *const u8), irq);
    hif_rtpm_set_monitor_wake_intr((0 as i32));
    hif_rtpm_request_resume();
    if ((*(scn)).initial_wakeup_cb).is_some() {
        (((*(scn)).initial_wakeup_cb).unwrap_unchecked())((*(scn)).initial_wakeup_priv);
    }
    if hif_is_ut_suspended(scn) {
        hif_ut_fw_resume(scn);
    }
    qdf_pm_system_wakeup();
    return (((1 as i32)) as u32);
}

// source line 3042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_initial_wakeup_cb(mut hif_ctx: *mut hif_opaque_softc, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut r#priv: *mut core::ffi::c_void) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    (*(scn)).initial_wakeup_cb = callback;
    (*(scn)).initial_wakeup_priv = r#priv;
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_ce_service_max_yield_time(mut hif: *mut hif_opaque_softc, mut ce_service_max_yield_time: u32) {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    (*(hif_ctx)).ce_service_max_yield_time = ((((ce_service_max_yield_time).wrapping_mul((((1000 as i32)) as u32)))) as u64);
}

// source line 3062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_get_ce_service_max_yield_time(mut hif: *mut hif_opaque_softc) -> u64 {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    return (*(hif_ctx)).ce_service_max_yield_time;
}

// source line 3069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_ce_service_max_rx_ind_flush(mut hif: *mut hif_opaque_softc, mut ce_service_max_rx_ind_flush: u8) {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    if ((((((ce_service_max_rx_ind_flush) as i32)) == ((0 as i32)))) || (((((ce_service_max_rx_ind_flush) as i32)) > ((32 as i32))))) {
        (*(hif_ctx)).ce_service_max_rx_ind_flush = (((32 as i32)) as u8);
    } else {
        (*(hif_ctx)).ce_service_max_rx_ind_flush = ce_service_max_rx_ind_flush;
    }
}

// source line 3083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __hif_system_pm_set_state(mut hif: *mut hif_opaque_softc, mut state: u32) {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    qdf_atomic_set((((&raw mut (*(hif_ctx)).sys_pm_state)) as *mut atomic_t), ((state) as i32));
}

// source line 3091
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_system_pm_get_state(mut hif: *mut hif_opaque_softc) -> i32 {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    return qdf_atomic_read((((&raw mut (*(hif_ctx)).sys_pm_state)) as *mut atomic_t));
}

// source line 3098
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_system_pm_state_check(mut hif: *mut hif_opaque_softc) -> i32 {
    let mut hif_ctx: *mut hif_softc = ((hif) as *mut hif_softc);
    let mut sys_pm_state: i32 = 0 as i32;
    if (!(!(hif_ctx).is_null())) {
        qdf_trace_msg((((61 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hif context is null\0".as_ptr()) as *const u8), ((b"hif_system_pm_state_check\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    sys_pm_state = qdf_atomic_read((((&raw mut (*(hif_ctx)).sys_pm_state)) as *mut atomic_t));
    if ((((sys_pm_state) == ((2 as i32)))) || (((sys_pm_state) == ((3 as i32))))) {
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Triggering system wakeup\0".as_ptr()) as *const u8), ((b"hif_system_pm_state_check\0".as_ptr()) as *const u8));
        qdf_pm_system_wakeup();
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3137
#[inline(always)]
unsafe extern "C" fn hif_audio_cpu_affinity_allowed(mut scn: *mut hif_softc, mut cfg: *mut hif_cpu_affinity, mut audio_taken_cpu: cpumask, mut current_time: u64) -> bool {
    if (((!(qdf_cpumask_equal((((((&raw mut (audio_taken_cpu))) as *mut cpumask)) as *const cpumask), (((((&raw mut (*(cfg)).walt_taken_mask)) as *mut cpumask)) as *const cpumask))))) && (((qdf_log_timestamp_to_usecs(((current_time).wrapping_sub((*(cfg)).last_affined_away)))) < ((*(scn)).time_threshold)))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3165
#[inline(always)]
unsafe extern "C" fn hif_affinity_mgr_check_update_mask(mut scn: *mut hif_softc, mut cfg: *mut hif_cpu_affinity, mut audio_taken_cpu: cpumask, mut cpu_mask: *mut cpumask, mut current_time: u64) -> u32 {
    let mut allowed_mask: cpumask = core::mem::zeroed::<cpumask>();
    if core::hint::likely(qdf_cpumask_empty((((((&raw mut (audio_taken_cpu))) as *mut cpumask)) as *const cpumask))) {
        if core::hint::unlikely((!(qdf_cpumask_equal(((cpu_mask) as *const cpumask), (((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask)) as *const cpumask))))) {
            qdf_cpumask_copy(cpu_mask, (((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask)) as *const cpumask));
            return (0 as u32);
        }
        return (((6 as i32)) as u32);
    }
    if (!((((((hif_audio_cpu_affinity_allowed(scn, cfg, audio_taken_cpu, current_time)) as i32)) != 0) || (((((*(cfg)).update_requested) as i32)) != 0)))) {
        return (((3 as i32)) as u32);
    }
    qdf_cpumask_and((((&raw mut (allowed_mask))) as *mut cpumask), (((((&raw mut (*(scn)).allowed_mask)) as *mut cpumask)) as *const cpumask), (((((&raw mut (audio_taken_cpu))) as *mut cpumask)) as *const cpumask));
    if (qdf_cpumask_intersects(cpu_mask, (((((&raw mut (allowed_mask))) as *mut cpumask)) as *const cpumask))) != 0 {
        qdf_cpumask_andnot(cpu_mask, (((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask)) as *const cpumask), (((((&raw mut (allowed_mask))) as *mut cpumask)) as *const cpumask));
        if core::hint::unlikely(qdf_cpumask_empty(((cpu_mask) as *const cpumask))) {
            qdf_cpumask_complement(cpu_mask, (((((&raw mut (allowed_mask))) as *mut cpumask)) as *const cpumask));
        }
        return (0 as u32);
    }
    return (((6 as i32)) as u32);
}

// source line 3242
#[inline(always)]
unsafe extern "C" fn hif_check_and_affine_irq(mut scn: *mut hif_softc, mut cfg: *mut hif_cpu_affinity, mut audio_taken_cpu: cpumask, mut cpu_mask: cpumask, mut current_time: u64) -> u32 {
    let mut status: u32 = hif_affinity_mgr_check_update_mask(scn, cfg, audio_taken_cpu, (((&raw mut (cpu_mask))) as *mut cpumask), current_time);
    if (((0 as u32)) == (status)) {
        status = hif_irq_set_affinity_hint((*(cfg)).irq, (((&raw mut (cpu_mask))) as *mut cpumask));
        if (((0 as u32)) == (status)) {
            qdf_cpumask_copy((((&raw mut (*(cfg)).walt_taken_mask)) as *mut cpumask), (((((&raw mut (audio_taken_cpu))) as *mut cpumask)) as *const cpumask));
            qdf_cpumask_copy((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
            (*(cfg)).last_updated = current_time;
            if hif_audio_cpu_affinity_allowed(scn, cfg, audio_taken_cpu, current_time) {
                (*(cfg)).last_affined_away = current_time;
            }
        }
    }
    return status;
}

// source line 3279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_affine_irq(mut scn: *mut hif_softc) {
    let mut audio_affinity_allowed: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ce_id: i32 = 0 as i32;
    let mut current_time: u64 = 0 as u64;
    let mut cpu_str: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut status: u32 = 0 as u32;
    let mut cpu_mask: cpumask = core::mem::zeroed::<cpumask>();
    let mut audio_taken_cpu: cpumask = core::mem::zeroed::<cpumask>();
    let mut hif_state: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut hif_ext_group: *mut hif_exec_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_exec_context);
    let mut host_ce_conf: *mut CE_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut CE_attr);
    let mut ce_sc: *mut HIF_CE_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut HIF_CE_state);
    let mut cfg: *mut hif_cpu_affinity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_cpu_affinity);
    if (!((*(scn)).affinity_mgr_supported)) {
        return;
    }
    current_time = hif_get_log_timestamp();
    audio_taken_cpu = qdf_walt_get_cpus_taken();
    ce_sc = ((scn) as *mut HIF_CE_state);
    host_ce_conf = (*(ce_sc)).host_ce_config;
    {
        ce_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ce_id; let __nv = (__old).wrapping_add(1); ce_id = __nv; __old }; }
            if !(((((ce_id) as u32)) < ((*(scn)).ce_count))) { break '__kf_loop_1; }
            if (((((*(host_ce_conf).wrapping_offset((ce_id) as isize))).flags) & ((((8 as i32)) as u32)))) != 0 {
                continue '__kf_loop_1;
            }
            cfg = (((((((&raw mut (*(scn)).ce_irq_cpu_mask)) as *mut hif_cpu_affinity)).wrapping_offset((ce_id) as isize))) as *mut hif_cpu_affinity);
            qdf_cpumask_copy((((&raw mut (cpu_mask))) as *mut cpumask), (((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask)) as *const cpumask));
            status = hif_check_and_affine_irq(scn, cfg, audio_taken_cpu, cpu_mask, current_time);
            if (((0 as u32)) == (status)) {
                audio_affinity_allowed = ((1 as i32)) != 0;
            }
        }
    }
    hif_state = ((scn) as *mut HIF_CE_state);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hif_state)).hif_num_extgroup))) { break '__kf_loop_2; }
            hif_ext_group = (*((((&raw mut (*(hif_state)).hif_ext_group)) as *mut *mut hif_exec_context)).wrapping_offset((i) as isize));
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(hif_ext_group)).numirq))) { break '__kf_loop_3; }
                    cfg = (((((((((((&raw mut (*(scn)).irq_cpu_mask)) as *mut [hif_cpu_affinity; 25])).wrapping_offset(((*(hif_ext_group)).grp_id) as isize))) as *mut hif_cpu_affinity)).wrapping_offset((j) as isize))) as *mut hif_cpu_affinity);
                    qdf_cpumask_copy((((&raw mut (cpu_mask))) as *mut cpumask), (((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask)) as *const cpumask));
                    status = hif_check_and_affine_irq(scn, cfg, audio_taken_cpu, cpu_mask, current_time);
                    if (((0 as u32)) == (status)) {
                        qdf_atomic_set((((&raw mut (*(hif_ext_group)).force_napi_complete)) as *mut atomic_t), ((1 as i32)).wrapping_neg());
                        audio_affinity_allowed = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    if audio_affinity_allowed {
        qdf_thread_cpumap_print_to_pagebuf(((0 as i32)) != 0, (((&raw mut (cpu_str))) as *mut u8), (((&raw mut (audio_taken_cpu))) as *mut cpumask));
        qdf_trace_msg((((61 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Audio taken CPU mask: %s\0".as_ptr()) as *const u8), ((b"hif_affinity_mgr_affine_irq\0".as_ptr()) as *const u8), (((&raw mut (cpu_str))) as *mut u8));
    }
}

// source line 3337
#[inline(always)]
unsafe extern "C" fn hif_affinity_mgr_set_irq_affinity(mut scn: *mut hif_softc, mut irq: u32, mut cfg: *mut hif_cpu_affinity, mut cpu_mask: *mut cpumask) -> u32 {
    let mut current_time: u64 = 0 as u64;
    let mut cpu_str: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    let mut status: u32 = 0 as u32;
    let mut mask_updated: u32 = 0 as u32;
    let mut audio_taken_cpu: cpumask = qdf_walt_get_cpus_taken();
    current_time = hif_get_log_timestamp();
    qdf_cpumask_copy((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask), ((cpu_mask) as *const cpumask));
    (*(cfg)).update_requested = ((1 as i32)) != 0;
    mask_updated = hif_affinity_mgr_check_update_mask(scn, cfg, audio_taken_cpu, cpu_mask, current_time);
    status = hif_irq_set_affinity_hint(((irq) as i32), cpu_mask);
    if (((0 as u32)) == (status)) {
        qdf_cpumask_copy((((&raw mut (*(cfg)).walt_taken_mask)) as *mut cpumask), (((((&raw mut (audio_taken_cpu))) as *mut cpumask)) as *const cpumask));
        qdf_cpumask_copy((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask), ((cpu_mask) as *const cpumask));
        if (((0 as u32)) == (mask_updated)) {
            (*(cfg)).last_updated = current_time;
            if hif_audio_cpu_affinity_allowed(scn, cfg, audio_taken_cpu, current_time) {
                (*(cfg)).last_affined_away = current_time;
                qdf_thread_cpumap_print_to_pagebuf(((0 as i32)) != 0, (((&raw mut (cpu_str))) as *mut u8), (((&raw mut (audio_taken_cpu))) as *mut cpumask));
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((61 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Audio taken CPU mask: %s\0".as_ptr()) as *const u8), ((b"hif_affinity_mgr_set_irq_affinity\0".as_ptr()) as *const u8), (((&raw mut (cpu_str))) as *mut u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
        }
    }
    (*(cfg)).update_requested = ((0 as i32)) != 0;
    return status;
}

// source line 3376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_set_qrg_irq_affinity(mut scn: *mut hif_softc, mut irq: u32, mut grp_id: u32, mut irq_index: u32, mut cpu_mask: *mut cpumask) -> u32 {
    let mut cfg: *mut hif_cpu_affinity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_cpu_affinity);
    if (!((*(scn)).affinity_mgr_supported)) {
        return hif_irq_set_affinity_hint(((irq) as i32), cpu_mask);
    }
    cfg = (((((((((((&raw mut (*(scn)).irq_cpu_mask)) as *mut [hif_cpu_affinity; 25])).wrapping_offset((grp_id) as isize))) as *mut hif_cpu_affinity)).wrapping_offset((irq_index) as isize))) as *mut hif_cpu_affinity);
    return hif_affinity_mgr_set_irq_affinity(scn, irq, cfg, cpu_mask);
}

// source line 3390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_set_ce_irq_affinity(mut scn: *mut hif_softc, mut irq: u32, mut ce_id: u32, mut cpu_mask: *mut cpumask) -> u32 {
    let mut cfg: *mut hif_cpu_affinity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_cpu_affinity);
    if (!((*(scn)).affinity_mgr_supported)) {
        return hif_irq_set_affinity_hint(((irq) as i32), cpu_mask);
    }
    cfg = (((((((&raw mut (*(scn)).ce_irq_cpu_mask)) as *mut hif_cpu_affinity)).wrapping_offset((ce_id) as isize))) as *mut hif_cpu_affinity);
    return hif_affinity_mgr_set_irq_affinity(scn, irq, cfg, cpu_mask);
}

// source line 3403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_init_ce_irq(mut scn: *mut hif_softc, mut id: i32, mut irq: i32) {
    let mut cpus: u32 = 0 as u32;
    let mut cpu_mask: cpumask = { let mut __init: cpumask = core::mem::zeroed();
__init };
    let mut cfg: *mut hif_cpu_affinity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_cpu_affinity);
    if (!((*(scn)).affinity_mgr_supported)) {
        return;
    }
    {
        cpus = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((qdf_topology_physical_package_id(cpus)) == ((0 as i32))) {
                qdf_cpumask_set_cpu(cpus, (((&raw mut (cpu_mask))) as *mut cpumask));
            }
        }
    }
    cfg = (((((((&raw mut (*(scn)).ce_irq_cpu_mask)) as *mut hif_cpu_affinity)).wrapping_offset((id) as isize))) as *mut hif_cpu_affinity);
    qdf_cpumask_copy((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
    qdf_cpumask_copy((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
    (*(cfg)).irq = irq;
    (*(cfg)).last_updated = (0 as u64);
    (*(cfg)).last_affined_away = (0 as u64);
    (*(cfg)).update_requested = ((0 as i32)) != 0;
}

// source line 3428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_affinity_mgr_init_grp_irq(mut scn: *mut hif_softc, mut grp_id: i32, mut irq_num: i32, mut irq: i32) {
    let mut cpus: u32 = 0 as u32;
    let mut cpu_mask: cpumask = { let mut __init: cpumask = core::mem::zeroed();
__init };
    let mut cfg: *mut hif_cpu_affinity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hif_cpu_affinity);
    if (!((*(scn)).affinity_mgr_supported)) {
        return;
    }
    {
        cpus = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cpus; let __nv = (__old).wrapping_add(1); cpus = __nv; __old }; }
            if !({ { let __v: u32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpus) as u64))) as u32); cpus = __v; __v }; ((cpus) < ((((32 as i32)) as u32))) }) { break '__kf_loop_1; }
            if ((qdf_topology_physical_package_id(cpus)) == ((0 as i32))) {
                qdf_cpumask_set_cpu(cpus, (((&raw mut (cpu_mask))) as *mut cpumask));
            }
        }
    }
    cfg = (((((((((((&raw mut (*(scn)).irq_cpu_mask)) as *mut [hif_cpu_affinity; 25])).wrapping_offset((grp_id) as isize))) as *mut hif_cpu_affinity)).wrapping_offset((irq_num) as isize))) as *mut hif_cpu_affinity);
    qdf_cpumask_copy((((&raw mut (*(cfg)).current_irq_mask)) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
    qdf_cpumask_copy((((&raw mut (*(cfg)).wlan_requested_mask)) as *mut cpumask), (((((&raw mut (cpu_mask))) as *mut cpumask)) as *const cpumask));
    (*(cfg)).irq = irq;
    (*(cfg)).last_updated = (0 as u64);
    (*(cfg)).last_affined_away = (0 as u64);
    (*(cfg)).update_requested = ((0 as i32)) != 0;
}

// source line 3468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hif_set_load_balance_enabled_flag(mut hif_ctx: *mut hif_opaque_softc) {
    let mut scn: *mut hif_softc = ((hif_ctx) as *mut hif_softc);
    (*(scn)).is_load_balance_enabled = ((1 as i32)) != 0;
}

