// ===========================================================================
// LAYER 1: Module Core Logic — cam_ife_csid_hw_ver1
// Source: qcom/opensource/camera-kernel/drivers/cam_isp/isp_hw_mgr/isp_hw/ife_csid_hw/cam_ife_csid_hw_ver1.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t44_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static ver1_rx_irq_desc: [cam_ife_csid_irq_desc; 26] = unsafe { { let mut __init: [cam_ife_csid_irq_desc; 26] = core::mem::zeroed();
__init[0].desc = ((b"PHY_DL0_EOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[1].desc = ((b"PHY_DL1_EOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[2].desc = ((b"PHY_DL2_EOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[3].desc = ((b"PHY_DL3_EOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[4].desc = ((b"PHY_DL0_SOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[5].desc = ((b"PHY_DL1_SOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[6].desc = ((b"PHY_DL2_SOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[7].desc = ((b"PHY_DL3_SOT_CAPTURED\0".as_ptr()) as *mut u8);
__init[8].desc = ((b"LONG_PKT\0".as_ptr()) as *mut u8);
__init[9].desc = ((b"SHORT_PKT\0".as_ptr()) as *mut u8);
__init[10].desc = ((b"CPHY_PKT_HDR\0".as_ptr()) as *mut u8);
__init[11].desc = ((b"CPHY_EOT_RECEPTION: No EOT on lane/s\0".as_ptr()) as *mut u8);
__init[12].desc = ((b"CPHY_SOT_RECEPTION: Less SOTs on lane/s\0".as_ptr()) as *mut u8);
__init[13].desc = ((b"CSID:%d CPHY_PH_CRC CPHY: Pkt Hdr CRC mismatch\0".as_ptr()) as *mut u8);
__init[14].desc = ((b"WARNING_ECC\0".as_ptr()) as *mut u8);
__init[15].desc = ((b"ERROR_LANE0_FIFO_OVERFLOW\0".as_ptr()) as *mut u8);
__init[16].desc = ((b"ERROR_LANE1_FIFO_OVERFLOW\0".as_ptr()) as *mut u8);
__init[17].desc = ((b"ERROR_LANE2_FIFO_OVERFLOW\0".as_ptr()) as *mut u8);
__init[18].desc = ((b"ERROR_LANE3_FIFO_OVERFLOW\0".as_ptr()) as *mut u8);
__init[19].desc = ((b"ERROR_CRC\0".as_ptr()) as *mut u8);
__init[20].desc = ((b"ERROR_ECC\0".as_ptr()) as *mut u8);
__init[21].desc = ((b"ERROR_MMAPPED_VC_DT\0".as_ptr()) as *mut u8);
__init[22].desc = ((b"ERROR_UNMAPPED_VC_DT\0".as_ptr()) as *mut u8);
__init[23].desc = ((b"ERROR_STREAM_UNDERFLOW\0".as_ptr()) as *mut u8);
__init[24].desc = ((b"ERROR_UNBOUNDED_FRAME\0".as_ptr()) as *mut u8);
__init[25].desc = ((b"RST_DONE\0".as_ptr()) as *mut u8);
__init } };
    pub static ver1_path_irq_desc: [cam_ife_csid_irq_desc; 22] = unsafe { { let mut __init: [cam_ife_csid_irq_desc; 22] = core::mem::zeroed();
__init[0].desc = ((b"\0".as_ptr()) as *mut u8);
__init[1].desc = ((b"Reset_Done\0".as_ptr()) as *mut u8);
__init[2].desc = ((b"PATH_ERROR_O/P_FIFO_OVERFLOW: Slow IFE read\0".as_ptr()) as *mut u8);
__init[3].desc = ((b"SUBSAMPLED_EOF\0".as_ptr()) as *mut u8);
__init[4].desc = ((b"SUBSAMPLED_SOF\0".as_ptr()) as *mut u8);
__init[5].desc = ((b"FRAME_DROP_EOF\0".as_ptr()) as *mut u8);
__init[6].desc = ((b"FRAME_DROP_EOL\0".as_ptr()) as *mut u8);
__init[7].desc = ((b"FRAME_DROP_SOL\0".as_ptr()) as *mut u8);
__init[8].desc = ((b"FRAME_DROP_SOF\0".as_ptr()) as *mut u8);
__init[9].desc = ((b"INPUT_EOF\0".as_ptr()) as *mut u8);
__init[10].desc = ((b"INPUT_EOL\0".as_ptr()) as *mut u8);
__init[11].desc = ((b"INPUT_SOL\0".as_ptr()) as *mut u8);
__init[12].desc = ((b"INPUT_SOF\0".as_ptr()) as *mut u8);
__init[13].desc = ((b"ERROR_PIX_COUNT\0".as_ptr()) as *mut u8);
__init[14].desc = ((b"ERROR_LINE_COUNT\0".as_ptr()) as *mut u8);
__init[15].desc = ((b"PATH_ERROR_CCIF_VIOLATION: Bad frame timings\0".as_ptr()) as *mut u8);
__init[16].desc = ((b"FRAME_DROP\0".as_ptr()) as *mut u8);
__init[17].desc = ((b"PATH_OVERFLOW_RECOVERY: Back pressure/output fifo ovrfl\0".as_ptr()) as *mut u8);
__init[18].desc = ((b"ERROR_REC_CCIF_VIOLATION\0".as_ptr()) as *mut u8);
__init[19].desc = ((b"VCDT_GRP0_SEL\0".as_ptr()) as *mut u8);
__init[20].desc = ((b"VCDT_GRP1_SEL\0".as_ptr()) as *mut u8);
__init[21].desc = ((b"VCDT_GRP_CHANGE\0".as_ptr()) as *mut u8);
__init } };
}
use __globals::ver1_rx_irq_desc;
use __globals::ver1_path_irq_desc;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_ife_csid_hw_ver1_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_ife_csid_hw_ver1_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_ife_csid_hw_ver1_deinit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_ife_csid_hw_ver1_deinit ; .previous");

// source line 202
unsafe extern "C" fn cam_ife_csid_ver1_set_debug(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut debug_val: u32) -> i32 {
    let mut bit_pos: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    memset((((((&raw mut (*(csid_hw)).debug_info)) as *mut cam_ife_csid_debug_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
    ((*(csid_hw)).debug_info).debug_val = debug_val;
    '__kf_loop_1: while (debug_val) != 0 {
        if (!((((debug_val) & ((((1 as i32)) as u32)))) != 0)) {
            { let __old = debug_val; let __nv = (__old >> (((1 as i32)) as u32)); debug_val = __nv; __nv };
            { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
            continue '__kf_loop_1;
        }
        val = (((((1 as u64)) << ((bit_pos) as u32))) as u32);
        match ((val) as i128) {
            1 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            2 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            4 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((112 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            8 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((7 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            16 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            32 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            64 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            512 => '__kf_sw_2: {
                { let __lp = ((&raw mut ((*(csid_hw)).debug_info).rx_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4194304 as u64)) as u32))); *__lp = __nv; __nv };
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
        { let __old = debug_val; let __nv = (__old >> (((1 as i32)) as u32)); debug_val = __nv; __nv };
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
    }
    return (0 as i32);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_get_hw_caps(mut hw_priv: *mut core::ffi::c_void, mut get_hw_cap_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hw_caps: *mut cam_ife_csid_hw_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_hw_caps);
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    if (((!(!(hw_priv).is_null()))) || ((!(!(get_hw_cap_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_get_hw_caps\0".as_ptr()) as *const u8), (282 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    hw_caps = ((get_hw_cap_args) as *mut cam_ife_csid_hw_caps);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    soc_private = ((((*((*(csid_hw)).hw_info)).soc_info).soc_private) as *mut cam_csid_soc_private);
    (*(hw_caps)).num_rdis = (*((*(csid_reg)).cmn_reg)).num_rdis;
    (*(hw_caps)).num_pix = (*((*(csid_reg)).cmn_reg)).num_pix;
    (*(hw_caps)).num_ppp = (*((*(csid_reg)).cmn_reg)).num_ppp;
    (*(hw_caps)).major_version = (*((*(csid_reg)).cmn_reg)).major_version;
    (*(hw_caps)).minor_version = (*((*(csid_reg)).cmn_reg)).minor_version;
    (*(hw_caps)).version_incr = (*((*(csid_reg)).cmn_reg)).version_incr;
    (*(hw_caps)).global_reset_en = ((*((*(csid_reg)).cmn_reg)).global_reset) != 0;
    (*(hw_caps)).aup_rup_en = ((*((*(csid_reg)).cmn_reg)).aup_rup_supported) != 0;
    (*(hw_caps)).is_lite = (*(soc_private)).is_ife_csid_lite;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_get_hw_caps\0".as_ptr()) as *const u8), (309 as i32), ((b"CSID:%d No rdis:%d, no pix:%d, major:%d minor:%d ver :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(hw_caps)).num_rdis, (*(hw_caps)).num_pix, (*(hw_caps)).major_version, (*(hw_caps)).minor_version, (*(hw_caps)).version_incr);
 };
}
 };
    return rc;
}

// source line 314
unsafe extern "C" fn cam_ife_csid_ver1_prepare_reset(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut i: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_prepare_reset\0".as_ptr()) as *const u8), (329 as i32), ((b"CSID:%d Invalid HW State:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_prepare_reset\0".as_ptr()) as *const u8), (334 as i32), ((b"CSID:%d Csid reset\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    if ((*((*(csid_reg)).cmn_reg)).num_pix) != 0 {
        cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    }
    if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
        cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ppp_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_1; }
            cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_mask_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*((*(csid_reg)).csi2_reg)).irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
    if ((*((*(csid_reg)).cmn_reg)).num_pix) != 0 {
        cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ipp_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
    }
    if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
        cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ppp_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ppp_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_2; }
            cam_io_w_mb((*((*(csid_reg)).cmn_reg)).rdi_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_clear_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_udis))) { break '__kf_loop_3; }
            cam_io_w_mb((*((*(csid_reg)).cmn_reg)).udi_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_clear_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock), flags);
    cam_io_w_mb((((128 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    if ((*((*(csid_reg)).cmn_reg)).num_pix) != 0 {
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ppp_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_4; }
            cam_io_w_mb((((2 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).cfg0_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    return (0 as i32);
}

// source line 405
unsafe extern "C" fn cam_ife_csid_ver1_hw_reset(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut rem_jiffies: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        val = (0 as u32);
        rem_jiffies = (0 as u64);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
        reinit_completion((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        ((*(csid_hw)).flags).process_reset = ((1 as i32)) != 0;
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_mask_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        val = (*((*(csid_reg)).cmn_reg)).rst_hw_reg_stb;
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rst_strobes_addr) as isize) as *mut core::ffi::c_void));
        spin_unlock_irqrestore((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_hw_reset\0".as_ptr()) as *const u8), (445 as i32), ((b"CSID reset start\0".as_ptr()) as *const u8));
 };
}
 };
        rem_jiffies = cam_common_wait_for_completion_timeout((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion), msecs_to_jiffies((((100 as i32)) as u32)));
        if ((rem_jiffies) == ((0 as u64))) {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_status_addr) as isize) as *mut core::ffi::c_void));
            if (((val) & ((((1 as i32)) as u32)))) != 0 {
                cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_hw_reset\0".as_ptr()) as *const u8), (462 as i32), ((b"CSID:%d HW reset completed %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rem_jiffies);
 };
}
 };
                break '__lbl_end;
            }
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_hw_reset\0".as_ptr()) as *const u8), (466 as i32), ((b"CSID:%d hw csid_reset fail rc = %d\0".as_ptr()) as *const u8), rem_jiffies);
 };
            rc = ((110 as i32)).wrapping_neg();
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_hw_reset\0".as_ptr()) as *const u8), (471 as i32), ((b"CSID:%d hw reset completed %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rem_jiffies);
 };
}
 };
        }
    } // label: end
    ((*(csid_hw)).flags).process_reset = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 478
unsafe extern "C" fn cam_ife_csid_ver1_sw_reset(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut rem_jiffies: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        val = (0 as u32);
        rem_jiffies = (0 as u64);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
        reinit_completion((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        ((*(csid_hw)).flags).process_reset = ((1 as i32)) != 0;
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        val = (*((*(csid_reg)).cmn_reg)).rst_sw_reg_stb;
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).rst_strobes_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_mask_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        spin_unlock_irqrestore((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_sw_reset\0".as_ptr()) as *const u8), (521 as i32), ((b"CSID[%d] top reset start\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        rem_jiffies = cam_common_wait_for_completion_timeout((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion), msecs_to_jiffies((((100 as i32)) as u32)));
        if ((rem_jiffies) == ((0 as u64))) {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_status_addr) as isize) as *mut core::ffi::c_void));
            if (((val) & ((((1 as i32)) as u32)))) != 0 {
                cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_sw_reset\0".as_ptr()) as *const u8), (538 as i32), ((b"CSID:%d sw reset completed %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rem_jiffies);
 };
}
 };
                break '__lbl_end;
            }
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_sw_reset\0".as_ptr()) as *const u8), (543 as i32), ((b"CSID:%d sw csid_reset fail rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rem_jiffies);
 };
            rc = ((110 as i32)).wrapping_neg();
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_sw_reset\0".as_ptr()) as *const u8), (548 as i32), ((b"CSID:%d sw reset completed %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rem_jiffies);
 };
}
 };
        }
    } // label: end
    ((*(csid_hw)).flags).process_reset = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 555
unsafe extern "C" fn cam_ife_csid_ver1_global_reset(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        rc = cam_ife_csid_ver1_prepare_reset(csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_global_reset\0".as_ptr()) as *const u8), (563 as i32), ((b"CSID[%d] prepare reset failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        rc = cam_ife_csid_ver1_hw_reset(csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_global_reset\0".as_ptr()) as *const u8), (570 as i32), ((b"CSID[%d] hw reset failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_end;
        }
        rc = cam_ife_csid_ver1_sw_reset(csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_global_reset\0".as_ptr()) as *const u8), (577 as i32), ((b"CSID[%d] sw reset failed\0".as_ptr()) as *const u8));
 };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 582
unsafe extern "C" fn cam_ife_csid_path_reset(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut reset: *mut cam_csid_reset_cfg_args) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rem_jiffies: u64 = 0 as u64;
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    let mut irq_reg: i32 = (0 as i32);
    let mut id: i32 = (0 as i32);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    res = (*(reset)).node_res;
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (604 as i32), ((b"CSID:%d Invalid hw state :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_id) >= ((((12 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (610 as i32), ((b"CSID:%d Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (615 as i32), ((b"CSID:%d reset Resource[id:%d name:%s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    match (((*(res)).res_id) as i128) {
        5 => '__kf_sw_1: {
            path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
            break '__kf_sw_1;
        },
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            path_reg = (((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
            break '__kf_sw_1;
        },
        7 | 8 | 9 => '__kf_sw_1: {
            id = (((((*(res)).res_id).wrapping_sub((((7 as i32)) as u32)))) as i32);
            path_reg = (((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (641 as i32), ((b"Invalid res %d\0".as_ptr()) as *const u8), (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*((*(csid_reg)).cmn_reg)).rst_done_shift_val) as u32))) as u32))); val = __nv; __nv };
    irq_reg = cam_ife_csid_convert_res_to_irq_reg((*(res)).res_id);
    reinit_completion((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset((irq_reg) as isize))) as *mut completion));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*((*(csid_reg)).cmn_reg)).path_rst_stb_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).rst_strobes_addr) as isize) as *mut core::ffi::c_void));
    rem_jiffies = cam_common_wait_for_completion_timeout((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset((irq_reg) as isize))) as *mut completion), msecs_to_jiffies((((1000 as i32)) as u32)));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (662 as i32), ((b"CSID:%d resource[id:%d  name:%s] reset done\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    if (!((rem_jiffies) != 0)) {
        rc = ((110 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_path_reset\0".as_ptr()) as *const u8), (668 as i32), ((b"CSID:%d Res id %d fail rc = %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, rc);
 };
    }
    return rc;
}

// source line 674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_reset(mut hw_priv: *mut core::ffi::c_void, mut reset_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut reset: *mut cam_csid_reset_cfg_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_reset_cfg_args);
    let mut rc: i32 = (0 as i32);
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    reset = ((reset_args) as *mut cam_csid_reset_cfg_args);
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    match (((*(reset)).reset_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_global_reset(csid_hw);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_ife_csid_path_reset(csid_hw, reset);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_reset\0".as_ptr()) as *const u8), (697 as i32), ((b"CSID:Invalid reset type :%d\0".as_ptr()) as *const u8), (*(reset)).reset_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reset\0".as_ptr()) as *const u8), (704 as i32), ((b"CSID[%d] reset type :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reset)).reset_type);
 };
}
 };
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
}

// source line 710
unsafe extern "C" fn cam_ife_csid_ver1_deinit_rdi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    if (((((*(res)).res_state) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) > ((((4 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_rdi_path\0".as_ptr()) as *const u8), (728 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    path_reg = (((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_rdi_path\0".as_ptr()) as *const u8), (740 as i32), ((b"CSID:%d RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    if (((val) & ((*(path_reg)).format_measure_en_shift_val))) != 0 {
        { let __old = val; let __nv = (__old & ((!((*(path_reg)).format_measure_en_shift_val)))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((!((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    (*(res)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 770
unsafe extern "C" fn cam_ife_csid_ver1_deinit_udi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((((*(res)).res_state) != ((((3 as i32)) as u32)))) || ((((((*(res)).res_id) < ((((7 as i32)) as u32)))) || ((((*(res)).res_id) > ((((9 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_udi_path\0".as_ptr()) as *const u8), (789 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    id = (((*(res)).res_id).wrapping_sub((((7 as i32)) as u32)));
    path_reg = (((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_udi_path\0".as_ptr()) as *const u8), (802 as i32), ((b"CSID:%d RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    if (((((val) as u64)) & ((((1 as u64)) << (((*(path_reg)).format_measure_en_shift_val) as u32))))) != 0 {
        { let __old = val; let __nv = (__old & ((((!((((1 as u64)) << (((*(path_reg)).format_measure_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((!((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    (*(res)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 831
unsafe extern "C" fn cam_ife_csid_ver1_deinit_pxl_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    if (((*(res)).res_state) != ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_pxl_path\0".as_ptr()) as *const u8), (848 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
    } else {
        if (((*(res)).res_id) == ((((6 as i32)) as u32))) {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
        }
    }
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_pxl_path\0".as_ptr()) as *const u8), (863 as i32), ((b"CSID:%d PIX:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    if (((val) & ((*(path_reg)).format_measure_en_shift_val))) != 0 {
        { let __old = val; let __nv = (__old & ((!((*(path_reg)).format_measure_en_shift_val)))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old & ((!((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)))); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    (*(res)).res_state = (((2 as i32)) as u32);
    return rc;
}

// source line 892
unsafe extern "C" fn cam_ife_csid_ver1_stop_pxl_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node, mut stop_cmd: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut halt_cmd: u32 = (0 as u32);
    if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_pxl_path\0".as_ptr()) as *const u8), (910 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_id) >= ((((12 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_stop_pxl_path\0".as_ptr()) as *const u8), (916 as i32), ((b"CSID:%d Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
    } else {
        if (((*(res)).res_id) == ((((6 as i32)) as u32))) {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
        }
    }
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_pxl_path\0".as_ptr()) as *const u8), (931 as i32), ((b"CSID:%d PIX:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    if ((stop_cmd) == ((((2 as i32)) as u32))) {
        halt_cmd = (*(path_reg)).halt_immediate;
    } else {
        if ((stop_cmd) == ((0 as u32))) {
            halt_cmd = (*(path_reg)).halt_frame_boundary;
        } else {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_pxl_path\0".as_ptr()) as *const u8), (943 as i32), ((b"CSID:%d un supported stop command:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, stop_cmd);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    if (((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(path_cfg)).sync_mode) == ((0 as u32))))) {
        { let __old = val; let __nv = (__old & ((((!((3 as i32)))) as u32))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (halt_cmd)); val = __nv; __nv };
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    }
    if (((((*(path_cfg)).sync_mode) == ((((2 as i32)) as u32)))) && (((stop_cmd) == ((((2 as i32)) as u32))))) {
        { let __old = val; let __nv = (__old & ((((!((15 as i32)))) as u32))); val = __nv; __nv };
        { let __old = val; let __nv = (__old | (halt_cmd)); val = __nv; __nv };
        { let __old = val; let __nv = (__old | ((((*(path_reg)).halt_mode_master) << (((*(path_reg)).halt_mode_shift) as u32)))); val = __nv; __nv };
        cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 976
unsafe extern "C" fn cam_ife_csid_ver1_stop_rdi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node, mut stop_cmd: u32) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_rdi_path\0".as_ptr()) as *const u8), (994 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_id) >= ((((5 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_stop_rdi_path\0".as_ptr()) as *const u8), (1000 as i32), ((b"CSID:%d Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    path_reg = (((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_rdi_path\0".as_ptr()) as *const u8), (1011 as i32), ((b"CSID:%d PIX:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((((stop_cmd) != ((0 as u32)))) && (((stop_cmd) != ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_rdi_path\0".as_ptr()) as *const u8), (1020 as i32), ((b"CSID:%d un supported stop command:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, stop_cmd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old & ((((!((3 as i32)))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | (stop_cmd)); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    return rc;
}

// source line 1034
unsafe extern "C" fn cam_ife_csid_ver1_stop_udi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node, mut stop_cmd: u32) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_udi_path\0".as_ptr()) as *const u8), (1052 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(res)).res_id) < ((((7 as i32)) as u32)))) || ((((*(res)).res_id) > ((((9 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_stop_udi_path\0".as_ptr()) as *const u8), (1059 as i32), ((b"CSID:%d Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    id = (((*(res)).res_id).wrapping_sub((((7 as i32)) as u32)));
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    path_reg = (((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_udi_path\0".as_ptr()) as *const u8), (1071 as i32), ((b"CSID:%d RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    if ((((stop_cmd) != ((0 as u32)))) && (((stop_cmd) != ((((2 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop_udi_path\0".as_ptr()) as *const u8), (1080 as i32), ((b"CSID:%d un supported stop command:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, stop_cmd);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old & ((((!((3 as i32)))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | (stop_cmd)); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    return rc;
}

// source line 1094
unsafe extern "C" fn cam_ife_csid_hw_ver1_path_cfg(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut path_cfg: *mut cam_ife_csid_ver1_path_cfg, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut cid: u32) -> i32 {
    (*(path_cfg)).cid = cid;
    (*(path_cfg)).in_format = (*((((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    (*(path_cfg)).out_format = (*((*(reserve)).out_port)).format;
    (*(path_cfg)).sync_mode = (*(reserve)).sync_mode;
    (*(path_cfg)).height = (*((*(reserve)).in_port)).height;
    (*(path_cfg)).start_line = (*((*(reserve)).in_port)).line_start;
    (*(path_cfg)).end_line = (*((*(reserve)).in_port)).line_stop;
    (*(path_cfg)).crop_enable = (*(reserve)).crop_enable;
    (*(path_cfg)).drop_enable = (*(reserve)).drop_enable;
    (*(path_cfg)).horizontal_bin = (*((*(reserve)).in_port)).horizontal_bin;
    (*(path_cfg)).qcfa_bin = (*((*(reserve)).in_port)).qcfa_bin;
    (*(path_cfg)).num_bytes_out = (*((*(reserve)).in_port)).num_bytes_out;
    if (((*(reserve)).sync_mode) == ((((1 as i32)) as u32))) {
        (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).left_start;
        (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).left_stop;
        (*(path_cfg)).width = (*((*(reserve)).in_port)).left_width;
        if (((((*(reserve)).res_id) >= ((0 as u32)))) && ((((*(reserve)).res_id) <= ((((4 as i32)) as u32))))) {
            (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).right_stop;
            (*(path_cfg)).width = (((((*(path_cfg)).end_pixel).wrapping_sub((*(path_cfg)).start_pixel))).wrapping_add((((1 as i32)) as u32)));
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_path_cfg\0".as_ptr()) as *const u8), (1130 as i32), ((b"CSID:%d res:%d master:startpixel 0x%x endpixel:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_pixel, (*(path_cfg)).end_pixel);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_path_cfg\0".as_ptr()) as *const u8), (1134 as i32), ((b"CSID:%d res:%d master:line start:0x%x line end:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
}
 };
    } else {
        if (((*(reserve)).sync_mode) == ((((2 as i32)) as u32))) {
            (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).right_start;
            (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).right_stop;
            (*(path_cfg)).width = (*((*(reserve)).in_port)).right_width;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_path_cfg\0".as_ptr()) as *const u8), (1143 as i32), ((b"CSID:%d res:%d slave:start:0x%x end:0x%x width 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_pixel, (*(path_cfg)).end_pixel, (*(path_cfg)).width);
 };
}
 };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_path_cfg\0".as_ptr()) as *const u8), (1147 as i32), ((b"CSID:%d res:%d slave:line start:0x%x line end:0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(path_cfg)).start_line, (*(path_cfg)).end_line);
 };
}
 };
        } else {
            (*(path_cfg)).width = (*((*(reserve)).in_port)).left_width;
            (*(path_cfg)).start_pixel = (*((*(reserve)).in_port)).left_start;
            (*(path_cfg)).end_pixel = (*((*(reserve)).in_port)).left_stop;
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_path_cfg\0".as_ptr()) as *const u8), (1157 as i32), ((b"CSID:%d res:%d left width %d start: %d stop:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*((*(reserve)).in_port)).left_width, (*((*(reserve)).in_port)).left_start, (*((*(reserve)).in_port)).left_stop);
 };
}
 };
        }
    }
    return (0 as i32);
}

// source line 1162
unsafe extern "C" fn cam_ife_csid_ver1_rx_capture_config(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rx_cfg: *mut cam_ife_csid_rx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_rx_cfg);
    let mut vc: u32 = 0 as u32;
    let mut dt: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut val: u32 = (0 as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((4 as i32)) as u32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).cid_cnt) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_rx_capture_config\0".as_ptr()) as *const u8), (1177 as i32), ((b"CSID[%d] no valid cid\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return (0 as i32);
    }
    rx_cfg = (((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_rx_cfg);
    vc = ((*((((&raw mut ((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc;
    dt = ((*((((&raw mut ((*((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset((i) as isize))).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt;
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((16 as u64)))) != 0 {
        val = (((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_short_pkt_en_shift) as u32))) as u32)) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_short_pkt_vc_shift) as u32))));
    }
    { let __old = val; let __nv = (__old | ((((((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_en_shift) as u32))) as u32)) | (((dt) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_dt_shift) as u32))))) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_long_pkt_vc_shift) as u32)))))); val = __nv; __nv };
    if (((*(rx_cfg)).lane_type) == ((((1 as i32)) as u32))) {
        { let __old = val; let __nv = (__old | ((((((((((1 as i32)) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_en_shift) as u32))) as u32)) | (((dt) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_dt_shift) as u32))))) | (((vc) << (((*((*(csid_reg)).csi2_reg)).capture_cphy_pkt_vc_shift) as u32)))))); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).capture_ctrl_addr) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1211
unsafe extern "C" fn cam_ife_csid_ver1_tpg_config(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut reserve: *mut cam_csid_hw_reserve_resource_args) -> i32 {
    if ((*(csid_hw)).flags).tpg_configured {
        return (0 as i32);
    }
    match (((*((*(reserve)).in_port)).test_pattern) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            ((*(csid_hw)).tpg_cfg).test_pattern = (*((*(reserve)).in_port)).test_pattern;
            break '__kf_sw_1;
        },
        4 | 5 | 6 | 7 => '__kf_sw_1: {
            ((*(csid_hw)).tpg_cfg).test_pattern = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_tpg_config\0".as_ptr()) as *const u8), (1236 as i32), ((b"CSID[%d] invalid test_pattern %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(reserve)).in_port)).test_pattern);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    match (((*((((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as i128) {
        2 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((1 as i32)) as u32);
            break '__kf_sw_2;
        },
        3 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((2 as i32)) as u32);
            break '__kf_sw_2;
        },
        4 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((3 as i32)) as u32);
            break '__kf_sw_2;
        },
        5 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((4 as i32)) as u32);
            break '__kf_sw_2;
        },
        6 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((5 as i32)) as u32);
            break '__kf_sw_2;
        },
        34 => '__kf_sw_2: {
            ((*(csid_hw)).tpg_cfg).encode_format = (((1 as i32)) as u32);
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_tpg_config\0".as_ptr()) as *const u8), (1262 as i32), ((b"CSID[%d] invalid input format %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*((*(reserve)).in_port)).format)) as *mut u32));
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    if ((*((*(reserve)).in_port)).usage_type) != 0 {
        ((*(csid_hw)).tpg_cfg).width = (((*((*(reserve)).in_port)).right_stop).wrapping_add((((1 as i32)) as u32)));
    } else {
        ((*(csid_hw)).tpg_cfg).width = (*((*(reserve)).in_port)).left_width;
    }
    ((*(csid_hw)).tpg_cfg).height = (*((*(reserve)).in_port)).height;
    ((*(csid_hw)).flags).tpg_configured = ((1 as i32)) != 0;
    ((*(csid_hw)).tpg_cfg).vc = (*((((&raw mut (*((*(reserve)).in_port)).vc)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ((*(csid_hw)).tpg_cfg).dt = (*((((&raw mut (*((*(reserve)).in_port)).dt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    return (0 as i32);
}

// source line 1277
unsafe extern "C" fn cam_ife_csid_ver1_tpg_start(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut base: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    if ((*(csid_hw)).flags).tpg_enabled {
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1292 as i32), ((b"CSID:%d start CSID TPG\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1296 as i32), ((b"================ TPG ============\0".as_ptr()) as *const u8));
 };
}
 };
    base = (((1536 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
            val = cam_io_r_mb(((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((base) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((i).wrapping_mul((((4 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1304 as i32), ((b"reg 0x%x = 0x%x\0".as_ptr()) as *const u8), ((base).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))), val);
 };
}
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1307 as i32), ((b"================ IPP =============\0".as_ptr()) as *const u8));
 };
}
 };
    base = (((512 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((10 as i32)) as u32)))) { break '__kf_loop_2; }
            val = cam_io_r_mb(((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((base) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((i).wrapping_mul((((4 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1314 as i32), ((b"reg 0x%x = 0x%x\0".as_ptr()) as *const u8), ((base).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))), val);
 };
}
 };
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1317 as i32), ((b"================ RX =============\0".as_ptr()) as *const u8));
 };
}
 };
    base = (((256 as i32)) as u32);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((5 as i32)) as u32)))) { break '__kf_loop_3; }
            val = cam_io_r_mb(((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((base) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((i).wrapping_mul((((4 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1324 as i32), ((b"reg 0x%x = 0x%x\0".as_ptr()) as *const u8), ((base).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32))))), val);
 };
}
 };
        }
    }
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((*(csid_hw)).tpg_cfg).usage_type) != 0 {
        rc = cam_ife_csid_enable_ife_force_clock_on(soc_info, (*((*(csid_reg)).tpg_reg)).cpas_ife_reg_offset);
        if (rc) != 0 {
            return rc;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1338 as i32), ((b"============ TPG control ============\0".as_ptr()) as *const u8));
 };
}
 };
    val = (((*((*(csid_reg)).tpg_reg)).ctrl_cfg) | (((((((*(csid_hw)).rx_cfg).lane_num).wrapping_sub((((1 as i32)) as u32)))) & ((*((*(csid_reg)).tpg_reg)).num_active_lanes_mask))));
    ((*(csid_hw)).flags).tpg_enabled = ((1 as i32)) != 0;
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).tpg_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((1536 as i32)) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_start\0".as_ptr()) as *const u8), (1348 as i32), ((b"reg 0x%x = 0x%x\0".as_ptr()) as *const u8), (1536 as i32), val);
 };
}
 };
    return (0 as i32);
}

// source line 1353
unsafe extern "C" fn cam_ife_csid_ver1_tpg_stop(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    if (!(((*(csid_hw)).flags).tpg_enabled)) {
        return (0 as i32);
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_stop\0".as_ptr()) as *const u8), (1368 as i32), ((b"CSID:%d stop CSID TPG\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    if (((*(csid_hw)).tpg_cfg).usage_type) != 0 {
        rc = cam_ife_csid_disable_ife_force_clock_on(soc_info, (*((*(csid_reg)).tpg_reg)).cpas_ife_reg_offset);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_tpg_stop\0".as_ptr()) as *const u8), (1374 as i32), ((b"Dual isp case: Disable IFE force clk. rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).tpg_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    ((*(csid_hw)).flags).tpg_enabled = ((0 as i32)) != 0;
    ((*(csid_hw)).flags).tpg_configured = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 1386
unsafe extern "C" fn cam_ife_csid_ver1_init_tpg_hw(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut tpg_reg: *mut cam_ife_csid_ver1_tpg_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_tpg_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut val: u32 = (0 as u32);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    tpg_reg = (*(csid_reg)).tpg_reg;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_tpg_hw\0".as_ptr()) as *const u8), (1400 as i32), ((b"CSID:%d TPG config\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    val = (((((*(tpg_reg)).num_frames) << (((*(tpg_reg)).num_frame_shift) as u32))) | (((*(csid_hw)).tpg_cfg).vc));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).vc_cfg0_addr) as isize) as *mut core::ffi::c_void));
    val = (((((*(tpg_reg)).vbi) << (((*(tpg_reg)).vbi_shift) as u32))) | ((((*(tpg_reg)).hbi) << (((*(tpg_reg)).hbi_shift) as u32))));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).vc_cfg1_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(tpg_reg)).lfsr_seed, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).lfsr_seed_addr) as isize) as *mut core::ffi::c_void));
    val = ((((((*(csid_hw)).tpg_cfg).width) << (((*(tpg_reg)).width_shift) as u32))) | (((*(csid_hw)).tpg_cfg).height));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).dt_n_cfg_0_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(csid_hw)).tpg_cfg).dt, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).tpg_reg)).dt_n_cfg_1_addr) as isize) as *mut core::ffi::c_void));
    val = ((((((*(csid_hw)).tpg_cfg).encode_format) << (((*(tpg_reg)).fmt_shift) as u32))) | ((*(tpg_reg)).payload_mode));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).tpg_reg)).dt_n_cfg_2_addr) as isize) as *mut core::ffi::c_void));
    val = (((*(tpg_reg)).color_bar) << (((*(tpg_reg)).color_bar_shift) as u32));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).color_bars_cfg_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(((*(csid_hw)).tpg_cfg).test_pattern, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(tpg_reg)).common_gen_cfg_addr) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1446
unsafe extern "C" fn cam_ife_csid_hw_ver1_rx_cfg(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut reserve: *mut cam_csid_hw_reserve_resource_args) -> i32 {
    if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
        { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_rx_cfg\0".as_ptr()) as *const u8), (1455 as i32), ((b"CSID %u Rx already reserved cnt %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
        return (0 as i32);
    }
    ((*(csid_hw)).rx_cfg).lane_cfg = (*((*(reserve)).in_port)).lane_cfg;
    ((*(csid_hw)).rx_cfg).lane_type = (*((*(reserve)).in_port)).lane_type;
    ((*(csid_hw)).rx_cfg).lane_num = (*((*(reserve)).in_port)).lane_num;
    (*(csid_hw)).res_type = (*((*(reserve)).in_port)).res_type;
    ((*(csid_hw)).rx_cfg).epd_supported = (((*((*(reserve)).in_port)).epd_supported) as u32);
    match (((*((*(reserve)).in_port)).res_type) as i128) {
        16384 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (0 as u32);
            break '__kf_sw_1;
        },
        16392 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (0 as u32);
            break '__kf_sw_1;
        },
        16393 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        16394 => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ((*(csid_hw)).rx_cfg).phy_sel = (((((*((*(reserve)).in_port)).res_type) & ((((255 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)));
            break '__kf_sw_1;
        },
    }
    { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_rx_cfg\0".as_ptr()) as *const u8), (1494 as i32), ((b"CSID:%u Lane cfg:0x%x type:%u num:%u res:0x%x, res_cnt %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(reserve)).in_port)).lane_cfg, (*((*(reserve)).in_port)).lane_type, (*((*(reserve)).in_port)).lane_num, (*((*(reserve)).in_port)).res_type, ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
    return (0 as i32);
}

// source line 1500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver1_hw_cfg(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut path_cfg: *mut cam_ife_csid_ver1_path_cfg, mut reserve: *mut cam_csid_hw_reserve_resource_args, mut cid: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    cam_ife_csid_hw_ver1_rx_cfg(csid_hw, reserve);
    cam_ife_csid_hw_ver1_path_cfg(csid_hw, path_cfg, reserve, cid);
    if (((*(reserve)).res_type) == ((((16384 as i32)) as u32))) {
        rc = cam_ife_csid_ver1_tpg_config(csid_hw, reserve);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_hw_cfg\0".as_ptr()) as *const u8), (1518 as i32), ((b"CSID[%d] Res_id %d tpg config fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
        }
    }
    return rc;
}

// source line 1524
unsafe extern "C" fn cam_ife_csid_check_cust_node(mut reserve: *mut cam_csid_hw_reserve_resource_args, mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    if (!(((*((*(reserve)).in_port)).cust_node) != 0)) {
        return (0 as i32);
    }
    if (((*((*(reserve)).in_port)).usage_type) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_cust_node\0".as_ptr()) as *const u8), (1536 as i32), ((b"Dual IFE is not supported for cust_node %u\0".as_ptr()) as *const u8), (*((*(reserve)).in_port)).cust_node);
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    if (!(((((((*((((&raw mut (*(csid_reg)).csid_cust_node_map)) as *const u32)).wrapping_offset(((*((*(csid_hw)).hw_intf)).hw_idx) as isize))) as u64)) & ((((1 as u64)) << (((*((*(reserve)).in_port)).cust_node) as u32))))) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_check_cust_node\0".as_ptr()) as *const u8), (1548 as i32), ((b"Invalid CSID:%u cust_node %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(reserve)).in_port)).cust_node);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1555
unsafe extern "C" fn cam_ife_csid_ver1_is_width_valid_by_fuse(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut width: u32) -> bool {
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut fuse_val: u32 = (!((0 as u32)));
    cam_cpas_is_feature_supported((((3 as i32)) as u32), (0 as u32), (((&raw mut (fuse_val))) as *mut u32));
    if ((fuse_val) == ((!((0 as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_is_width_valid_by_fuse\0".as_ptr()) as *const u8), (1567 as i32), ((b"CSID[%u] Fuse not present\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return ((1 as i32)) != 0;
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    if ((fuse_val) > ((*(csid_reg)).width_fuse_max_val)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_is_width_valid_by_fuse\0".as_ptr()) as *const u8), (1575 as i32), ((b"Invalid fuse value %u\0".as_ptr()) as *const u8), fuse_val);
 };
        return ((0 as i32)) != 0;
    }
    if ((width) > ((*((((&raw mut (*(csid_reg)).fused_max_width)) as *const u32)).wrapping_offset((fuse_val) as isize)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_is_width_valid_by_fuse\0".as_ptr()) as *const u8), (1583 as i32), ((b"CSID[%u] Resolution not supported required_width: %d max_supported_width: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, width, (*((((&raw mut (*(csid_reg)).fused_max_width)) as *const u32)).wrapping_offset((fuse_val) as isize)));
 };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1590
unsafe extern "C" fn cam_ife_csid_ver1_is_width_valid_by_dt(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut width: u32) -> bool {
    let mut soc_private: *mut cam_csid_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_soc_private);
    soc_private = ((((*((*(csid_hw)).hw_info)).soc_info).soc_private) as *mut cam_csid_soc_private);
    if (!((*(soc_private)).max_width_enabled)) {
        return ((1 as i32)) != 0;
    }
    if ((width) > ((*(soc_private)).max_width)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_is_width_valid_by_dt\0".as_ptr()) as *const u8), (1606 as i32), ((b"CSID[%u] Resolution not supported required_width: %d max_supported_width: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, width, (*(soc_private)).max_width);
 };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_is_width_valid(mut reserve: *mut cam_csid_hw_reserve_resource_args, mut csid_hw: *mut cam_ife_csid_ver1_hw) -> bool {
    let mut width: u32 = (0 as u32);
    if (((*(reserve)).res_id) != ((((5 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    if (((((*(reserve)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(reserve)).sync_mode) == ((0 as u32))))) {
        width = (((((*((*(reserve)).in_port)).left_stop).wrapping_sub((*((*(reserve)).in_port)).left_start))).wrapping_add((((1 as i32)) as u32)));
    } else {
        if (((*(reserve)).sync_mode) == ((((2 as i32)) as u32))) {
            width = (((((*((*(reserve)).in_port)).right_stop).wrapping_sub((*((*(reserve)).in_port)).right_start))).wrapping_add((((1 as i32)) as u32)));
        }
    }
    if (!(cam_ife_csid_ver1_is_width_valid_by_fuse(csid_hw, width))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_is_width_valid\0".as_ptr()) as *const u8), (1632 as i32), ((b"CSID[%u] width limited by fuse\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((0 as i32)) != 0;
    }
    if (!(cam_ife_csid_ver1_is_width_valid_by_dt(csid_hw, width))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_is_width_valid\0".as_ptr()) as *const u8), (1638 as i32), ((b"CSID[%u] width limited by dt\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1645
unsafe extern "C" fn cam_ife_csid_ver1_in_port_validate(mut reserve: *mut cam_csid_hw_reserve_resource_args, mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        rc = (0 as i32);
        rc = cam_ife_csid_check_in_port_args(reserve, (*((*(csid_hw)).hw_intf)).hw_idx);
        if (rc) != 0 {
            break '__lbl_err;
        }
        if (!(cam_ife_csid_ver1_is_width_valid(reserve, csid_hw))) {
            break '__lbl_err;
        }
        if ((*((*(reserve)).in_port)).cust_node) != 0 {
            rc = cam_ife_csid_check_cust_node(reserve, csid_hw);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_in_port_validate\0".as_ptr()) as *const u8), (1664 as i32), ((b"Custom node config error\0".as_ptr()) as *const u8));
 };
                break '__lbl_err;
            }
        }
        if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
            if (((*(csid_hw)).res_type) != ((*((*(reserve)).in_port)).res_type)) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_in_port_validate\0".as_ptr()) as *const u8), (1676 as i32), ((b"CSID[%d ]Invalid res[%x] in_res_type[%x]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).res_type, (*((*(reserve)).in_port)).res_type);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if ((((((((*(csid_hw)).rx_cfg).lane_cfg) != ((*((*(reserve)).in_port)).lane_cfg))) || (((((*(csid_hw)).rx_cfg).lane_type) != ((*((*(reserve)).in_port)).lane_type))))) || (((((*(csid_hw)).rx_cfg).lane_num) != ((*((*(reserve)).in_port)).lane_num)))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_in_port_validate\0".as_ptr()) as *const u8), (1695 as i32), ((b"[%d] lane: num[%d %d] type[%d %d] cfg[%d %d]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).rx_cfg).lane_num, (*((*(reserve)).in_port)).lane_num, ((*(csid_hw)).rx_cfg).lane_type, (*((*(reserve)).in_port)).lane_type, ((*(csid_hw)).rx_cfg).lane_cfg, (*((*(reserve)).in_port)).lane_cfg);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        return rc;
    } // label: err
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_in_port_validate\0".as_ptr()) as *const u8), (1704 as i32), ((b"Invalid args csid[%d] rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
    return rc;
    0 as i32
}

// source line 1709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_reserve(mut hw_priv: *mut core::ffi::c_void, mut reserve_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut reserve: *mut cam_csid_hw_reserve_resource_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_reserve_resource_args);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut cid: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    reserve = ((reserve_args) as *mut cam_csid_hw_reserve_resource_args);
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    if (((*(reserve)).res_id) >= ((((12 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1728 as i32), ((b"CSID %d invalid Res_id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    res = (((((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((*(reserve)).res_id) as isize))) as *mut cam_isp_resource_node);
    if (((*(res)).res_state) != ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1736 as i32), ((b"CSID %d Res_id %d state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_ife_csid_ver1_in_port_validate(reserve, csid_hw);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1743 as i32), ((b"CSID[%d] res_id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
}
 };
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1747 as i32), ((b"CSID %d Res_id %d port validation failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id);
 };
}
 };
        return rc;
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    if (!(!(path_cfg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1757 as i32), ((b"CSID %d Unallocated Res_id %d state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_ife_csid_cid_reserve((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data), (((&raw mut (cid))) as *mut u32), (*((*(csid_hw)).hw_intf)).hw_idx, reserve);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1767 as i32), ((b"CSID %d Res_id %d state %d invalid cid %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (*(res)).res_state, cid);
 };
        return rc;
    }
    rc = cam_ife_csid_hw_ver1_hw_cfg(csid_hw, path_cfg, reserve, cid);
    (*(res)).res_state = (((2 as i32)) as u32);
    (*(reserve)).node_res = res;
    (*(csid_hw)).event_cb = (*(reserve)).event_cb;
    (*(csid_hw)).token = (*(reserve)).cb_priv;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_reserve\0".as_ptr()) as *const u8), (1780 as i32), ((b"CSID %d Resource[id:%d name:%s] state %d cid %d rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(reserve)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_state, cid, rc);
 };
}
 };
    return (0 as i32);
}

// source line 1785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_release(mut hw_priv: *mut core::ffi::c_void, mut release_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
        rc = (0 as i32);
        if (((((!(!(hw_priv).is_null()))) || ((!(!(release_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1796 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
        res = ((release_args) as *mut cam_isp_resource_node);
        if (((*(res)).res_type) != ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1807 as i32), ((b"CSID:%d Invalid res type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        if (((((*(res)).res_type) == ((((3 as i32)) as u32)))) && ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1817 as i32), ((b"CSID:%d Invalid res type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(res)).res_state) <= ((((1 as i32)) as u32)))) || ((((*(res)).res_state) >= ((((4 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1828 as i32), ((b"CSID:%d res type:%d Res %d in state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1833 as i32), ((b"CSID:%d res type :%d Resource id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
        path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
        if (((*(path_cfg)).cid) >= ((((4 as i32)) as u32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1839 as i32), ((b"CSID:%d Invalid cid:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).cid);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        cam_ife_csid_cid_release((((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).cid);
        memset(((path_cfg) as *mut core::ffi::c_void), (0 as i32), (68u64));
        if (((*(csid_hw)).counters).csi2_reserve_cnt) != 0 {
            { let __lp = ((&raw mut ((*(csid_hw)).counters).csi2_reserve_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if (!((((*(csid_hw)).counters).csi2_reserve_cnt) != 0)) {
            memset((((((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_rx_cfg)) as *mut core::ffi::c_void), (0 as i32), (48u64));
            memset((((((&raw mut (*(csid_hw)).debug_info)) as *mut cam_ife_csid_debug_info)) as *mut core::ffi::c_void), (0 as i32), (36u64));
            (*(csid_hw)).event_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut core::ffi::c_void) -> i32>::None);
            (*(csid_hw)).token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_release\0".as_ptr()) as *const u8), (1863 as i32), ((b"CSID:%d res type :%d Resource[id:%d name:%s] csi2_reserve_cnt:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), ((*(csid_hw)).counters).csi2_reserve_cnt);
 };
}
 };
        (*(res)).res_state = (((1 as i32)) as u32);
    } // label: end
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1871
unsafe extern "C" fn cam_ife_csid_ver1_start_rdi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    if (((((*(res)).res_state) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) > ((((4 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_rdi_path\0".as_ptr()) as *const u8), (1889 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    path_reg = (((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_rdi_path\0".as_ptr()) as *const u8), (1901 as i32), ((b"CSID:%d RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_start_rdi_path\0".as_ptr()) as *const u8), (1911 as i32), ((b"CSID:%d start: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    val = (((((((((((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask))) | (((*(csid_hw)).debug_info).path_mask))) as u64)) | ((2 as u64)))) as u32);
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    (*(res)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1922
unsafe extern "C" fn cam_ife_csid_ver1_start_udi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut core_info: *mut cam_ife_csid_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_core_info);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    if (((((*(res)).res_state) != ((((3 as i32)) as u32)))) || ((((((*(res)).res_id) < ((((7 as i32)) as u32)))) || ((((*(res)).res_id) > ((((9 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_udi_path\0".as_ptr()) as *const u8), (1941 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    core_info = (*(csid_hw)).core_info;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*(core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    id = (((*(res)).res_id).wrapping_sub((((7 as i32)) as u32)));
    path_reg = (((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_udi_path\0".as_ptr()) as *const u8), (1955 as i32), ((b"CSID:%d UDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_start_udi_path\0".as_ptr()) as *const u8), (1965 as i32), ((b"CSID:%d Start:%s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
    val = (((((((((((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask))) | (((*(csid_hw)).debug_info).path_mask))) as u64)) | ((2 as u64)))) as u32);
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    (*(res)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 1976
unsafe extern "C" fn cam_ife_csid_ver1_start_pix_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut val: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut ipp_path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    if (((*(res)).res_state) != ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_pix_path\0".as_ptr()) as *const u8), (1994 as i32), ((b"CSID:%d %s path res type:%d res_id:%d Invalid state%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (((&raw mut (*(res)).res_name)) as *mut u8), (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
    } else {
        if (((*(res)).res_id) == ((((6 as i32)) as u32))) {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
        }
    }
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start_pix_path\0".as_ptr()) as *const u8), (2009 as i32), ((b"CSID:%d PIX:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
        val = (((*(path_reg)).halt_master_sel_master_val) << (((*(path_reg)).halt_master_sel_shift) as u32));
        if (((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32))) {
            { let __old = val; let __nv = (__old | ((((*(path_reg)).halt_mode_master) << (((*(path_reg)).halt_mode_shift) as u32)))); val = __nv; __nv };
        } else {
            if (((*(path_cfg)).sync_mode) == ((((2 as i32)) as u32))) {
                { let __old = val; let __nv = (__old | ((((*(path_reg)).halt_mode_slave) << (((*(path_reg)).halt_mode_shift) as u32)))); val = __nv; __nv };
            } else {
                val = (0 as u32);
            }
        }
    } else {
        if (((*(res)).res_id) == ((((6 as i32)) as u32))) {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
            if (((*(path_cfg)).sync_mode) == ((0 as u32))) {
                val = (0 as u32);
            } else {
                val = (((*(path_reg)).halt_mode_slave) << (((*(path_reg)).halt_mode_shift) as u32));
                ipp_path_cfg = ((((*((((&raw mut (*(csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
                if (((*(ipp_path_cfg)).sync_mode) == ((((1 as i32)) as u32))) {
                    { let __old = val; let __nv = (__old | ((((*(path_reg)).halt_master_sel_master_val) << (((*(path_reg)).halt_master_sel_shift) as u32)))); val = __nv; __nv };
                }
            }
        }
    }
    if (((((*(path_cfg)).sync_mode) == ((((1 as i32)) as u32)))) || ((((*(path_cfg)).sync_mode) == ((0 as u32))))) {
        { let __old = val; let __nv = (__old | ((*(path_reg)).resume_frame_boundary)); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_start_pix_path\0".as_ptr()) as *const u8), (2073 as i32), ((b"CSID:%d Resource[id:%d name:%s]ctrl val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    val = (((((((((((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask))) | (((*(csid_hw)).debug_info).path_mask))) as u64)) | ((2 as u64)))) as u32);
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    (*(res)).res_state = (((4 as i32)) as u32);
    return rc;
}

// source line 2085
unsafe extern "C" fn cam_ife_csid_ver1_enable_csi2(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut csi2_reg: *const cam_ife_csid_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_csi2_rx_reg_info);
    let mut val: u32 = (0 as u32);
    let mut rx_cfg: *mut cam_ife_csid_rx_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_rx_cfg);
    let mut vc_full_width: i32 = 0 as i32;
    if ((*(csid_hw)).flags).rx_enabled {
        return (0 as i32);
    }
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    csi2_reg = (((*(csid_reg)).csi2_reg) as *const cam_ife_csid_csi2_rx_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    rx_cfg = (((&raw mut (*(csid_hw)).rx_cfg)) as *mut cam_ife_csid_rx_cfg);
    val = (((((((((*(rx_cfg)).lane_cfg) << (((*(csi2_reg)).lane_cfg_shift) as u32))) | ((((((*(rx_cfg)).lane_num).wrapping_sub((((1 as i32)) as u32)))) << (((*(csi2_reg)).lane_num_shift) as u32))))) | ((((*(rx_cfg)).lane_type) << (((*(csi2_reg)).phy_type_shift) as u32))))) | ((((*(rx_cfg)).phy_sel) << (((*(csi2_reg)).phy_num_shift) as u32))));
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    val = (((((1 as i32)) << (((*(csi2_reg)).misr_enable_shift_val) as u32))) as u32);
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).ecc_correction_shift_en) as u32))) as u32))); val = __nv; __nv };
    vc_full_width = cam_ife_csid_is_vc_full_width((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data));
    if ((vc_full_width) == ((1 as i32))) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(csi2_reg)).vc_mode_shift_val) as u32))) as u32))); val = __nv; __nv };
    } else {
        if ((vc_full_width) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_enable_csi2\0".as_ptr()) as *const u8), (2122 as i32), ((b"Error VC DT\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    rc = cam_ife_csid_ver1_hw_reset(csid_hw);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_enable_csi2\0".as_ptr()) as *const u8), (2132 as i32), ((b"CSID[%d] hw reset fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return rc;
    }
    ((*(csid_hw)).flags).rx_enabled = ((1 as i32)) != 0;
    if (((*(csid_hw)).res_type) == ((((16384 as i32)) as u32))) {
        cam_ife_csid_ver1_init_tpg_hw(csid_hw);
    }
    val = (((((((((((*(csi2_reg)).fatal_err_mask) | ((*(csi2_reg)).part_fatal_err_mask))) | (((*(csid_hw)).debug_info).rx_mask))) as u64)) | ((134217728 as u64)))) as u32);
    if (((*(csid_hw)).rx_cfg).epd_supported) != 0 {
        { let __old = val; let __nv = (__old & ((((!((2048 as u64)))) as u32))); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    cam_ife_csid_ver1_rx_capture_config(csid_hw);
    return rc;
}

// source line 2162
unsafe extern "C" fn cam_ife_csid_ver1_init_config_rdi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver1_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_common_reg_info);
    let mut val: u32 = 0 as u32;
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_format: cam_ife_csid_path_format = { let mut __init: cam_ife_csid_path_format = core::mem::zeroed();
__init.decode_fmt = (0 as u32);
__init };
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (!(!((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_config_rdi_path\0".as_ptr()) as *const u8), (2183 as i32), ((b"CSID:%d RDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cmn_reg = (((*(csid_reg)).cmn_reg) as *const cam_ife_csid_ver1_common_reg_info);
    path_reg = (((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    rc = cam_ife_csid_get_format_rdi((*(path_cfg)).in_format, (*(path_cfg)).out_format, (((&raw mut (path_format))) as *mut cam_ife_csid_path_format), ((*(path_reg)).mipi_pack_supported) != 0, ((0 as i32)) != 0);
    if (rc) != 0 {
        return rc;
    }
    val = ((((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) << (((*(cmn_reg)).vc_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt) << (((*(cmn_reg)).dt_shift_val) as u32))))) | ((((*(path_cfg)).cid) << (((*(cmn_reg)).dt_id_shift_val) as u32))))) | ((((path_format).decode_fmt) << (((*(cmn_reg)).decode_format_shift_val) as u32))));
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).format_measure_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_h_en_shift_val) as u32))) | ((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    if ((*(cmn_reg)).drop_supported) != 0 {
        { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_v_en_shift_val) as u32))) | ((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_h_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    }
    if ((*(path_reg)).mipi_pack_supported) != 0 {
        { let __old = val; let __nv = (__old | ((((path_format).packing_fmt) << (((*(path_reg)).packing_fmt_shift_val) as u32)))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((path_format).plain_fmt) << (((*(path_reg)).plain_fmt_shift_val) as u32)))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        val = ((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc) << (((*(cmn_reg)).multi_vcdt_vc1_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt1_shift_val) as u32))))) | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_en_shift_val) as u32))) as u32)));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = (0 as u32);
    { let __old = val; let __nv = (__old | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    if (*(path_cfg)).crop_enable {
        val = (((((((*(path_cfg)).end_pixel) & ((*(cmn_reg)).crop_pix_start_mask))) << (((*(cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_pixel) & ((*(cmn_reg)).crop_pix_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).hcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_rdi_path\0".as_ptr()) as *const u8), (2264 as i32), ((b"CSID:%d Horizontal crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
        val = (((((((*(path_cfg)).end_line) & ((*(cmn_reg)).crop_line_start_mask))) << (((*((*(csid_reg)).cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_line) & ((*(cmn_reg)).crop_line_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).vcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_rdi_path\0".as_ptr()) as *const u8), (2271 as i32), ((b"CSID:%d Vertical Crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    }
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_period_addr) as isize) as *mut core::ffi::c_void));
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        val = (((*(path_reg)).overflow_ctrl_en) | ((*(path_reg)).overflow_ctrl_mode_val));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_rdi_path\0".as_ptr()) as *const u8), (2309 as i32), ((b"%s cfg0 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    (*(res)).res_state = (((3 as i32)) as u32);
    return rc;
}

// source line 2315
unsafe extern "C" fn cam_ife_csid_ver1_init_config_udi_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver1_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_common_reg_info);
    let mut val: u32 = 0 as u32;
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_format: cam_ife_csid_path_format = { let mut __init: cam_ife_csid_path_format = core::mem::zeroed();
__init.decode_fmt = (0 as u32);
__init };
    let mut id: u32 = 0 as u32;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((((*(res)).res_id) < ((((7 as i32)) as u32)))) || ((((*(res)).res_id) > ((((9 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_udi_path\0".as_ptr()) as *const u8), (2338 as i32), ((b"CSID:%d Invalid res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    id = (((*(res)).res_id).wrapping_sub((((7 as i32)) as u32)));
    if (!(!((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_config_udi_path\0".as_ptr()) as *const u8), (2345 as i32), ((b"CSID:%d UDI:%d is not supported on HW\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cmn_reg = (((*(csid_reg)).cmn_reg) as *const cam_ife_csid_ver1_common_reg_info);
    path_reg = (((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    rc = cam_ife_csid_get_format_rdi((*(path_cfg)).in_format, (*(path_cfg)).out_format, (((&raw mut (path_format))) as *mut cam_ife_csid_path_format), ((*(path_reg)).mipi_pack_supported) != 0, ((0 as i32)) != 0);
    if (rc) != 0 {
        return rc;
    }
    val = ((((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) << (((*(cmn_reg)).vc_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt) << (((*(cmn_reg)).dt_shift_val) as u32))))) | ((((*(path_cfg)).cid) << (((*(cmn_reg)).dt_id_shift_val) as u32))))) | ((((path_format).decode_fmt) << (((*(cmn_reg)).decode_format_shift_val) as u32))));
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).format_measure_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_h_en_shift_val) as u32))) | ((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    if ((*(cmn_reg)).drop_supported) != 0 {
        { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_v_en_shift_val) as u32))) | ((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_h_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    }
    if ((*(path_reg)).mipi_pack_supported) != 0 {
        { let __old = val; let __nv = (__old | ((((path_format).packing_fmt) << (((*(path_reg)).packing_fmt_shift_val) as u32)))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((path_format).plain_fmt) << (((*(path_reg)).plain_fmt_shift_val) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    val = (0 as u32);
    { let __old = val; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))) as u32)) | ((((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32)))))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    if (*(path_cfg)).crop_enable {
        val = (((((((*(path_cfg)).end_pixel) & ((*(cmn_reg)).crop_pix_start_mask))) << (((*(cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_pixel) & ((*(cmn_reg)).crop_pix_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).hcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_udi_path\0".as_ptr()) as *const u8), (2414 as i32), ((b"CSID:%d Horizontal crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
        val = (((((((*(path_cfg)).end_line) & ((*(cmn_reg)).crop_line_start_mask))) << (((*((*(csid_reg)).cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_line) & ((*(cmn_reg)).crop_line_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).vcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_udi_path\0".as_ptr()) as *const u8), (2421 as i32), ((b"CSID:%d Vertical Crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    }
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_period_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_udi_path\0".as_ptr()) as *const u8), (2444 as i32), ((b"%s cfg0 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        val = (((*(path_reg)).overflow_ctrl_en) | ((*(path_reg)).overflow_ctrl_mode_val));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    (*(res)).res_state = (((3 as i32)) as u32);
    return rc;
}

// source line 2465
unsafe extern "C" fn cam_ife_csid_ver1_init_config_pxl_path(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut cmn_reg: *const cam_ife_csid_ver1_common_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_common_reg_info);
    let mut val: u32 = (0 as u32);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut cid_data: *mut cam_ife_csid_cid_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_cid_data);
    let mut mem_base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut path_format: cam_ife_csid_path_format = { let mut __init: cam_ife_csid_path_format = core::mem::zeroed();
__init.decode_fmt = (0 as u32);
__init };
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (((*(res)).res_id) == ((((5 as i32)) as u32))) {
        path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
    } else {
        if (((*(res)).res_id) == ((((6 as i32)) as u32))) {
            path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
        }
    }
    if (!(!(path_reg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cmn_reg = (((*(csid_reg)).cmn_reg) as *const cam_ife_csid_ver1_common_reg_info);
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    cid_data = (((((((&raw mut (*(csid_hw)).cid_data)) as *mut cam_ife_csid_cid_data)).wrapping_offset(((*(path_cfg)).cid) as isize))) as *mut cam_ife_csid_cid_data);
    mem_base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    rc = cam_ife_csid_get_format_ipp_ppp((*(path_cfg)).in_format, (((&raw mut (path_format))) as *mut cam_ife_csid_path_format));
    val = ((((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).vc) << (((*(cmn_reg)).vc_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((0 as i32)) as isize))).dt) << (((*(cmn_reg)).dt_shift_val) as u32))))) | ((((*(path_cfg)).cid) << (((*(cmn_reg)).dt_id_shift_val) as u32))))) | ((((path_format).decode_fmt) << (((*(cmn_reg)).decode_format_shift_val) as u32))));
    if (((((!((((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((256 as u64)))) != 0))) && (((*(cmn_reg)).early_eof_supported) != 0))) && (((((*(path_cfg)).crop_enable) as i32)) != 0)) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).early_eof_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    if ((*(cmn_reg)).drop_supported) != 0 {
        { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_v_en_shift_val) as u32))) | ((((((*(path_cfg)).drop_enable) as i32)) << (((*(path_reg)).drop_h_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    }
    { let __old = val; let __nv = (__old | ((((((((1 as i32)) << (((*(path_reg)).pix_store_en_shift_val) as u32))) | ((((1 as i32)) << (((*(path_reg)).timestamp_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_h_en_shift_val) as u32))) | ((((((*(path_cfg)).crop_enable) as i32)) << (((*(path_reg)).crop_v_en_shift_val) as u32))))) as u32))); val = __nv; __nv };
    if ((((((((*(path_reg)).binning_supported) as u64)) & ((1 as u64)))) != 0) && (((*(path_cfg)).horizontal_bin) != 0)) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).bin_h_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    if ((((((((*(path_reg)).binning_supported) as u64)) & ((4 as u64)))) != 0) && (((*(path_cfg)).vertical_bin) != 0)) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).bin_v_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    if ((((((((*(path_reg)).binning_supported) as u64)) & ((2 as u64)))) != 0) && (((*(path_cfg)).qcfa_bin) != 0)) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).bin_qcfa_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    if ((((((((*(path_cfg)).qcfa_bin) != 0) || (((*(path_cfg)).vertical_bin) != 0))) || (((*(path_cfg)).horizontal_bin) != 0))) && (((*(path_reg)).binning_supported) != 0)) {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).bin_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(path_reg)).format_measure_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_pxl_path\0".as_ptr()) as *const u8), (2560 as i32), ((b"CSID[%u] cfg0_addr val %x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    if ((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).valid {
        val = ((((((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).vc) << (((*(cmn_reg)).multi_vcdt_vc1_shift_val) as u32))) | (((((*((((&raw mut (*(cid_data)).vc_dt)) as *mut cam_ife_csid_vc_dt)).wrapping_offset(((1 as i32)) as isize))).dt) << (((*(cmn_reg)).multi_vcdt_dt1_shift_val) as u32))))) | ((((((1 as i32)) << (((*(cmn_reg)).multi_vcdt_en_shift_val) as u32))) as u32)));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).multi_vcdt_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = (((*(cmn_reg)).timestamp_strobe_val) << (((*(cmn_reg)).timestamp_stb_sel_shift_val) as u32));
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    if (*(path_cfg)).crop_enable {
        val = (((((((*(path_cfg)).end_pixel) & ((*(cmn_reg)).crop_pix_start_mask))) << (((*(cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_pixel) & ((*(cmn_reg)).crop_pix_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).hcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_pxl_path\0".as_ptr()) as *const u8), (2589 as i32), ((b"CSID:%d Horizontal crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
        val = (((((((*(path_cfg)).end_line) & ((*(cmn_reg)).crop_line_start_mask))) << (((*((*(csid_reg)).cmn_reg)).crop_shift_val) as u32))) | ((((*(path_cfg)).start_line) & ((*(cmn_reg)).crop_line_end_mask))));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).vcrop_addr) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_pxl_path\0".as_ptr()) as *const u8), (2596 as i32), ((b"CSID:%d Vertical Crop config val: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
    }
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).frm_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_subsample_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).pix_drop_period_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_pattern_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((1 as i32)) as u32), (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).line_drop_period_addr) as isize) as *mut core::ffi::c_void));
    if ((*(path_reg)).overflow_ctrl_en) != 0 {
        val = (((*(path_reg)).overflow_ctrl_en) | ((*(path_reg)).overflow_ctrl_mode_val));
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).err_recovery_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
        val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
        { let __old = val; let __nv = (__old | ((*((*(csid_reg)).cmn_reg)).measure_en_hbi_vbi_cnt_mask)); val = __nv; __nv };
        cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg0_addr) as isize) as *mut core::ffi::c_void));
    }
    val = cam_io_r_mb((((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old | ((((((1 as i32)) << (((*(cmn_reg)).path_en_shift_val) as u32))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((mem_base) as *mut u8).wrapping_offset(((*(path_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_config_pxl_path\0".as_ptr()) as *const u8), (2631 as i32), ((b"%s cfg0 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(res)).res_name)) as *mut u8), val);
 };
}
 };
    (*(res)).res_state = (((3 as i32)) as u32);
    return rc;
}

// source line 2638
unsafe extern "C" fn cam_ife_csid_ver1_enable_hw(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut clk_lvl: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    '__lbl_err: {
        '__lbl_disable_soc: {
            rc = (0 as i32);
            csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
            soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
            mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
            if (((*((*(csid_hw)).hw_info)).open_count) == ((!((0 as u32))))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2655 as i32), ((b"CSID:%d Open count reached max\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
            { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((*((*(csid_hw)).hw_info)).open_count) > ((((1 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2664 as i32), ((b"CSID hw has already been enabled\0".as_ptr()) as *const u8));
 };
}
 };
                mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
                return rc;
            }
            mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
            rc = cam_soc_util_get_clk_level(soc_info, (((*(csid_hw)).clk_rate) as i64), (*(soc_info)).src_clk_idx, (((((&raw mut (clk_lvl))) as *mut u32)) as *mut i32));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2676 as i32), ((b"CSID[%d] clk lvl %u received clk_rate %u applied clk_rate %lu rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, clk_lvl, (*(csid_hw)).clk_rate, ((*(soc_info)).applied_src_clk_rates).sw_client, rc);
 };
}
 };
            rc = cam_ife_csid_enable_soc_resources(soc_info, clk_lvl);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2682 as i32), ((b"CSID:%d Enable SOC failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_err;
            }
            (*((*(csid_hw)).hw_info)).hw_state = (((1 as i32)) as u32);
            rc = cam_ife_csid_ver1_global_reset(csid_hw);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2690 as i32), ((b"CSID[%d] global reset failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_disable_soc;
            }
            cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((*((*(csid_reg)).csi2_reg)).irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
            if ((*((*(csid_reg)).cmn_reg)).num_pix) != 0 {
                cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ipp_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
            }
            if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
                cam_io_w_mb((*((*(csid_reg)).cmn_reg)).ppp_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
            }
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_1; }
                    cam_io_w_mb((*((*(csid_reg)).cmn_reg)).rdi_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_clear_addr) as isize) as *mut core::ffi::c_void));
                }
            }
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*((*(csid_reg)).cmn_reg)).num_udis))) { break '__kf_loop_2; }
                    cam_io_w_mb((*((*(csid_reg)).cmn_reg)).udi_irq_mask_all, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_clear_addr) as isize) as *mut core::ffi::c_void));
                }
            }
            cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).hw_version_addr) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_enable_hw\0".as_ptr()) as *const u8), (2731 as i32), ((b"CSID:%d Enabled CSID HW version: 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
}
 };
            memset((((((&raw mut (*(csid_hw)).timestamp)) as *mut cam_ife_csid_timestamp)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            ((*(csid_hw)).flags).fatal_err_detected = ((0 as i32)) != 0;
            ((*(csid_hw)).flags).device_enabled = ((1 as i32)) != 0;
            spin_unlock_irqrestore((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock), flags);
            return rc;
        } // label: disable_soc
        cam_ife_csid_disable_soc_resources(soc_info);
        (*((*(csid_hw)).hw_info)).hw_state = (0 as u32);
    } // label: err
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_init_hw(mut hw_priv: *mut core::ffi::c_void, mut init_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
        rc = (0 as i32);
        if (((((!(!(hw_priv).is_null()))) || ((!(!(init_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2760 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
        rc = cam_ife_csid_ver1_enable_hw(csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2771 as i32), ((b"CSID:%d Enable hw fail\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
            return rc;
        }
        mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        res = ((init_args) as *mut cam_isp_resource_node);
        if (((((*(res)).res_type) == ((((3 as i32)) as u32)))) && ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2781 as i32), ((b"CSID:%d Invalid res tpe:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((((*(res)).res_type) == ((((3 as i32)) as u32)))) && ((((*(res)).res_state) != ((((2 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2791 as i32), ((b"CSID:%d res type:%d res_id:%dInvalid state %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (*(res)).res_state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2797 as i32), ((b"CSID:%d res type :%d res_id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
        res = ((init_args) as *mut cam_isp_resource_node);
        match (((*(res)).res_id) as i128) {
            5 | 6 => '__kf_sw_1: {
                rc = cam_ife_csid_ver1_init_config_pxl_path(csid_hw, res);
                break '__kf_sw_1;
            },
            0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
                rc = cam_ife_csid_ver1_init_config_rdi_path(csid_hw, res);
                break '__kf_sw_1;
            },
            7 | 8 | 9 => '__kf_sw_1: {
                rc = cam_ife_csid_ver1_init_config_udi_path(csid_hw, res);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2822 as i32), ((b"CSID:%d Invalid Res id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2829 as i32), ((b"CSID:%d res_id:%d path init configuration failed with rc: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, rc);
 };
            break '__lbl_end;
        }
        rc = cam_ife_csid_ver1_hw_reset(csid_hw);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_init_hw\0".as_ptr()) as *const u8), (2837 as i32), ((b"CSID:%d Failed in HW reset\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        }
        mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        return (0 as i32);
    } // label: end
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2847
unsafe extern "C" fn cam_ife_csid_ver1_disable_csi2(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    if (!(((*(csid_hw)).flags).rx_enabled)) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_disable_csi2\0".as_ptr()) as *const u8), (2859 as i32), ((b"CSID:%d Rx already disabled\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).cfg0_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).csi2_reg)).cfg1_addr) as isize) as *mut core::ffi::c_void));
    ((*(csid_hw)).flags).rx_enabled = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_disable_csi2\0".as_ptr()) as *const u8), (2875 as i32), ((b"CSID:%d Disable csi2 rx\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
    return (0 as i32);
}

// source line 2880
unsafe extern "C" fn cam_ife_csid_ver1_disable_hw(mut csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    mutex_lock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    if (!(((*((*(csid_hw)).hw_info)).open_count) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_disable_hw\0".as_ptr()) as *const u8), (2891 as i32), ((b"Unbalanced disable_hw\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        return rc;
    }
    { let __lp = ((&raw mut (*((*(csid_hw)).hw_info)).open_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((*((*(csid_hw)).hw_info)).open_count) != 0 {
        mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
        return rc;
    }
    mutex_unlock((((&raw mut (*((*(csid_hw)).hw_info)).hw_mutex)) as *mut mutex));
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    cam_ife_csid_ver1_disable_csi2(csid_hw);
    cam_ife_csid_ver1_global_reset(csid_hw);
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_mask_addr) as isize) as *mut core::ffi::c_void));
    rc = cam_ife_csid_disable_soc_resources(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_disable_hw\0".as_ptr()) as *const u8), (2918 as i32), ((b"CSID:%d Disable CSID SOC failed\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(csid_hw)).flags).device_enabled = ((0 as i32)) != 0;
    spin_unlock_irqrestore((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock), flags);
    (*((*(csid_hw)).hw_info)).hw_state = (0 as u32);
    ((*(csid_hw)).counters).error_irq_count = (0 as u32);
    return rc;
}

// source line 2929
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_deinit_hw(mut hw_priv: *mut core::ffi::c_void, mut deinit_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = (0 as i32);
    if (((((!(!(hw_priv).is_null()))) || ((!(!(deinit_args).is_null()))))) || (((((arg_size) as u64)) != ((152u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_hw\0".as_ptr()) as *const u8), (2939 as i32), ((b"CSID:Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    res = ((deinit_args) as *mut cam_isp_resource_node);
    if (((*(res)).res_type) != ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_hw\0".as_ptr()) as *const u8), (2950 as i32), ((b"CSID:%d Invalid Res type %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_state) == ((((2 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_deinit_hw\0".as_ptr()) as *const u8), (2957 as i32), ((b"CSID:%d Res:%d already in De-init state\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(res)).res_id) as i128) {
        5 | 6 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_deinit_pxl_path(csid_hw, res);
            break '__kf_sw_1;
        },
        0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_deinit_rdi_path(csid_hw, res);
            break '__kf_sw_1;
        },
        7 | 8 | 9 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_deinit_udi_path(csid_hw, res);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_deinit_hw\0".as_ptr()) as *const u8), (2980 as i32), ((b"CSID:%d Invalid res type%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
            break '__kf_sw_1;
        },
    }
    cam_ife_csid_ver1_disable_hw(csid_hw);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_deinit_hw\0".as_ptr()) as *const u8), (2987 as i32), ((b"De-Init CSID %d Path: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
    return rc;
}

// source line 2992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_start(mut hw_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut start_args: *mut cam_csid_hw_start_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_start_args);
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    '__lbl_end: {
        csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
        rc = (0 as i32);
        i = (0 as u32);
        hw_info = ((hw_priv) as *mut cam_hw_info);
        csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
        start_args = ((args) as *mut cam_csid_hw_start_args);
        ((*(csid_hw)).flags).sof_irq_triggered = ((0 as i32)) != 0;
        ((*(csid_hw)).counters).irq_debug_cnt = (0 as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_start\0".as_ptr()) as *const u8), (3010 as i32), ((b"CSID:%d num_res %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(start_args)).num_res);
 };
}
 };
        cam_ife_csid_ver1_enable_csi2(csid_hw);
        if (((*(csid_hw)).res_type) == ((((16384 as i32)) as u32))) {
            cam_ife_csid_ver1_tpg_start(csid_hw);
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(start_args)).num_res))) { break '__kf_loop_1; }
                res = (*((*(start_args)).node_res).wrapping_offset((i) as isize));
                if (((!(!(res).is_null()))) || ((((*(res)).res_type) != ((((3 as i32)) as u32))))) {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start\0".as_ptr()) as *const u8), (3022 as i32), ((b"CSID:%d: res: %p, res type: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, res, (if !(res).is_null() { (*(res)).res_type } else { ((((1 as i32)).wrapping_neg()) as u32) }));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_start\0".as_ptr()) as *const u8), (3028 as i32), ((b"CSID:%d res_type :%d res: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
                match (((*(res)).res_id) as i128) {
                    5 | 6 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver1_start_pix_path(csid_hw, res);
                        break '__kf_sw_2;
                    },
                    0 | 1 | 2 | 3 | 4 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver1_start_rdi_path(csid_hw, res);
                        break '__kf_sw_2;
                    },
                    7 | 8 | 9 => '__kf_sw_2: {
                        rc = cam_ife_csid_ver1_start_udi_path(csid_hw, res);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start\0".as_ptr()) as *const u8), (3049 as i32), ((b"CSID:%d Invalid res type%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    },
                }
            }
        }
        if (((rc) != 0) && (!(res).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_start\0".as_ptr()) as *const u8), (3058 as i32), ((b"CSID:%d start fail res type:%d res id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
        }
        if (!((rc) != 0)) {
            ((*(csid_hw)).flags).reset_awaited = ((0 as i32)) != 0;
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 3065
unsafe extern "C" fn cam_ife_csid_poll_stop_status(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res_mask: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut id: i32 = 0 as i32;
    let mut status_addr: u32 = (0 as u32);
    let mut val: u32 = (0 as u32);
    let mut res_id: u32 = (0 as u32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    csid_reg = (((((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info)) as *const cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = res_id; let __nv = (__old).wrapping_add(1); res_id = __nv; __old }; { let __old = res_mask; let __nv = (__old >> (((1 as i32)) as u32)); res_mask = __nv; __nv } }; }
            if !(((res_id) < ((((12 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((res_mask) & ((((1 as i32)) as u32)))) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            val = (0 as u32);
            if ((res_id) == ((((5 as i32)) as u32))) {
                status_addr = (*((*(csid_reg)).ipp_reg)).status_addr;
            } else {
                if ((res_id) == ((((6 as i32)) as u32))) {
                    status_addr = (*((*(csid_reg)).ppp_reg)).status_addr;
                } else {
                    if ((((((((((res_id) == ((0 as u32)))) || (((res_id) == ((((1 as i32)) as u32)))))) || (((res_id) == ((((2 as i32)) as u32)))))) || (((res_id) == ((((3 as i32)) as u32)))))) || (((res_id) == ((((4 as i32)) as u32))))) {
                        status_addr = (*((*((((&raw const (*(csid_reg)).rdi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((res_id) as isize)))).status_addr;
                    } else {
                        if ((((((res_id) == ((((7 as i32)) as u32)))) || (((res_id) == ((((8 as i32)) as u32)))))) || (((res_id) == ((((9 as i32)) as u32))))) {
                            id = ((((res_id).wrapping_sub((((7 as i32)) as u32)))) as i32);
                            status_addr = (*((*((((&raw const (*(csid_reg)).udi_reg)) as *const *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize)))).status_addr;
                        } else {
                            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_poll_stop_status\0".as_ptr()) as *const u8), (3103 as i32), ((b"Invalid res_id: %u\0".as_ptr()) as *const u8), res_id);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__kf_loop_1;
                        }
                    }
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_poll_stop_status\0".as_ptr()) as *const u8), (3109 as i32), ((b"start polling CSID:%d res_id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, res_id);
 };
}
 };
            rc = cam_common_read_poll_timeout((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((status_addr) as isize) as *mut core::ffi::c_void), (((1000 as i32)) as u64), (((100000 as i32)) as u64), (((1 as i32)) as u32), (((1 as i32)) as u32), (((&raw mut (val))) as *mut u32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_poll_stop_status\0".as_ptr()) as *const u8), (3120 as i32), ((b"CSID:%d res:%d halt failed rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, res_id, rc);
 };
                rc = ((110 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_poll_stop_status\0".as_ptr()) as *const u8), (3126 as i32), ((b"End polling CSID:%d res_id:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, res_id);
 };
}
 };
        }
    }
    return rc;
}

// source line 3132
unsafe extern "C" fn cam_ife_csid_change_pxl_halt_mode(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut csid_halt: *mut cam_ife_csid_hw_halt_args) -> i32 {
    let mut val: u32 = (0 as u32);
    let mut csid_reg: *const cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut res: *mut cam_isp_resource_node = (*(csid_halt)).node_res;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *const cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((*(res)).res_id) != ((((5 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_change_pxl_halt_mode\0".as_ptr()) as *const u8), (3148 as i32), ((b"CSID:%d Invalid res id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(res)).res_state) != ((((4 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_change_pxl_halt_mode\0".as_ptr()) as *const u8), (3154 as i32), ((b"CSID:%d Res:%d in invalid state:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_io_w_mb((0 as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
    val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old & ((((!((12 as i32)))) as u32))); val = __nv; __nv };
    { let __old = val; let __nv = (__old | ((((*(csid_halt)).halt_mode) << (((2 as i32)) as u32)))); val = __nv; __nv };
    cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_change_pxl_halt_mode\0".as_ptr()) as *const u8), (3170 as i32), ((b"CSID:%d IPP path Res halt mode:%d configured:%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_halt)).halt_mode, val);
 };
}
 };
    return (0 as i32);
}

// source line 3175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_halt(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut halt_args: *mut core::ffi::c_void) -> i32 {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut csid_halt: *mut cam_ife_csid_hw_halt_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_hw_halt_args);
    let mut rc: i32 = (0 as i32);
    if (((!(!(csid_hw).is_null()))) || ((!(!(halt_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_halt\0".as_ptr()) as *const u8), (3183 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_halt = ((halt_args) as *mut cam_ife_csid_hw_halt_args);
    res = (*(csid_halt)).node_res;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_halt\0".as_ptr()) as *const u8), (3193 as i32), ((b"CSID:%d res_type %d res_id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
    if (((*(res)).res_type) != ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_halt\0".as_ptr()) as *const u8), (3198 as i32), ((b"CSID:%d Invalid res type %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(res)).res_id) as i128) {
        5 => '__kf_sw_1: {
            rc = cam_ife_csid_change_pxl_halt_mode(csid_hw, csid_halt);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_halt\0".as_ptr()) as *const u8), (3209 as i32), ((b"CSID:%d res_id %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
}
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 3216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_stop(mut hw_priv: *mut core::ffi::c_void, mut stop_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut rc: i32 = (0 as i32);
    let mut i: u32 = 0 as u32;
    let mut csid_stop: *mut cam_csid_hw_stop_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_hw_stop_args);
    let mut res_mask: u32 = (0 as u32);
    if (((((!(!(hw_priv).is_null()))) || ((!(!(stop_args).is_null()))))) || (((((arg_size) as u64)) != ((24u64))))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop\0".as_ptr()) as *const u8), (3229 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_stop = ((stop_args) as *mut cam_csid_hw_stop_args);
    if (!(((*(csid_stop)).num_res) != 0)) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop\0".as_ptr()) as *const u8), (3236 as i32), ((b"CSID: Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_stop\0".as_ptr()) as *const u8), (3244 as i32), ((b"CSID:%d num_res %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_stop)).num_res);
 };
}
 };
    cam_ife_csid_ver1_tpg_stop(csid_hw);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(csid_stop)).num_res))) { break '__kf_loop_1; }
            res = (*((*(csid_stop)).node_res).wrapping_offset((i) as isize));
            { let __old = res_mask; let __nv = (__old | ((((((1 as i32)) << (((*(res)).res_id) as u32))) as u32))); res_mask = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_stop\0".as_ptr()) as *const u8), (3253 as i32), ((b"CSID:%d res_type %d Resource[id:%d name:%s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
            match (((*(res)).res_id) as i128) {
                5 | 6 => '__kf_sw_2: {
                    rc = cam_ife_csid_ver1_stop_pxl_path(csid_hw, res, (*(csid_stop)).stop_cmd);
                    break '__kf_sw_2;
                },
                0 | 1 | 2 | 3 | 4 => '__kf_sw_2: {
                    rc = cam_ife_csid_ver1_stop_rdi_path(csid_hw, res, (*(csid_stop)).stop_cmd);
                    break '__kf_sw_2;
                },
                7 | 8 | 9 => '__kf_sw_2: {
                    rc = cam_ife_csid_ver1_stop_udi_path(csid_hw, res, (*(csid_stop)).stop_cmd);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_stop\0".as_ptr()) as *const u8), (3277 as i32), ((b"Invalid res_id: %u\0".as_ptr()) as *const u8), (*(res)).res_id);
 };
                    break '__kf_sw_2;
                },
            }
        }
    }
    if (res_mask) != 0 {
        rc = cam_ife_csid_poll_stop_status(csid_hw, res_mask);
    }
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(csid_stop)).num_res))) { break '__kf_loop_3; }
            res = (*((*(csid_stop)).node_res).wrapping_offset((i) as isize));
            (*(res)).res_state = (((3 as i32)) as u32);
        }
    }
    ((*(csid_hw)).counters).error_irq_count = (0 as u32);
    return rc;
}

// source line 3295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_read(mut hw_priv: *mut core::ffi::c_void, mut read_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_read\0".as_ptr()) as *const u8), (3298 as i32), ((b"CSID: un supported\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 3303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_write(mut hw_priv: *mut core::ffi::c_void, mut write_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_write\0".as_ptr()) as *const u8), (3306 as i32), ((b"CSID: un supported\0".as_ptr()) as *const u8));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 3310
unsafe extern "C" fn cam_ife_csid_ver1_sof_irq_debug(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut sof_irq_enable: bool = ((0 as i32)) != 0;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut data_idx: u32 = 0 as u32;
    if (((*(((cmd_args) as *mut u32)))) == ((((1 as i32)) as u32))) {
        sof_irq_enable = ((1 as i32)) != 0;
    }
    if (((*((*(csid_hw)).hw_info)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_sof_irq_debug\0".as_ptr()) as *const u8), (3328 as i32), ((b"CSID powered down unable to %s sof irq\0".as_ptr()) as *const u8), (if (((sof_irq_enable) as i32)) != 0 { ((b"enable\0".as_ptr()) as *mut u8) } else { ((b"disable\0".as_ptr()) as *mut u8) }));
 };
        return (0 as i32);
    }
    data_idx = ((*(csid_hw)).rx_cfg).phy_sel;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_pix))) { break '__kf_loop_1; }
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
            if sof_irq_enable {
                { let __old = val; let __nv = (__old | ((((4096 as u64)) as u32))); val = __nv; __nv };
            } else {
                { let __old = val; let __nv = (__old & ((((!((4096 as u64)))) as u32))); val = __nv; __nv };
            }
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).ipp_reg)).irq_mask_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_2; }
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_mask_addr) as isize) as *mut core::ffi::c_void));
            if sof_irq_enable {
                { let __old = val; let __nv = (__old | ((((4096 as u64)) as u32))); val = __nv; __nv };
            } else {
                { let __old = val; let __nv = (__old & ((((!((4096 as u64)))) as u32))); val = __nv; __nv };
            }
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_mask_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_udis))) { break '__kf_loop_3; }
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_mask_addr) as isize) as *mut core::ffi::c_void));
            if sof_irq_enable {
                { let __old = val; let __nv = (__old | ((((4096 as u64)) as u32))); val = __nv; __nv };
            } else {
                { let __old = val; let __nv = (__old & ((((!((4096 as u64)))) as u32))); val = __nv; __nv };
            }
            cam_io_w_mb(val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((i) as isize)))).irq_mask_addr) as isize) as *mut core::ffi::c_void));
        }
    }
    if sof_irq_enable {
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as u64)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).debug_val)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as u32))); *__lp = __nv; __nv };
        ((*(csid_hw)).flags).sof_irq_triggered = ((1 as i32)) != 0;
    } else {
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).path_mask)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4096 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut ((*(csid_hw)).debug_info).debug_val)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as u64)))) as u32))); *__lp = __nv; __nv };
        ((*(csid_hw)).flags).sof_irq_triggered = ((0 as i32)) != 0;
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_sof_irq_debug\0".as_ptr()) as *const u8), (3392 as i32), ((b"SOF freeze: CSID SOF irq %s\0".as_ptr()) as *const u8), (if (((sof_irq_enable) as i32)) != 0 { ((b"enabled\0".as_ptr()) as *mut u8) } else { ((b"disabled\0".as_ptr()) as *mut u8) }));
 };
    count_mipi_error((*(csid_hw)).res_type);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_sof_irq_debug\0".as_ptr()) as *const u8), (3396 as i32), ((b"Notify CSIPHY: %d\0".as_ptr()) as *const u8), ((*(csid_hw)).rx_cfg).phy_sel);
 };
    cam_subdev_notify_message((((65544 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (data_idx))) as *mut u32)) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 3405
unsafe extern "C" fn cam_ife_csid_ver1_print_hbi_vbi(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut res: *mut cam_isp_resource_node) -> i32 {
    let mut path_reg: *mut cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut hbi: u32 = 0 as u32;
    let mut vbi: u32 = 0 as u32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((((*(res)).res_type) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8), (3422 as i32), ((b"CSID[%u] Invalid res_type:%d res [id: %d name: %s]\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8));
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8), (3429 as i32), ((b"CSID[%u] Invalid dev state :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(res)).res_id) as i128) {
        5 => '__kf_sw_1: {
            path_reg = (*(csid_reg)).ipp_reg;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            path_reg = (*(csid_reg)).ppp_reg;
            break '__kf_sw_1;
        },
        0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            path_reg = (*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8), (3449 as i32), ((b"CSID[%u] invalid res %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    if (!(!(path_reg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8), (3455 as i32), ((b"CSID[%u] invalid res: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    hbi = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure1_addr) as isize) as *mut core::ffi::c_void));
    vbi = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure2_addr) as isize) as *mut core::ffi::c_void));
    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_print_hbi_vbi\0".as_ptr()) as *const u8), (3466 as i32), ((b"CSID[%u] res[id: %d name: %s] hbi 0x%x vbi 0x%x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (((&raw mut (*(res)).res_name)) as *mut u8), hbi, vbi);
 };
 };
    return (0 as i32);
}

// source line 3471
unsafe extern "C" fn cam_ife_csid_ver1_get_time_stamp(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut time_lo: u64 = 0 as u64;
    let mut time_hi: u64 = 0 as u64;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut timestamp_args: *mut cam_csid_get_time_stamp_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csid_get_time_stamp_args);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut curr_0_sof_addr: u32 = 0 as u32;
    let mut curr_1_sof_addr: u32 = 0 as u32;
    timestamp_args = ((cmd_args) as *mut cam_csid_get_time_stamp_args);
    res = (*(timestamp_args)).node_res;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((((*(res)).res_type) != ((((3 as i32)) as u32)))) || ((((*(res)).res_id) >= ((((12 as i32)) as u32))))) {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_get_time_stamp\0".as_ptr()) as *const u8), (3492 as i32), ((b"CSID:%d Invalid res_type:%d res id%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_type, (*(res)).res_id);
 };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(csid_hw)).hw_info)).hw_state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_get_time_stamp\0".as_ptr()) as *const u8), (3499 as i32), ((b"CSID:%d Invalid dev state :%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((*(csid_hw)).hw_info)).hw_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((*(res)).res_id) as i128) {
        5 => '__kf_sw_1: {
            curr_0_sof_addr = (*((*(csid_reg)).ipp_reg)).timestamp_curr0_sof_addr;
            curr_1_sof_addr = (*((*(csid_reg)).ipp_reg)).timestamp_curr1_sof_addr;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            curr_0_sof_addr = (*((*(csid_reg)).ppp_reg)).timestamp_curr0_sof_addr;
            curr_1_sof_addr = (*((*(csid_reg)).ppp_reg)).timestamp_curr1_sof_addr;
            break '__kf_sw_1;
        },
        0 | 1 | 2 | 3 | 4 => '__kf_sw_1: {
            curr_0_sof_addr = (*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).timestamp_curr0_sof_addr;
            curr_1_sof_addr = (*((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize)))).timestamp_curr1_sof_addr;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_get_time_stamp\0".as_ptr()) as *const u8), (3526 as i32), ((b"CSID:%d invalid res %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    time_hi = ((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((curr_1_sof_addr) as isize) as *mut core::ffi::c_void))) as u64);
    time_lo = ((cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((curr_0_sof_addr) as isize) as *mut core::ffi::c_void))) as u64);
    (*(timestamp_args)).time_stamp_val = ((((time_hi) << (((32 as i32)) as u32))) | (time_lo));
    (*(timestamp_args)).time_stamp_val = mul_u64_u32_div((*(timestamp_args)).time_stamp_val, (((10000 as i32)) as u32), (((192 as i32)) as u32));
    if ((qtime_to_boottime) == ((0 as i64))) {
        ktime_get_boottime_ts64((((&raw mut (ts))) as *mut timespec64));
        qtime_to_boottime = (((((((((((ts).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((ts).tv_nsec))) as u64)).wrapping_sub((((((*(timestamp_args)).time_stamp_val) as i64)) as u64)))) as i64);
    }
    (*(timestamp_args)).boot_timestamp = (((*(timestamp_args)).time_stamp_val).wrapping_add(((qtime_to_boottime) as u64)));
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_get_time_stamp\0".as_ptr()) as *const u8), (3551 as i32), ((b"timestamp:%lld\0".as_ptr()) as *const u8), (*(timestamp_args)).boot_timestamp);
 };
}
 };
    ((*(csid_hw)).timestamp).prev_sof_ts = (*(timestamp_args)).time_stamp_val;
    ((*(csid_hw)).timestamp).prev_boot_ts = (*(timestamp_args)).boot_timestamp;
    return (0 as i32);
}

// source line 3558
unsafe extern "C" fn cam_ife_csid_ver1_set_csid_clock(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut clk_update: *mut cam_ife_csid_clock_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_clock_update_args);
    if (!(!(csid_hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    clk_update = ((cmd_args) as *mut cam_ife_csid_clock_update_args);
    (*(csid_hw)).clk_rate = (*(clk_update)).clk_rate;
    return (0 as i32);
}

// source line 3575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_ver1_set_csid_qcfa(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut qcfa_update: *mut cam_ife_csid_qcfa_update_args = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_qcfa_update_args);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    if (((!(!(csid_hw).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_set_csid_qcfa\0".as_ptr()) as *const u8), (3585 as i32), ((b"Invalid param %pK %pK\0".as_ptr()) as *const u8), csid_hw, cmd_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    qcfa_update = ((cmd_args) as *mut cam_ife_csid_qcfa_update_args);
    res = (*(qcfa_update)).res;
    if (!(!(res).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_set_csid_qcfa\0".as_ptr()) as *const u8), (3595 as i32), ((b"CSID[%u] NULL res\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    if (!(!(path_cfg).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_set_csid_qcfa\0".as_ptr()) as *const u8), (3603 as i32), ((b"CSID[%u] Invalid res_id %u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(path_cfg)).qcfa_bin = (*(qcfa_update)).qcfa_binning;
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_set_csid_qcfa\0".as_ptr()) as *const u8), (3611 as i32), ((b"CSID %u QCFA binning %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(path_cfg)).qcfa_bin);
 };
}
 };
    return (0 as i32);
}

// source line 3616
unsafe extern "C" fn cam_ife_csid_ver1_dump_hw(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut dst: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut min_len: u32 = 0 as u32;
    let mut num_reg: u32 = 0 as u32;
    let mut remain_len: u64 = 0 as u64;
    let mut hdr: *mut cam_isp_hw_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_hw_dump_header);
    let mut dump_args: *mut cam_isp_hw_dump_args = ((cmd_args) as *mut cam_isp_hw_dump_args);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (!(!(dump_args).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_dump_hw\0".as_ptr()) as *const u8), (3631 as i32), ((b"Invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(dump_args)).cpu_addr) != 0))) || ((!(((*(dump_args)).buf_len) != 0)))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_dump_hw\0".as_ptr()) as *const u8), (3638 as i32), ((b"Invalid params %pK %zu\0".as_ptr()) as *const u8), (((*(dump_args)).cpu_addr) as *mut core::ffi::c_void), (*(dump_args)).buf_len);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((*(dump_args)).buf_len) <= ((*(dump_args)).offset)) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_dump_hw\0".as_ptr()) as *const u8), (3645 as i32), ((b"Dump offset overshoot offset %zu buf_len %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset, (*(dump_args)).buf_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    min_len = ((((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).size).wrapping_add((144u64)))).wrapping_add((4u64)))) as u32);
    remain_len = (((*(dump_args)).buf_len).wrapping_sub((*(dump_args)).offset));
    if ((remain_len) < (((min_len) as u64))) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_ife_csid_ver1_dump_hw\0".as_ptr()) as *const u8), (3654 as i32), ((b"Dump buffer exhaust remain %zu, min %u\0".as_ptr()) as *const u8), remain_len, min_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    dst = ((((*(dump_args)).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
    hdr = ((dst) as *mut cam_isp_hw_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"CSID_REG:\0".as_ptr()) as *const u8));
    addr = (((dst).wrapping_offset(((144u64)) as isize)) as *mut u32);
    start = addr;
    num_reg = (({ let __a: u64 = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).size; let __b: u64 = (((4 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    (*(hdr)).word_size = (((4u64)) as u32);
    (*(addr)) = (*(soc_info)).index;
    { let __old = addr; let __nv = (__old).wrapping_offset(1); addr = __nv; __old };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_reg))) { break '__kf_loop_1; }
            (*(addr).wrapping_offset(((0 as i32)) as isize)) = (((((*((*((((&raw mut (*(soc_info)).mem_block)) as *mut *mut resource)).wrapping_offset(((0 as i32)) as isize)))).start).wrapping_add(((((i).wrapping_mul((4 as i32)))) as u64)))) as u32);
            (*(addr).wrapping_offset(((1 as i32)) as isize)) = cam_io_r((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset((((i).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void));
            { let __old = addr; let __nv = __old.wrapping_offset(((2 as i32)) as isize); addr = __nv; __nv };
        }
    }
    (*(hdr)).size = (((((((*(hdr)).word_size) as i64)).wrapping_mul(((((((addr) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)))) as u64);
    { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_dump_hw\0".as_ptr()) as *const u8), (3676 as i32), ((b"offset %zu\0".as_ptr()) as *const u8), (*(dump_args)).offset);
 };
}
 };
    return (0 as i32);
}

// source line 3680
unsafe extern "C" fn cam_ife_csid_log_acquire_data(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    let mut rdi_reg: *mut cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_reg_info);
    let mut byte_cnt_ping: u32 = 0 as u32;
    let mut byte_cnt_pong: u32 = 0 as u32;
    res = ((cmd_args) as *mut cam_isp_resource_node);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    if (((*(res)).res_state) <= ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_log_acquire_data\0".as_ptr()) as *const u8), (3699 as i32), ((b"CSID:%d invalid res id:%d res type: %d state:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (*(res)).res_type, (*(res)).res_state);
 };
        return ((22 as i32)).wrapping_neg();
    }
    path_cfg = (((*(res)).res_priv) as *mut cam_ife_csid_ver1_path_cfg);
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_log_acquire_data\0".as_ptr()) as *const u8), (3711 as i32), ((b"CSID:%d res id:%d type:%d state:%d in f:%d out f:%d st pix:%d end pix:%d st line:%d end line:%d h bin:%d qcfa bin:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, (*(res)).res_type, (*(res)).res_type, (*(path_cfg)).in_format, (*(path_cfg)).out_format, (*(path_cfg)).start_pixel, (*(path_cfg)).end_pixel, (*(path_cfg)).start_line, (*(path_cfg)).end_line, (*(path_cfg)).horizontal_bin, (*(path_cfg)).qcfa_bin);
 };
    if (((((*(res)).res_id) >= ((0 as u32)))) && ((((*(res)).res_id) <= ((((3 as i32)) as u32))))) {
        rdi_reg = (*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset(((*(res)).res_id) as isize));
        byte_cnt_ping = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(rdi_reg)).byte_cntr_ping_addr) as isize) as *mut core::ffi::c_void));
        byte_cnt_pong = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(rdi_reg)).byte_cntr_pong_addr) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_log_acquire_data\0".as_ptr()) as *const u8), (3724 as i32), ((b"CSID:%d res id:%d byte cnt val ping:%d pong:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(res)).res_id, byte_cnt_ping, byte_cnt_pong);
 };
    }
    return (0 as i32);
}

// source line 3730
unsafe extern "C" fn cam_ife_csid_ver1_dump_csid_clock(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut cmd_args: *mut core::ffi::c_void) -> i32 {
    if (!(!(csid_hw).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_dump_csid_clock\0".as_ptr()) as *const u8), (3738 as i32), ((b"CSID:%d clock rate %llu\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(csid_hw)).clk_rate);
 };
    return (0 as i32);
}

// source line 3743
unsafe extern "C" fn cam_ife_csid_ver1_process_cmd(mut hw_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    if (((!(!(hw_priv).is_null()))) || ((!(!(cmd_args).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_process_cmd\0".as_ptr()) as *const u8), (3752 as i32), ((b"CSID: Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    hw_info = ((hw_priv) as *mut cam_hw_info);
    csid_hw = (((*(hw_info)).core_info) as *mut cam_ife_csid_ver1_hw);
    match ((cmd_type) as i128) {
        45 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_get_time_stamp(csid_hw, cmd_args);
            if (((((((*(csid_hw)).debug_info).debug_val) as u64)) & ((128 as u64)))) != 0 {
                res = (*(((cmd_args) as *mut cam_csid_get_time_stamp_args))).node_res;
                cam_ife_csid_ver1_print_hbi_vbi(csid_hw, res);
            }
            break '__kf_sw_1;
        },
        46 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_set_debug(csid_hw, (*(((cmd_args) as *mut u32))));
            break '__kf_sw_1;
        },
        47 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_sof_irq_debug(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_set_csid_clock(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_set_csid_qcfa(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_dump_hw(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            rc = cam_ife_csid_ver1_dump_csid_clock(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        49 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        51 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            cam_ife_csid_log_acquire_data(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        42 => '__kf_sw_1: {
            rc = cam_ife_csid_halt(csid_hw, cmd_args);
            break '__kf_sw_1;
        },
        54 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        72 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        52 => '__kf_sw_1: {
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        73 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_process_cmd\0".as_ptr()) as *const u8), (3818 as i32), ((b"CSID:%d unsupported cmd:%d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, cmd_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 3826
unsafe extern "C" fn cam_ife_csid_ver1_handle_rx_debug_event(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut bit_pos: u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut csi2_reg: *const cam_ife_csid_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_csi2_rx_reg_info);
    let mut mask: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    csi2_reg = (((*(csid_reg)).csi2_reg) as *const cam_ife_csid_csi2_rx_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    mask = (((((1 as u64)) << ((bit_pos) as u32))) as u32);
    match ((mask) as i128) {
        256 => '__kf_sw_1: {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3851 as i32), ((b"Csid :%d Long pkt VC: %d DT: %d WC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((((val) & ((*(csi2_reg)).vc_mask))) >> (((22 as i32)) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((16 as i32)) as u32)), ((val) & ((*(csi2_reg)).wc_mask)));
 };
 };
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_1_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3857 as i32), ((b"Csid :%d Long pkt ECC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
 };
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_ftr_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3865 as i32), ((b"Csid :%d Long pkt cal CRC: %d expected CRC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((val) & ((*(csi2_reg)).calc_crc_mask)), ((val) & ((*(csi2_reg)).expected_crc_mask)));
 };
 };
            break '__kf_sw_1;
        },
        512 => '__kf_sw_1: {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_short_pkt_0_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3877 as i32), ((b"Csid :%d Short pkt VC: %d DT: %d LC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((((val) & ((*(csi2_reg)).vc_mask))) >> (((22 as i32)) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((16 as i32)) as u32)), ((val) & ((*(csi2_reg)).wc_mask)));
 };
 };
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_short_pkt_1_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3883 as i32), ((b"Csid :%d Short pkt ECC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, val);
 };
 };
            break '__kf_sw_1;
        },
        1024 => '__kf_sw_1: {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_cphy_pkt_hdr_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3894 as i32), ((b"Csid :%d CPHY pkt VC: %d DT: %d LC: %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((((val) & ((*(csi2_reg)).vc_mask))) >> (((22 as i32)) as u32)), ((((val) & ((*(csi2_reg)).dt_mask))) >> (((16 as i32)) as u32)), ((val) & ((*(csi2_reg)).wc_mask)));
 };
 };
            break '__kf_sw_1;
        },
        4194304 => '__kf_sw_1: {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).cap_unmap_long_pkt_hdr_0_addr) as isize) as *mut core::ffi::c_void));
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3903 as i32), ((b"CSID:%d UNMAPPED_VC_DT: VC:%d DT:%d WC:%d not mapped to any csid paths\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((val) >> (((22 as i32)) as u32)), ((((val) >> (((16 as i32)) as u32))) & ((((63 as i32)) as u32))), ((val) & ((((65535 as i32)) as u32))));
 };
 };
            { let __lp = ((&raw mut ((*(csid_hw)).counters).error_irq_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3909 as i32), ((b"CSID[%u] Recoverable Error Count:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).error_irq_count);
 };
}
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_handle_rx_debug_event\0".as_ptr()) as *const u8), (3915 as i32), ((b"CSID[%d] RX_IRQ: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*((((&raw const (ver1_rx_irq_desc))) as *const cam_ife_csid_irq_desc)).wrapping_offset((bit_pos) as isize))).desc);
 };
 };
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 3922
unsafe extern "C" fn cam_ife_csid_ver1_handle_event_err(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut evt_payload: *mut cam_ife_csid_ver1_evt_payload, mut err_type: u32) -> i32 {
    let mut err_evt_info: cam_isp_hw_error_event_info = core::mem::zeroed::<cam_isp_hw_error_event_info>();
    let mut event_info: cam_isp_hw_event_info = { let mut __init: cam_isp_hw_event_info = core::mem::zeroed();
__init.res_type = (0 as u32);
__init };
    let mut rc: i32 = (0 as i32);
    (event_info).hw_idx = (*(evt_payload)).hw_idx;
    (err_evt_info).err_type = err_type;
    (event_info).hw_type = (0 as u32);
    (event_info).event_data = (((((&raw mut (err_evt_info))) as *mut cam_isp_hw_error_event_info)) as *mut core::ffi::c_void);
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_handle_event_err\0".as_ptr()) as *const u8), (3937 as i32), ((b"CSID[%d] Error type %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, err_type);
 };
}
 };
    rc = (((*(csid_hw)).event_cb).unwrap_unchecked())((*(csid_hw)).token, (0 as u32), (((((&raw mut (event_info))) as *mut cam_isp_hw_event_info)) as *mut core::ffi::c_void));
    return rc;
}

// source line 3945
unsafe extern "C" fn cam_ife_csid_ver1_put_evt_payload(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut evt_payload: *mut *mut cam_ife_csid_ver1_evt_payload, mut payload_list: *mut list_head) -> i32 {
    let mut flags: u64 = 0 as u64;
    if (((*(evt_payload))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_put_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_put_evt_payload\0".as_ptr()) as *const u8), (3954 as i32), ((b"Invalid payload core %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return ((22 as i32)).wrapping_neg();
    }
    { memset((((*(evt_payload))) as *mut core::ffi::c_void), (0 as i32), (96u64)) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head), payload_list);
    (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload);
    spin_unlock_irqrestore((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock), flags);
    return (0 as i32);
}

// source line 3967
unsafe extern "C" fn cam_ife_csid_ver1_get_evt_payload(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut evt_payload: *mut *mut cam_ife_csid_ver1_evt_payload, mut payload_list: *mut list_head) -> i32 {
    spin_lock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    if (list_empty(((payload_list) as *const list_head))) != 0 {
        (*(evt_payload)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload);
        spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_get_evt_payload\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_get_evt_payload\0".as_ptr()) as *const u8), (3979 as i32), ((b"No free payload core %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
 };
        return ((12 as i32)).wrapping_neg();
    }
    (*(evt_payload)) = { {
}
((((((((*(payload_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_ife_csid_ver1_evt_payload) };
    list_del_init((((&raw mut (*((*(evt_payload)))).list)) as *mut list_head));
    spin_unlock((((&raw mut (*(csid_hw)).lock_state)) as *mut spinlock));
    return (0 as i32);
}

// source line 3991
unsafe extern "C" fn cam_ife_csid_ver1_rx_bottom_half_handler(mut csid_hw: *mut cam_ife_csid_ver1_hw, mut evt_payload: *mut cam_ife_csid_ver1_evt_payload) -> i32 {
    let mut csi2_reg: *const cam_ife_csid_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_csi2_rx_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut log_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut irq_status: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut event_type: u32 = (0 as u32);
    let mut len: u64 = (0 as u64);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut data_idx: u32 = 0 as u32;
    if (((!(!(csid_hw).is_null()))) || ((!(!(evt_payload).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_rx_bottom_half_handler\0".as_ptr()) as *const u8), (4008 as i32), ((b"Invalid Param handler_priv %pK evt_payload_priv %pK\0".as_ptr()) as *const u8), csid_hw, evt_payload);
 };
        return ((22 as i32)).wrapping_neg();
    }
    data_idx = ((*(csid_hw)).rx_cfg).phy_sel;
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    csi2_reg = (((*(csid_reg)).csi2_reg) as *const cam_ife_csid_csi2_rx_reg_info);
    irq_status = (((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*(csi2_reg)).fatal_err_mask));
    log_buf = (((&raw mut (*(csid_hw)).log_buf)) as *mut u8);
    memset(((log_buf) as *mut core::ffi::c_void), (0 as i32), (1024u64));
    { cam_print_log((3 as i32), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_rx_bottom_half_handler\0".as_ptr()) as *const u8), (4024 as i32), ((b"IRQ_Status: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
    if (irq_status) != 0 {
        cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Fatal Errors:\n\0".as_ptr()) as *const u8));
        if (((((irq_status) as u64)) & ((32768 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((512 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"RX_ERROR_LANE0_FIFO_OVERFLOW: Skew/Less Data on lanes/ Slow csid clock:%luHz\n\0".as_ptr()) as *const u8), ((*(soc_info)).applied_src_clk_rates).sw_client);
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((65536 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((512 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"RX_ERROR_LANE1_FIFO_OVERFLOW: Skew/Less Data on lanes/ Slow csid clock:%luHz\n\0".as_ptr()) as *const u8), ((*(soc_info)).applied_src_clk_rates).sw_client);
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((131072 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((512 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"RX_ERROR_LANE2_FIFO_OVERFLOW: Skew/Less Data on lanes/ Slow csid clock:%luHz\n\0".as_ptr()) as *const u8), ((*(soc_info)).applied_src_clk_rates).sw_client);
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((262144 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((512 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"RX_ERROR_LANE3_FIFO_OVERFLOW: Skew/Less Data on lanes/ Slow csid clock:%luHz\n\0".as_ptr()) as *const u8), ((*(soc_info)).applied_src_clk_rates).sw_client);
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((67108864 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((64 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"RX_ERROR_TPG_FIFO_OVERFLOW: Backpressure from IFE\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((8192 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((1024 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_PH_CRC: Pkt Hdr CRC mismatch\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((8388608 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((2048 as i32)) as u32))); event_type = __nv; __nv };
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"ERROR_STREAM_UNDERFLOW: Fewer bytes rcvd than WC:%d in pkt hdr\n\0".as_ptr()) as *const u8), ((val) & ((((65535 as i32)) as u32))));
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((1048576 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((1024 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"DPHY_ERROR_ECC: Pkt hdr errors unrecoverable\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((16777216 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((8192 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"UNBOUNDED_FRAME: Frame started with EOF or No EOF\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((2048 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((32768 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_EOT_RECEPTION: No EOT on lane/s, is_EPD: %d, PHY_Type: %s(%u)\n\0".as_ptr()) as *const u8), ((*(csid_hw)).rx_cfg).epd_supported, (if (((*(csid_hw)).rx_cfg).lane_type) != 0 { ((b"cphy\0".as_ptr()) as *mut u8) } else { ((b"dphy\0".as_ptr()) as *mut u8) }), ((*(csid_hw)).rx_cfg).lane_type);
            count_mipi_error((*(csid_hw)).res_type);
        }
        if (((((irq_status) as u64)) & ((524288 as u64)))) != 0 {
            { let __old = event_type; let __nv = (__old | ((((65536 as i32)) as u32))); event_type = __nv; __nv };
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_ERROR_CRC: Long pkt payload CRC mismatch\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
    }
    irq_status = (((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*(csi2_reg)).part_fatal_err_mask));
    if (irq_status) != 0 {
        cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Recoverable-errors:\n\0".as_ptr()) as *const u8));
        if (((((irq_status) as u64)) & ((4096 as u64)))) != 0 {
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"CPHY_SOT_RECEPTION: Less SOTs on lane/s\n\0".as_ptr()) as *const u8));
            count_mipi_error((*(csid_hw)).res_type);
        }
    }
    irq_status = (((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) & ((*(csi2_reg)).non_fatal_err_mask));
    if (irq_status) != 0 {
        cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"Non-fatal errors:\n\0".as_ptr()) as *const u8));
        if (((((irq_status) as u64)) & ((2097152 as u64)))) != 0 {
            val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).captured_long_pkt_0_addr) as isize) as *mut core::ffi::c_void));
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"MMAPPED_VC_DT: VC:%d DT:%d mapped to more than 1 csid paths\n\0".as_ptr()) as *const u8), ((val) >> (((22 as i32)) as u32)), ((((val) >> (((16 as i32)) as u32))) & ((((63 as i32)) as u32))));
            count_mipi_error((*(csid_hw)).res_type);
        }
    }
    if (len) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_rx_bottom_half_handler\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_rx_bottom_half_handler\0".as_ptr()) as *const u8), (4151 as i32), ((b"CSID[%u] %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, log_buf);
 };
 };
    }
    if (((!(((*(csid_hw)).flags).reset_awaited))) && ((((((*(csid_hw)).flags).fatal_err_detected) as i32)) != 0)) {
        if (!((event_type) != 0)) {
            { let __old = event_type; let __nv = (__old | ((((32 as i32)) as u32))); event_type = __nv; __nv };
        }
        cam_subdev_notify_message((((65544 as i32)) as u32), (((1 as i32)) as u32), (((((&raw mut (data_idx))) as *mut u32)) as *mut core::ffi::c_void));
        cam_ife_csid_ver1_handle_event_err(csid_hw, evt_payload, event_type);
        ((*(csid_hw)).flags).reset_awaited = ((1 as i32)) != 0;
    }
    return (1 as i32);
}

// source line 4168
unsafe extern "C" fn cam_ife_csid_ver1_path_bottom_half_handler(mut path_reg: *const cam_ife_csid_ver1_path_reg_info, mut evt_payload: *mut cam_ife_csid_ver1_evt_payload, mut csid_hw: *mut cam_ife_csid_ver1_hw, mut index: u32) -> i32 {
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut log_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bit_pos: u32 = (0 as u32);
    let mut irq_status: u32 = 0 as u32;
    let mut len: u64 = (0 as u64);
    if (((!(!(csid_hw).is_null()))) || ((!(!(evt_payload).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_path_bottom_half_handler\0".as_ptr()) as *const u8), (4183 as i32), ((b"Invalid Param csid_hw %pK evt_payload %pK\0".as_ptr()) as *const u8), csid_hw, evt_payload);
 };
        return (0 as i32);
    }
    irq_status = (((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((index) as isize))) & ((*(path_reg)).fatal_err_mask));
    bit_pos = (0 as u32);
    log_buf = (((&raw mut (*(csid_hw)).log_buf)) as *mut u8);
    memset(((log_buf) as *mut core::ffi::c_void), (0 as i32), (1024u64));
    irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
    '__kf_loop_1: while (irq_status) != 0 {
        if (((irq_status) & ((((1 as i32)) as u32)))) != 0 {
            cam_print_to_buffer(log_buf, (((1024 as i32)) as u64), (((&raw mut (len))) as *mut u64), (((1 as i32)) as u32), (((3 as i32)) as u64), ((b"%s\n\0".as_ptr()) as *const u8), (*((((&raw const (ver1_path_irq_desc))) as *const cam_ife_csid_irq_desc)).wrapping_offset((bit_pos) as isize)));
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = irq_status; let __nv = (__old >> (((1 as i32)) as u32)); irq_status = __nv; __nv };
    }
    if (len) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_path_bottom_half_handler\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_path_bottom_half_handler\0".as_ptr()) as *const u8), (4206 as i32), ((b"CSID[%u] %s: %s\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset((index) as isize)), log_buf);
 };
 };
    }
    if ((((((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((index) as isize))) as u64)) & ((4 as u64)))) != 0 {
        cam_ife_csid_ver1_handle_event_err(csid_hw, evt_payload, (((64 as i32)) as u32));
    }
    if ((((((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((index) as isize))) as u64)) & ((8192 as u64)))) != 0 {
        count_mipi_error((*(csid_hw)).res_type);
    }
    if ((((((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((index) as isize))) as u64)) & ((16384 as u64)))) != 0 {
        count_mipi_error((*(csid_hw)).res_type);
    }
    return (0 as i32);
}

// source line 4226
unsafe extern "C" fn cam_ife_csid_ver1_bottom_half_handler(mut handler_priv: *mut core::ffi::c_void, mut evt_payload_priv: *mut core::ffi::c_void) -> i32 {
    let mut path_reg: *const cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
    let mut evt_payload: *mut cam_ife_csid_ver1_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut i: i32 = 0 as i32;
    let mut id: i32 = (0 as i32);
    if (((!(!(handler_priv).is_null()))) || ((!(!(evt_payload_priv).is_null())))) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_bottom_half_handler\0".as_ptr()) as *const u8), (4240 as i32), ((b"Invalid Param handler_priv %pK evt_payload_priv %pK\0".as_ptr()) as *const u8), handler_priv, evt_payload_priv);
 };
        return ((22 as i32)).wrapping_neg();
    }
    csid_hw = ((handler_priv) as *mut cam_ife_csid_ver1_hw);
    evt_payload = ((evt_payload_priv) as *mut cam_ife_csid_ver1_evt_payload);
    if ((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
        cam_ife_csid_ver1_rx_bottom_half_handler(csid_hw, evt_payload);
    }
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    {
        i = (2 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((i) as isize))) != 0)) {
                continue '__kf_loop_1;
            }
            match ((i) as i128) {
                7 => '__kf_sw_2: {
                    path_reg = (((*(csid_reg)).ipp_reg) as *const cam_ife_csid_ver1_path_reg_info);
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    path_reg = (((*(csid_reg)).ppp_reg) as *const cam_ife_csid_ver1_path_reg_info);
                    break '__kf_sw_2;
                },
                2 | 3 | 4 | 5 | 6 => '__kf_sw_2: {
                    id = ((i).wrapping_sub((2 as i32)));
                    path_reg = (((*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
                    break '__kf_sw_2;
                },
                9 | 10 | 11 => '__kf_sw_2: {
                    id = ((i).wrapping_sub((9 as i32)));
                    path_reg = (((*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize))) as *const cam_ife_csid_ver1_path_reg_info);
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    path_reg = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_ver1_path_reg_info);
                    break '__kf_sw_2;
                },
            }
            if (!(!(path_reg).is_null())) {
                continue '__kf_loop_1;
            }
            cam_ife_csid_ver1_path_bottom_half_handler(path_reg, evt_payload, csid_hw, ((i) as u32));
        }
    }
    cam_ife_csid_ver1_put_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver1_evt_payload), (((&raw mut (*(csid_hw)).free_payload_list)) as *mut list_head));
    return (1 as i32);
}

// source line 4299
unsafe extern "C" fn cam_ife_csid_ver1_rx_top_half(mut irq_status: *mut u32, mut csid_hw: *mut cam_ife_csid_ver1_hw, mut need_bh_sched: *mut u32) -> i32 {
    let mut csi2_reg: *const cam_ife_csid_csi2_rx_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *const cam_ife_csid_csi2_rx_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut status: u32 = (0 as u32);
    let mut debug_bits: u32 = 0 as u32;
    let mut bit_pos: u32 = (0 as u32);
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    csi2_reg = (((*(csid_reg)).csi2_reg) as *const cam_ife_csid_csi2_rx_reg_info);
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    status = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).irq_status_addr) as isize) as *mut core::ffi::c_void));
    if (((*(csid_hw)).rx_cfg).epd_supported) != 0 {
        status = ((((((status) as u64)) & ((!((2048 as u64)))))) as u32);
    }
    (*(irq_status).wrapping_offset(((1 as i32)) as isize)) = status;
    if (!((status) != 0)) {
        return (1 as i32);
    }
    cam_io_w_mb(status, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(csi2_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
    if ((*(csid_hw)).flags).process_reset {
        return (0 as i32);
    }
    if (((((status) as u64)) & ((((1 as u64)) << (((*(csi2_reg)).rst_done_shift_val) as u32))))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_rx_top_half\0".as_ptr()) as *const u8), (4336 as i32), ((b"CSID[%d] rx_reset done\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        complete((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
        return (1 as i32);
    }
    if ((*(csid_hw)).flags).fatal_err_detected {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_rx_top_half\0".as_ptr()) as *const u8), (4344 as i32), ((b"CSID[%u] already handling fatal error\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx);
 };
}
 };
        return (0 as i32);
    }
    if (((status) & ((*(csi2_reg)).fatal_err_mask))) != 0 {
        ((*(csid_hw)).flags).fatal_err_detected = ((1 as i32)) != 0;
        cam_ife_csid_ver1_disable_csi2(csid_hw);
    }
    if (((status) & ((*(csi2_reg)).part_fatal_err_mask))) != 0 {
        if (((((status) as u64)) & ((4096 as u64)))) != 0 {
            { let __lp = ((&raw mut ((*(csid_hw)).counters).error_irq_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_rx_top_half\0".as_ptr()) as *const u8), (4359 as i32), ((b"CSID[%u] Recoverable Error Count:%u\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, ((*(csid_hw)).counters).error_irq_count);
 };
}
 };
        if ((((*(csid_hw)).counters).error_irq_count) > ((((100 as i32)) as u32))) {
            ((*(csid_hw)).flags).fatal_err_detected = ((1 as i32)) != 0;
            cam_ife_csid_ver1_disable_csi2(csid_hw);
        }
    }
    debug_bits = ((status) & (((*(csid_hw)).debug_info).rx_mask));
    '__kf_loop_1: while (debug_bits) != 0 {
        if (((debug_bits) & ((((1 as i32)) as u32)))) != 0 {
            cam_ife_csid_ver1_handle_rx_debug_event(csid_hw, bit_pos);
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = debug_bits; let __nv = (__old >> (((1 as i32)) as u32)); debug_bits = __nv; __nv };
    }
    (*(need_bh_sched)) = ((status) & ((((((*(csi2_reg)).fatal_err_mask) | ((*(csi2_reg)).part_fatal_err_mask))) | ((*(csi2_reg)).non_fatal_err_mask))));
    return (1 as i32);
}

// source line 4385
unsafe extern "C" fn cam_ife_csid_ver1_path_top_half(mut irq_status: *mut u32, mut csid_hw: *mut cam_ife_csid_ver1_hw, mut need_bh: *mut u32, mut index: u32) -> i32 {
    let mut path_reg: *mut cam_ife_csid_ver1_path_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_reg_info);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut irq_reg_tag: *mut *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *const u8);
    let mut status: u32 = (0 as u32);
    let mut debug_bits: u32 = 0 as u32;
    let mut bit_pos: u32 = (0 as u32);
    let mut id: i32 = (0 as i32);
    let mut sof_irq_debug_en: u32 = (0 as u32);
    let mut val: u32 = 0 as u32;
    let mut val1: u32 = 0 as u32;
    csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    match ((index) as i128) {
        7 => '__kf_sw_1: {
            path_reg = (*(csid_reg)).ipp_reg;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            path_reg = (*(csid_reg)).ppp_reg;
            break '__kf_sw_1;
        },
        2 | 3 | 4 | 5 | 6 => '__kf_sw_1: {
            id = ((((index).wrapping_sub((((2 as i32)) as u32)))) as i32);
            path_reg = (*((((&raw mut (*(csid_reg)).rdi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize));
            break '__kf_sw_1;
        },
        9 | 10 | 11 => '__kf_sw_1: {
            id = ((((index).wrapping_sub((((9 as i32)) as u32)))) as i32);
            path_reg = (*((((&raw mut (*(csid_reg)).udi_reg)) as *mut *mut cam_ife_csid_ver1_path_reg_info)).wrapping_offset((id) as isize));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (!(!(path_reg).is_null())) {
        return (0 as i32);
    }
    soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
    status = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_status_addr) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(status, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).irq_clear_addr) as isize) as *mut core::ffi::c_void));
    (*(irq_status).wrapping_offset((index) as isize)) = status;
    if ((*(csid_hw)).flags).process_reset {
        return (0 as i32);
    }
    if (((((status) as u64)) & ((((1 as u64)) << (((*((*(csid_reg)).cmn_reg)).rst_done_shift_val) as u32))))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_ver1_path_top_half\0".as_ptr()) as *const u8), (4446 as i32), ((b"irq_reg:%d  reset done\0".as_ptr()) as *const u8), index);
 };
}
 };
        complete((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset((index) as isize))) as *mut completion));
        return (0 as i32);
    }
    if (((((((*(csid_hw)).flags).sof_irq_triggered) as i32)) != 0) && ((((((status) as u64)) & ((4096 as u64)))) != 0)) {
        { let __lp = ((&raw mut ((*(csid_hw)).counters).irq_debug_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if (((((((status) as u64)) & ((8192 as u64)))) != 0) || ((((((status) as u64)) & ((16384 as u64)))) != 0)) {
        val = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure0_addr) as isize) as *mut core::ffi::c_void));
        val1 = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).format_measure_cfg1_addr) as isize) as *mut core::ffi::c_void));
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_path_top_half\0".as_ptr()) as *const u8), (4474 as i32), ((b"Expected:: h:  0x%x w: 0x%x actual:: h: 0x%x w: 0x%x [format_measure0: 0x%x]\0".as_ptr()) as *const u8), ((((val1) >> (((*((*(csid_reg)).cmn_reg)).format_measure_height_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).format_measure_height_mask_val)), ((val1) & ((*((*(csid_reg)).cmn_reg)).format_measure_width_mask_val)), ((((val) >> (((*((*(csid_reg)).cmn_reg)).format_measure_height_shift_val) as u32))) & ((*((*(csid_reg)).cmn_reg)).format_measure_height_mask_val)), ((val) & ((*((*(csid_reg)).cmn_reg)).format_measure_width_mask_val)), val);
 };
        count_mipi_error((*(csid_hw)).res_type);
    }
    if (((status) & ((*(path_reg)).fatal_err_mask))) != 0 {
        cam_io_w_mb((((2 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*(path_reg)).ctrl_addr) as isize) as *mut core::ffi::c_void));
    }
    debug_bits = ((status) & (((*(csid_hw)).debug_info).path_mask));
    irq_reg_tag = cam_ife_csid_get_irq_reg_tag_ptr();
    '__kf_loop_2: while (debug_bits) != 0 {
        if (((debug_bits) & ((((1 as i32)) as u32)))) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_ver1_path_top_half\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (3 as i32), ((b"cam_ife_csid_ver1_path_top_half\0".as_ptr()) as *const u8), (4492 as i32), ((b"CSID[%d] IRQ %s %s \0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*(irq_reg_tag).wrapping_offset((index) as isize)), (*((((&raw const (ver1_path_irq_desc))) as *const cam_ife_csid_irq_desc)).wrapping_offset((bit_pos) as isize)));
 };
 };
        }
        { let __old = bit_pos; let __nv = (__old).wrapping_add(1); bit_pos = __nv; __old };
        { let __old = debug_bits; let __nv = (__old >> (((1 as i32)) as u32)); debug_bits = __nv; __nv };
    }
    (*(need_bh)) = ((status) & ((((*(path_reg)).fatal_err_mask) | ((*(path_reg)).non_fatal_err_mask))));
    if ((((*(csid_hw)).counters).irq_debug_cnt) >= ((((12 as i32)) as u32))) {
        cam_ife_csid_ver1_sof_irq_debug(csid_hw, (((((&raw mut (sof_irq_debug_en))) as *mut u32)) as *mut core::ffi::c_void));
        ((*(csid_hw)).counters).irq_debug_cnt = (0 as u32);
    }
    return (1 as i32);
}

// source line 4509
unsafe extern "C" fn cam_ife_csid_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut evt_payload: *mut cam_ife_csid_ver1_evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload);
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut bh_cmd: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: u64 = 0 as u64;
    let mut status: [u32; 16] = core::mem::zeroed::<[u32; 16]>();
    let mut need_rx_bh: u32 = 0 as u32;
    let mut need_path_bh: u32 = 0 as u32;
    let mut need_bh_sched: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_handle_top_reset: {
        evt_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_evt_payload);
        bh_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        need_rx_bh = (0 as u32);
        need_path_bh = (0 as u32);
        need_bh_sched = (0 as u32);
        rc = (0 as i32);
        csid_hw = ((data) as *mut cam_ife_csid_ver1_hw);
        csid_reg = (((*((*(csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
        soc_info = (((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info);
        memset((((((&raw mut (status))) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_status_addr) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).top_irq_clear_addr) as isize) as *mut core::ffi::c_void));
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                match ((i) as i128) {
                    1 => '__kf_sw_2: {
                        cam_ife_csid_ver1_rx_top_half((((&raw mut (status))) as *mut u32), csid_hw, (((&raw mut (need_rx_bh))) as *mut u32));
                        break '__kf_sw_2;
                    },
                    7 | 8 | 2 | 3 | 4 | 5 | 6 | 9 | 10 | 11 => '__kf_sw_2: {
                        cam_ife_csid_ver1_path_top_half((((&raw mut (status))) as *mut u32), csid_hw, (((&raw mut (need_path_bh))) as *mut u32), ((i) as u32));
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                }
                { let __old = need_bh_sched; let __nv = (__old | (((need_rx_bh) | (need_path_bh)))); need_bh_sched = __nv; __nv };
            }
        }
        if ((((((*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((1 as u64)))) != 0 {
            ((*(csid_hw)).flags).process_reset = ((0 as i32)) != 0;
            break '__lbl_handle_top_reset;
        }
        cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
        spin_unlock_irqrestore((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock), flags);
        if (!((need_bh_sched) != 0)) {
            return (((1 as i32)) as u32);
        }
        rc = cam_ife_csid_ver1_get_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver1_evt_payload), (((&raw mut (*(csid_hw)).free_payload_list)) as *mut list_head));
        if (!(!(evt_payload).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_ife_csid_irq\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_irq\0".as_ptr()) as *const u8), (4583 as i32), ((b"CSID[%u], no free tasklet rc %d\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, rc);
 };
 };
            return (((1 as i32)) as u32);
        }
        rc = (((tasklet_bh_api).get_bh_payload_func).unwrap_unchecked())((*(csid_hw)).tasklet, (((&raw mut (bh_cmd))) as *mut *mut core::ffi::c_void));
        if (((rc) != 0) || ((!(!(bh_cmd).is_null())))) {
            cam_ife_csid_ver1_put_evt_payload(csid_hw, (((&raw mut (evt_payload))) as *mut *mut cam_ife_csid_ver1_evt_payload), (((&raw mut (*(csid_hw)).free_payload_list)) as *mut list_head));
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_ife_csid_irq\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (3 as i32), (1 as i32), ((b"cam_ife_csid_irq\0".as_ptr()) as *const u8), (4596 as i32), ((b"CSID[%d] Can not get cmd for tasklet, status %x\0".as_ptr()) as *const u8), (*((*(csid_hw)).hw_intf)).hw_idx, (*((((&raw mut (status))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
 };
            return (((1 as i32)) as u32);
        }
        (*(evt_payload)).r#priv = (*(csid_hw)).token;
        (*(evt_payload)).hw_idx = (*((*(csid_hw)).hw_intf)).hw_idx;
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                (*((((&raw mut (*(evt_payload)).irq_status)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (status))) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        (((tasklet_bh_api).bottom_half_enqueue_func).unwrap_unchecked())((*(csid_hw)).tasklet, bh_cmd, ((csid_hw) as *mut core::ffi::c_void), ((evt_payload) as *mut core::ffi::c_void), Some(cam_ife_csid_ver1_bottom_half_handler));
        return (((1 as i32)) as u32);
    } // label: handle_top_reset
    { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_irq\0".as_ptr()) as *const u8), (4615 as i32), ((b"csid top reset complete\0".as_ptr()) as *const u8));
 };
}
 };
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((*((*(csid_reg)).cmn_reg)).irq_cmd_addr) as isize) as *mut core::ffi::c_void));
    spin_unlock_irqrestore((((&raw mut (*((*(csid_hw)).hw_info)).hw_lock)) as *mut spinlock), flags);
    complete((((((((&raw mut (*(csid_hw)).irq_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
    return (((1 as i32)) as u32);
    0 as u32
}

// source line 4624
unsafe extern "C" fn cam_ife_csid_ver1_free_res(mut ife_csid_hw: *mut cam_ife_csid_ver1_hw) {
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    let mut num_paths: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (((*((*(ife_csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
    num_paths = (*((*(csid_reg)).cmn_reg)).num_udis;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_paths))) { break '__kf_loop_1; }
            res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((7 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(res)).res_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(res)).res_priv) as *const core::ffi::c_void)); } });
            (*(res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    num_paths = (*((*(csid_reg)).cmn_reg)).num_rdis;
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_paths))) { break '__kf_loop_2; }
            res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(res)).res_priv) as *const core::ffi::c_void)); } } else { { kvfree((((*(res)).res_priv) as *const core::ffi::c_void)); } });
            (*(res)).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } } else { { kvfree(((((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv) as *const core::ffi::c_void)); } });
    ((*((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))).res_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 4655
unsafe extern "C" fn cam_ife_ver1_hw_alloc_res(mut res: *mut cam_isp_resource_node, mut res_type: u32, mut hw_intf: *mut cam_hw_intf, mut res_id: u32) -> i32 {
    let mut path_cfg: *mut cam_ife_csid_ver1_path_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_path_cfg);
    path_cfg = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((68u64), (3264 as u32), ((b"cam_ife_ver1_hw_alloc_res\0".as_ptr()) as *const u8), (4664 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((68u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((68u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ife_csid_ver1_path_cfg);
    if (!(!(path_cfg).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(res)).res_id = res_id;
    (*(res)).res_type = res_type;
    (*(res)).res_state = (((1 as i32)) as u32);
    (*(res)).hw_intf = hw_intf;
    (*(res)).res_priv = ((path_cfg) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 4678
unsafe extern "C" fn cam_ife_csid_ver1_hw_init_path_res(mut ife_csid_hw: *mut cam_ife_csid_ver1_hw) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut csid_reg: *mut cam_ife_csid_ver1_reg_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_reg_info);
    let mut res: *mut cam_isp_resource_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_isp_resource_node);
    '__lbl_free_res: {
        rc = (0 as i32);
        csid_reg = (((*((*(ife_csid_hw)).core_info)).csid_reg) as *mut cam_ife_csid_ver1_reg_info);
        if ((*((*(csid_reg)).cmn_reg)).num_pix) != 0 {
            res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((5 as i32)) as isize))) as *mut cam_isp_resource_node);
            rc = cam_ife_ver1_hw_alloc_res(res, (((3 as i32)) as u32), (*(ife_csid_hw)).hw_intf, (((5 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_hw_init_path_res\0".as_ptr()) as *const u8), (4699 as i32), ((b"CSID: %d IPP res init fail\0".as_ptr()) as *const u8), (*((*(ife_csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_free_res;
            }
            scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"IPP\0".as_ptr()) as *const u8));
        }
        if ((*((*(csid_reg)).cmn_reg)).num_ppp) != 0 {
            res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((6 as i32)) as isize))) as *mut cam_isp_resource_node);
            rc = cam_ife_ver1_hw_alloc_res(res, (((3 as i32)) as u32), (*(ife_csid_hw)).hw_intf, (((6 as i32)) as u32));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_hw_init_path_res\0".as_ptr()) as *const u8), (4715 as i32), ((b"CSID: %d PPP res init fail\0".as_ptr()) as *const u8), (*((*(ife_csid_hw)).hw_intf)).hw_idx);
 };
                break '__lbl_free_res;
            }
            scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"PPP\0".as_ptr()) as *const u8));
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_rdis))) { break '__kf_loop_1; }
                res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((0 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
                rc = cam_ife_ver1_hw_alloc_res(res, (((3 as i32)) as u32), (*(ife_csid_hw)).hw_intf, (((((0 as i32)).wrapping_add(i))) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_hw_init_path_res\0".as_ptr()) as *const u8), (4733 as i32), ((b"CSID: %d RDI[%d] res init fail\0".as_ptr()) as *const u8), (*((*(ife_csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"RDI_%d\0".as_ptr()) as *const u8), i);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*((*(csid_reg)).cmn_reg)).num_udis))) { break '__kf_loop_2; }
                res = (((((((&raw mut (*(ife_csid_hw)).path_res)) as *mut cam_isp_resource_node)).wrapping_offset(((((7 as i32)).wrapping_add(i))) as isize))) as *mut cam_isp_resource_node);
                rc = cam_ife_ver1_hw_alloc_res(res, (((3 as i32)) as u32), (*(ife_csid_hw)).hw_intf, (((((7 as i32)).wrapping_add(i))) as u32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_ver1_hw_init_path_res\0".as_ptr()) as *const u8), (4750 as i32), ((b"CSID: %d UDI[%d] res init fail\0".as_ptr()) as *const u8), (*((*(ife_csid_hw)).hw_intf)).hw_idx, i);
 };
                    break '__lbl_free_res;
                }
                scnprintf((((&raw mut (*(res)).res_name)) as *mut u8), (((16 as i32)) as u64), ((b"UDI_%d\0".as_ptr()) as *const u8), i);
            }
        }
        return rc;
    } // label: free_res
    cam_ife_csid_ver1_free_res(ife_csid_hw);
    return rc;
    0 as i32
}

// source line 4763
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver1_init(mut hw_intf: *mut cam_hw_intf, mut csid_core_info: *mut cam_ife_csid_core_info, mut is_custom: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut hw_info: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut ife_csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err: {
        rc = ((22 as i32)).wrapping_neg();
        ife_csid_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
        if (((!(!(hw_intf).is_null()))) || ((!(!(csid_core_info).is_null())))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4774 as i32), ((b"Invalid parameters intf: %pK hw_info: %pK\0".as_ptr()) as *const u8), hw_intf, csid_core_info);
 };
            return rc;
        }
        hw_info = (((*(hw_intf)).hw_priv) as *mut cam_hw_info);
        ife_csid_hw = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((28408u64), (3264 as u32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4780 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((28408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((28408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_ife_csid_ver1_hw);
        if (!(!(ife_csid_hw).is_null())) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4784 as i32), ((b"Csid core %d hw allocation fails\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(ife_csid_hw)).hw_intf = hw_intf;
        (*(ife_csid_hw)).hw_info = hw_info;
        (*(ife_csid_hw)).core_info = csid_core_info;
        (*(hw_info)).core_info = ((ife_csid_hw) as *mut core::ffi::c_void);
        { if core::hint::unlikely((((((debug_mdl) & ((8 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (3 as i32), (4 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4795 as i32), ((b"type %d index %d\0".as_ptr()) as *const u8), (*(hw_intf)).hw_type, (*(hw_intf)).hw_idx);
 };
}
 };
        ((*(ife_csid_hw)).flags).device_enabled = ((0 as i32)) != 0;
        (*((*(ife_csid_hw)).hw_info)).hw_state = (0 as u32);
        {
            __mutex_init((((&raw mut (*((*(ife_csid_hw)).hw_info)).hw_mutex)) as *mut mutex), ((b"&ife_csid_hw->hw_info->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        {
            spinlock_check((((&raw mut (*((*(ife_csid_hw)).hw_info)).hw_lock)) as *mut spinlock));
            (*((((&raw mut (*((*(ife_csid_hw)).hw_info)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        {
            spinlock_check((((&raw mut (*(ife_csid_hw)).lock_state)) as *mut spinlock));
            (*((((&raw mut (*(ife_csid_hw)).lock_state)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        init_completion((((&raw mut (*((*(ife_csid_hw)).hw_info)).hw_complete)) as *mut completion));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((16 as i32)) as u32)))) { break '__kf_loop_1; }
                init_completion((((((((&raw mut (*(ife_csid_hw)).irq_complete)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
            }
        }
        rc = cam_ife_csid_init_soc_resources((((&raw mut (*((*(ife_csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info), Some(cam_ife_csid_irq), (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None), ((ife_csid_hw) as *mut core::ffi::c_void), is_custom);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4811 as i32), ((b"CSID:%d Failed to init_soc\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
            return rc;
        }
        if cam_cpas_is_feature_supported((0 as u32), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)) {
            ((*(ife_csid_hw)).flags).binning_enabled = ((1 as i32)) != 0;
        }
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).get_hw_caps = Some(cam_ife_csid_ver1_get_hw_caps);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).init = Some(cam_ife_csid_ver1_init_hw);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).deinit = Some(cam_ife_csid_ver1_deinit_hw);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).reset = Some(cam_ife_csid_ver1_reset);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).reserve = Some(cam_ife_csid_ver1_reserve);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).release = Some(cam_ife_csid_ver1_release);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).start = Some(cam_ife_csid_ver1_start);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).stop = Some(cam_ife_csid_ver1_stop);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).read = Some(cam_ife_csid_ver1_read);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).write = Some(cam_ife_csid_ver1_write);
        ((*((*(ife_csid_hw)).hw_intf)).hw_ops).process_cmd = Some(cam_ife_csid_ver1_process_cmd);
        rc = cam_ife_csid_ver1_hw_init_path_res(ife_csid_hw);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4836 as i32), ((b"CSID[%d] Probe Init failed\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
            return rc;
        }
        rc = cam_tasklet_init((((&raw mut (*(ife_csid_hw)).tasklet)) as *mut *mut core::ffi::c_void), ((ife_csid_hw) as *mut core::ffi::c_void), (*(hw_intf)).hw_idx);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_init\0".as_ptr()) as *const u8), (4844 as i32), ((b"CSID[%d] init tasklet failed\0".as_ptr()) as *const u8), (*(hw_intf)).hw_idx);
 };
            break '__lbl_err;
        }
        INIT_LIST_HEAD((((&raw mut (*(ife_csid_hw)).free_payload_list)) as *mut list_head));
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((256 as i32)) as u32)))) { break '__kf_loop_2; }
                INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(ife_csid_hw)).evt_payload)) as *mut cam_ife_csid_ver1_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head));
                list_add_tail((((&raw mut ((*((((&raw mut (*(ife_csid_hw)).evt_payload)) as *mut cam_ife_csid_ver1_evt_payload)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(ife_csid_hw)).free_payload_list)) as *mut list_head));
            }
        }
        ((*(ife_csid_hw)).debug_info).debug_val = (0 as u32);
        ((*(ife_csid_hw)).counters).error_irq_count = (0 as u32);
        return (0 as i32);
    } // label: err
    cam_ife_csid_ver1_free_res(ife_csid_hw);
    return rc;
    0 as i32
}

// source line 4865
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_csid_hw_ver1_deinit(mut hw_priv: *mut cam_hw_info) -> i32 {
    let mut csid_hw: *mut cam_ife_csid_ver1_hw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_ife_csid_ver1_hw);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(hw_priv).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_csid_hw_ver1_deinit\0".as_ptr()) as *const u8), (4872 as i32), ((b"Invalid param\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    csid_hw = (((*(hw_priv)).core_info) as *mut cam_ife_csid_ver1_hw);
    cam_ife_csid_ver1_free_res(csid_hw);
    cam_ife_csid_deinit_soc_resources((((&raw mut (*((*(csid_hw)).hw_info)).soc_info)) as *mut cam_hw_soc_info));
    return (0 as i32);
}

