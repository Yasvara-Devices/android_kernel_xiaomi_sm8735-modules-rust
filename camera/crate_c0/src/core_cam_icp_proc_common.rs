// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_proc_common
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_common/cam_icp_proc_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_validate_fw(mut elf: *const u8, mut machine_id: u32) -> i32 {
    let mut elf_hdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    if (!(!(elf).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_validate_fw\0".as_ptr()) as *const u8), (18 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    elf_hdr = ((elf) as *mut elf32_hdr);
    if (memcmp((((((&raw mut (*(elf_hdr)).e_ident)) as *mut u8)) as *const core::ffi::c_void), ((b"\x7fELF\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_validate_fw\0".as_ptr()) as *const u8), (25 as i32), ((b"ICP elf identifier is failed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(elf_hdr)).e_machine) as u32)) != (machine_id)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_validate_fw\0".as_ptr()) as *const u8), (31 as i32), ((b"unsupported arch: 0x%x\0".as_ptr()) as *const u8), (((*(elf_hdr)).e_machine) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*((((&raw mut (*(elf_hdr)).e_ident)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) != ((1 as i32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_validate_fw\0".as_ptr()) as *const u8), (37 as i32), ((b"elf doesn't support 32 bit format\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_get_fw_size(mut elf: *const u8, mut fw_size: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut num_prg_hdrs: u32 = 0 as u32;
    let mut icp_prg_hdr_tbl: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut seg_mem_size: u32 = (0 as u32);
    let mut elf_hdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut prg_hdr: *mut elf32_phdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_phdr);
    if (((!(!(elf).is_null()))) || ((!(!(fw_size).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_fw_size\0".as_ptr()) as *const u8), (56 as i32), ((b"invalid args\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(fw_size)) = (0 as u32);
    elf_hdr = ((elf) as *mut elf32_hdr);
    num_prg_hdrs = (((*(elf_hdr)).e_phnum) as u32);
    icp_prg_hdr_tbl = (((elf) as *mut u8)).wrapping_offset(((*(elf_hdr)).e_phoff) as isize);
    prg_hdr = ((((((icp_prg_hdr_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut elf32_phdr);
    if (!(!(prg_hdr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_fw_size\0".as_ptr()) as *const u8), (68 as i32), ((b"failed to get elf program header attr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_fw_size\0".as_ptr()) as *const u8), (72 as i32), ((b"num_prg_hdrs = %d\0".as_ptr()) as *const u8), num_prg_hdrs);
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = prg_hdr; let __nv = (__old).wrapping_offset(1); prg_hdr = __nv; __old } }; }
            if !(((((i) as u32)) < (num_prg_hdrs))) { break '__kf_loop_1; }
            if (((*(prg_hdr)).p_flags) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            seg_mem_size = (((((((*(prg_hdr)).p_memsz).wrapping_add((*(prg_hdr)).p_align))).wrapping_sub((((1 as i32)) as u32)))) & ((!((((*(prg_hdr)).p_align).wrapping_sub((((1 as i32)) as u32)))))));
            { let __old = seg_mem_size; let __nv = __old.wrapping_add((*(prg_hdr)).p_paddr); seg_mem_size = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_get_fw_size\0".as_ptr()) as *const u8), (82 as i32), ((b"memsz:%x align:%x addr:%x seg_mem_size:%x\0".as_ptr()) as *const u8), (((*(prg_hdr)).p_memsz) as i32), (((*(prg_hdr)).p_align) as i32), (((*(prg_hdr)).p_paddr) as i32), ((seg_mem_size) as i32));
 };
}
 };
            if (((*(fw_size))) < (seg_mem_size)) {
                (*(fw_size)) = seg_mem_size;
            }
        }
    }
    if (((*(fw_size))) == ((0 as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_get_fw_size\0".as_ptr()) as *const u8), (89 as i32), ((b"invalid elf fw file\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_program_fw(mut elf: *const u8, mut fw_kva_addr: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_prg_hdrs: u32 = 0 as u32;
    let mut icp_prg_hdr_tbl: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = (0 as i32);
    let mut dest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut elf_hdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut prg_hdr: *mut elf32_phdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_phdr);
    elf_hdr = ((elf) as *mut elf32_hdr);
    num_prg_hdrs = (((*(elf_hdr)).e_phnum) as u32);
    icp_prg_hdr_tbl = (((elf) as *mut u8)).wrapping_offset(((*(elf_hdr)).e_phoff) as isize);
    prg_hdr = ((((((icp_prg_hdr_tbl).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut elf32_phdr);
    if (!(!(prg_hdr).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_program_fw\0".as_ptr()) as *const u8), (114 as i32), ((b"failed to get elf program header attr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __old = prg_hdr; let __nv = (__old).wrapping_offset(1); prg_hdr = __nv; __old } }; }
            if !(((((i) as u32)) < (num_prg_hdrs))) { break '__kf_loop_1; }
            if (((*(prg_hdr)).p_flags) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_program_fw\0".as_ptr()) as *const u8), (123 as i32), ((b"Loading FW header size: %u paddr: %pK\0".as_ptr()) as *const u8), (*(prg_hdr)).p_filesz, (*(prg_hdr)).p_paddr);
 };
}
 };
            if (((*(prg_hdr)).p_filesz) != ((0 as u32))) {
                src = (((elf) as *mut u8)).wrapping_offset(((*(prg_hdr)).p_offset) as isize);
                dest = (((fw_kva_addr) as *mut u8)).wrapping_offset(((*(prg_hdr)).p_paddr) as isize);
                memcpy_toio(((dest) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), (((*(prg_hdr)).p_filesz) as u64));
            }
        }
    }
    return rc;
}

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_proc_cpas_vote(mut cpas_handle: u32, mut vote: *mut cam_icp_cpas_vote) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(vote).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((*(vote)).ahb_vote_valid) != 0 {
        rc = cam_cpas_update_ahb_vote(cpas_handle, (((&raw mut (*(vote)).ahb_vote)) as *mut cam_ahb_vote));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_cpas_vote\0".as_ptr()) as *const u8), (147 as i32), ((b"AHB vote update failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    if ((*(vote)).axi_vote_valid) != 0 {
        rc = cam_cpas_update_axi_vote(cpas_handle, (((&raw mut (*(vote)).axi_vote)) as *mut cam_axi_vote));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_cpas_vote\0".as_ptr()) as *const u8), (155 as i32), ((b"AXI vote update failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
    }
    return (0 as i32);
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_proc_mini_dump(mut args: *mut cam_icp_hw_dump_args, mut fw_kva_addr: u64, mut fw_buf_len: u64) -> i32 {
    let mut dest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dump_args: *mut cam_icp_hw_dump_args = args;
    if (!(!(dump_args).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_mini_dump\0".as_ptr()) as *const u8), (171 as i32), ((b"Invalid param %pK\0".as_ptr()) as *const u8), dump_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((fw_kva_addr) != 0))) || ((!(((*(dump_args)).cpu_addr) != 0)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_mini_dump\0".as_ptr()) as *const u8), (177 as i32), ((b"invalid params %pK, 0x%zx\0".as_ptr()) as *const u8), fw_kva_addr, (*(dump_args)).cpu_addr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(dump_args)).buf_len) < (fw_buf_len)) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_proc_mini_dump\0".as_ptr()) as *const u8), (183 as i32), ((b"Insufficient Len %lu fw_len %llu\0".as_ptr()) as *const u8), (*(dump_args)).buf_len, fw_buf_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    dest = (((*(dump_args)).cpu_addr) as *mut u8);
    src = ((fw_kva_addr) as *mut u8);
    memcpy_fromio(((dest) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), fw_buf_len);
    (*(dump_args)).offset = fw_buf_len;
    return (0 as i32);
}

// source line 195
unsafe extern "C" fn cam_icp_proc_validate_ubwc_cfg(mut ubwc_cfg: *mut cam_icp_ubwc_cfg, mut ubwc_cfg_dev_mask: u32) -> i32 {
    let mut found_ubwc_cfg_mask: u32 = (*(ubwc_cfg)).found_ubwc_cfg_mask;
    if (((((((ubwc_cfg_dev_mask) as u64)) & ((4 as u64)))) != 0) && ((!((((((found_ubwc_cfg_mask) as u64)) & ((4 as u64)))) != 0)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_validate_ubwc_cfg\0".as_ptr()) as *const u8), (202 as i32), ((b"IPE does not have UBWC cfg value\0".as_ptr()) as *const u8));
 };
        return ((61 as i32)).wrapping_neg();
    }
    if (((((((ubwc_cfg_dev_mask) as u64)) & ((8 as u64)))) != 0) && ((!((((((found_ubwc_cfg_mask) as u64)) & ((8 as u64)))) != 0)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_validate_ubwc_cfg\0".as_ptr()) as *const u8), (208 as i32), ((b"BPS does not have UBWC cfg value\0".as_ptr()) as *const u8));
 };
        return ((61 as i32)).wrapping_neg();
    }
    if (((((((ubwc_cfg_dev_mask) as u64)) & ((16 as u64)))) != 0) && ((!((((((found_ubwc_cfg_mask) as u64)) & ((16 as u64)))) != 0)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_validate_ubwc_cfg\0".as_ptr()) as *const u8), (214 as i32), ((b"OFE does not have UBWC cfg value\0".as_ptr()) as *const u8));
 };
        return ((61 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 221
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_proc_ubwc_configure(mut ubwc_cfg_cmd: *mut cam_icp_proc_ubwc_cfg_cmd, mut force_disable_ubwc: bool, mut hfi_handle: i32) -> i32 {
    let mut ubwc_cfg: *mut cam_icp_ubwc_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_ubwc_cfg);
    let mut i: i32 = (0 as i32);
    let mut ddr_type: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ipe_ubwc_cfg: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut bps_ubwc_cfg: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut ofe_ubwc_cfg: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    if (!(!(ubwc_cfg_cmd).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_ubwc_configure\0".as_ptr()) as *const u8), (231 as i32), ((b"ubwc config command is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    ubwc_cfg = (*(ubwc_cfg_cmd)).ubwc_cfg;
    rc = cam_icp_proc_validate_ubwc_cfg(ubwc_cfg, (*(ubwc_cfg_cmd)).ubwc_cfg_dev_mask);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_ubwc_configure\0".as_ptr()) as *const u8), (238 as i32), ((b"UBWC config failed validation rc:%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    ddr_type = cam_get_ddr_type();
    if ((((ddr_type) == ((8 as i32)))) || (((ddr_type) == ((9 as i32))))) {
        i = (1 as i32);
    }
    (*((((&raw mut (ipe_ubwc_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).ipe_fetch)) as *mut u32)).wrapping_offset((i) as isize));
    (*((((&raw mut (ipe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).ipe_write)) as *mut u32)).wrapping_offset((i) as isize));
    (*((((&raw mut (bps_ubwc_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).bps_fetch)) as *mut u32)).wrapping_offset((i) as isize));
    (*((((&raw mut (bps_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).bps_write)) as *mut u32)).wrapping_offset((i) as isize));
    (*((((&raw mut (ofe_ubwc_cfg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).ofe_fetch)) as *mut u32)).wrapping_offset((i) as isize));
    (*((((&raw mut (ofe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(ubwc_cfg)).ofe_write)) as *mut u32)).wrapping_offset((i) as isize));
    if force_disable_ubwc {
        { let __lp = ((((((&raw mut (ipe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (bps_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (ofe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as u64)))) as u32))); *__lp = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_proc_ubwc_configure\0".as_ptr()) as *const u8), (262 as i32), ((b"Force disable UBWC compression, ipe_ubwc_cfg: 0x%x, bps_ubwc_cfg: 0x%x ofe_ubwc_cfg: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut (ipe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (bps_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (ofe_ubwc_cfg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
    }
    rc = hfi_cmd_ubwc_config_ext(hfi_handle, (((&raw mut (ipe_ubwc_cfg))) as *mut u32), (((&raw mut (bps_ubwc_cfg))) as *mut u32), (((&raw mut (ofe_ubwc_cfg))) as *mut u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_proc_ubwc_configure\0".as_ptr()) as *const u8), (267 as i32), ((b"Failed to write UBWC configure rc=%d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return (0 as i32);
}

