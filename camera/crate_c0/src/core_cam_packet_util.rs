// ===========================================================================
// LAYER 1: Module Core Logic — cam_packet_util
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_packet_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_get_cmd_mem_addr(mut handle: i32, mut buf_addr: *mut *mut u32, mut len: *mut u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut kmd_buf_addr: u64 = (0 as u64);
    rc = cam_mem_get_cpu_buf(handle, (((&raw mut (kmd_buf_addr))) as *mut u64), len);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_cmd_mem_addr\0".as_ptr()) as *const u8), (33 as i32), ((b"Unable to get the virtual address %d\0".as_ptr()) as *const u8), rc);
 };
        rc = ((22 as i32)).wrapping_neg();
    } else {
        if (((kmd_buf_addr) != 0) && (((*(len))) != 0)) {
            (*(buf_addr)) = ((kmd_buf_addr) as *mut u32);
        } else {
            cam_mem_put_cpu_buf(handle);
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_cmd_mem_addr\0".as_ptr()) as *const u8), (40 as i32), ((b"Invalid addr and length :%zd\0".as_ptr()) as *const u8), (*(len)));
 };
            rc = ((12 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_validate_cmd_desc(mut cmd_desc: *mut cam_cmd_buf_desc) -> i32 {
    if (!(!(cmd_desc).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_validate_cmd_desc\0".as_ptr()) as *const u8), (51 as i32), ((b"Invalid cmd desc\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(cmd_desc)).length) > ((*(cmd_desc)).size))) || ((((*(cmd_desc)).mem_handle) <= ((0 as i32))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_validate_cmd_desc\0".as_ptr()) as *const u8), (59 as i32), ((b"invalid cmd arg %d %d %d %d\0".as_ptr()) as *const u8), (*(cmd_desc)).offset, (*(cmd_desc)).length, (*(cmd_desc)).mem_handle, (*(cmd_desc)).size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_validate_packet(mut packet: *mut cam_packet, mut remain_len: u64) -> i32 {
    let mut sum_cmd_desc: u64 = (0 as u64);
    let mut sum_io_cfgs: u64 = (0 as u64);
    let mut sum_patch_desc: u64 = (0 as u64);
    let mut pkt_wo_payload: u64 = (56 as u64);
    if (!(!(packet).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((!((((*(packet)).header).size) != 0))) || (((((((*(packet)).header).size) as u64)) > (remain_len))))) || (((((((*(packet)).header).size) as u64)) <= (pkt_wo_payload)))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_validate_packet\0".as_ptr()) as *const u8), (82 as i32), ((b"Invalid packet size: %zu, CPU buf length: %zu\0".as_ptr()) as *const u8), ((((*(packet)).header).size) as u64), remain_len);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_validate_packet\0".as_ptr()) as *const u8), (88 as i32), ((b"num cmd buf:%d num of io config:%d kmd buf index:%d\0".as_ptr()) as *const u8), (*(packet)).num_cmd_buf, (*(packet)).num_io_configs, (*(packet)).kmd_cmd_buf_index);
 };
}
 };
    sum_cmd_desc = (((((*(packet)).num_cmd_buf) as u64)).wrapping_mul((24u64)));
    sum_io_cfgs = (((((*(packet)).num_io_configs) as u64)).wrapping_mul((256u64)));
    sum_patch_desc = (((((*(packet)).num_patches) as u64)).wrapping_mul((16u64)));
    if ((((((((((pkt_wo_payload).wrapping_add((((*(packet)).cmd_buf_offset) as u64)))).wrapping_add(sum_cmd_desc))) > (((((*(packet)).header).size) as u64)))) || (((((((pkt_wo_payload).wrapping_add((((*(packet)).io_configs_offset) as u64)))).wrapping_add(sum_io_cfgs))) > (((((*(packet)).header).size) as u64)))))) || (((((((pkt_wo_payload).wrapping_add((((*(packet)).patch_offset) as u64)))).wrapping_add(sum_patch_desc))) > (((((*(packet)).header).size) as u64))))) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_validate_packet\0".as_ptr()) as *const u8), (102 as i32), ((b"params not within mem len:%zu %zu %zu %zu\0".as_ptr()) as *const u8), ((((*(packet)).header).size) as u64), sum_cmd_desc, sum_io_cfgs, sum_patch_desc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_copy_pkt_to_kmd(mut packet_u: *mut cam_packet, mut packet: *mut *mut cam_packet, mut remain_len: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut packet_size: u32 = 0 as u32;
    '__lbl_free_packet: {
        rc = (0 as i32);
        packet_size = ((*(packet_u)).header).size;
        if ((((((packet_size) as u64)) >= ((64u64)))) && (((((packet_size) as u64)) <= (remain_len)))) {
            rc = cam_common_mem_kdup(((packet) as *mut *mut core::ffi::c_void), ((packet_u) as *mut core::ffi::c_void), ((packet_size) as u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_copy_pkt_to_kmd\0".as_ptr()) as *const u8), (121 as i32), ((b"Alloc and copy request %lld packet fail\0".as_ptr()) as *const u8), ((*(packet_u)).header).request_id);
 };
                return ((22 as i32)).wrapping_neg();
            }
            ((*((*(packet)))).header).size = packet_size;
        } else {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_copy_pkt_to_kmd\0".as_ptr()) as *const u8), (127 as i32), ((b"Invalid packet header size %u\0".as_ptr()) as *const u8), packet_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (cam_packet_util_validate_packet((*(packet)), remain_len)) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_copy_pkt_to_kmd\0".as_ptr()) as *const u8), (132 as i32), ((b"Invalid packet params\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_packet;
        }
        return rc;
    } // label: free_packet
    cam_common_mem_free((((*(packet))) as *mut core::ffi::c_void));
    (*(packet)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_packet);
    return rc;
    0 as i32
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_get_kmd_buffer(mut packet: *mut cam_packet, mut kmd_buf: *mut cam_kmd_buf_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut cpu_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_rel_kmd_buf: {
        rc = (0 as i32);
        len = (0 as u64);
        remain_len = (0 as u64);
        if (((!(!(packet).is_null()))) || ((!(!(kmd_buf).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (155 as i32), ((b"Invalid arg %pK %pK\0".as_ptr()) as *const u8), packet, kmd_buf);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*(packet)).num_cmd_buf) != 0)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (160 as i32), ((b"Invalid num_cmd_buf = %d\0".as_ptr()) as *const u8), (*(packet)).num_cmd_buf);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(packet)).kmd_cmd_buf_index) >= ((*(packet)).num_cmd_buf)) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (166 as i32), ((b"Invalid kmd buf index: %d\0".as_ptr()) as *const u8), (*(packet)).kmd_cmd_buf_index);
 };
            return ((22 as i32)).wrapping_neg();
        }
        cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
        { let __old = cmd_desc; let __nv = __old.wrapping_offset(((*(packet)).kmd_cmd_buf_index) as isize); cmd_desc = __nv; __nv };
        rc = cam_packet_util_validate_cmd_desc(cmd_desc);
        if (rc) != 0 {
            return rc;
        }
        rc = cam_packet_util_get_cmd_mem_addr((*(cmd_desc)).mem_handle, (((&raw mut (cpu_addr))) as *mut *mut u32), (((&raw mut (len))) as *mut u64));
        if (rc) != 0 {
            return rc;
        }
        remain_len = len;
        if (((((((*(cmd_desc)).offset) as u64)) >= (len))) || ((((((*(cmd_desc)).size) as u64)) > (((len).wrapping_sub((((*(cmd_desc)).offset) as u64))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (188 as i32), ((b"invalid memory len:%zd and cmd desc size:%d\0".as_ptr()) as *const u8), len, (*(cmd_desc)).size);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_rel_kmd_buf;
        }
        { let __old = remain_len; let __nv = __old.wrapping_sub((((*(cmd_desc)).offset) as u64)); remain_len = __nv; __nv };
        if (((((((*(packet)).kmd_cmd_buf_offset) as u64)) >= (remain_len))) || ((((((((*(cmd_desc)).size).wrapping_sub((*(cmd_desc)).length))) as u64)) >= (((remain_len).wrapping_sub((((*(packet)).kmd_cmd_buf_offset) as u64))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (200 as i32), ((b"Invalid kmd cmd buf offset: %d remain_len: %d cmd offset: %d size: %d length: %d\0".as_ptr()) as *const u8), (*(packet)).kmd_cmd_buf_offset, remain_len, (*(cmd_desc)).offset, (*(cmd_desc)).size, (*(cmd_desc)).length);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_rel_kmd_buf;
        }
        { let __old = cpu_addr; let __nv = __old.wrapping_offset(((({ let __a: u32 = (*(cmd_desc)).offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add({ let __a: u32 = (*(packet)).kmd_cmd_buf_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as isize); cpu_addr = __nv; __nv };
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (208 as i32), ((b"total size %d, cmd size: %d, KMD buffer size: %d\0".as_ptr()) as *const u8), (*(cmd_desc)).size, (*(cmd_desc)).length, (((*(cmd_desc)).size).wrapping_sub((*(cmd_desc)).length)));
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_kmd_buffer\0".as_ptr()) as *const u8), (211 as i32), ((b"hdl 0x%x, cmd offset %d, kmd offset %d, addr 0x%pK\0".as_ptr()) as *const u8), (*(cmd_desc)).mem_handle, (*(cmd_desc)).offset, (*(packet)).kmd_cmd_buf_offset, cpu_addr);
 };
}
 };
        (*(kmd_buf)).cpu_addr = cpu_addr;
        (*(kmd_buf)).handle = (*(cmd_desc)).mem_handle;
        (*(kmd_buf)).offset = (((*(cmd_desc)).offset).wrapping_add((*(packet)).kmd_cmd_buf_offset));
        (*(kmd_buf)).size = (((*(cmd_desc)).size).wrapping_sub((*(cmd_desc)).length));
        (*(kmd_buf)).used_bytes = (0 as u32);
        return rc;
    } // label: rel_kmd_buf
    cam_mem_put_cpu_buf((*(cmd_desc)).mem_handle);
    return rc;
    0 as i32
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_dump_patch_info(mut packet: *mut cam_packet, mut iommu_hdl: i32, mut sec_iommu_hdl: i32, mut pf_args: *mut cam_hw_dump_pf_args) {
    let mut patch_desc: *mut cam_patch_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_patch_desc);
    let mut pf_context_info: *mut cam_context_pf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_pf_info);
    let mut iova_addr: u64 = 0 as u64;
    let mut dst_buf_len: u64 = 0 as u64;
    let mut src_buf_size: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut hdl: i32 = 0 as i32;
    let mut cpu_addr: u64 = (0 as u64);
    let mut dst_cpu_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dst_offset: u32 = (0 as u32);
    let mut flags: u32 = 0 as u32;
    let mut buf_fd: u32 = 0 as u32;
    let mut value: u32 = (0 as u32);
    if (!(!(packet).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (242 as i32), ((b"Invalid packet\0".as_ptr()) as *const u8));
 };
        return;
    }
    patch_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).patch_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_patch_desc);
    if !(pf_args).is_null() {
        pf_context_info = (((&raw mut (*(pf_args)).pf_context_info)) as *mut cam_context_pf_info);
        buf_fd = (*((*(pf_args)).pf_smmu_info)).buf_info;
    }
    { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (256 as i32), ((b"Total num of patches : %d\0".as_ptr()) as *const u8), (*(packet)).num_patches);
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_patches))) { break '__kf_loop_1; }
            hdl = (if (((cam_mem_is_secure_buf(((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl)) as i32)) != 0 { sec_iommu_hdl } else { iommu_hdl });
            rc = cam_mem_get_io_buf(((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, hdl, (((&raw mut (iova_addr))) as *mut u64), (((&raw mut (src_buf_size))) as *mut u64), (((&raw mut (flags))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (266 as i32), ((b"unable to get src buf address for hdl 0x%x\0".as_ptr()) as *const u8), hdl);
 };
                return;
            }
            if ((((!(pf_args).is_null()) && (((((((((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl) >> (((16 as i32)) as u32))) as u32)) == (buf_fd))))) && ((((*(pf_context_info)).mem_type) == ((0 as u32))))) {
                (*(pf_context_info)).mem_type = (((2 as i32)) as u32);
                (*(pf_context_info)).patch_idx = ((i) as u32);
                (*(pf_context_info)).buf_hdl = ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl;
                (*(pf_context_info)).offset = ((*(patch_desc).wrapping_offset((i) as isize))).src_offset;
                (*(pf_context_info)).mem_flag = flags;
                (*(pf_context_info)).delta = { (if (((*((*(pf_args)).pf_smmu_info)).iova) > (iova_addr)) { (((*((*(pf_args)).pf_smmu_info)).iova).wrapping_sub(iova_addr)) } else { ((iova_addr).wrapping_sub((*((*(pf_args)).pf_smmu_info)).iova)) }) };
                (*(pf_context_info)).req_id = ((*(packet)).header).request_id;
                (*(pf_context_info)).ctx_found = ((1 as i32)) != 0;
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (285 as i32), ((b"Found PF at patch: %d src buf hdl: 0x%llx\0".as_ptr()) as *const u8), i, ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl);
 };
            }
            rc = cam_mem_get_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl, (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (dst_buf_len))) as *mut u64));
            if ((((((rc) < ((0 as i32)))) || ((!((cpu_addr) != 0))))) || (((dst_buf_len) == ((0 as u64))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (291 as i32), ((b"unable to get dst buf address\0".as_ptr()) as *const u8));
 };
                return;
            }
            dst_offset = ((*(patch_desc).wrapping_offset((i) as isize))).dst_offset;
            if ((((dst_buf_len) < ((4u64)))) || (((((dst_buf_len).wrapping_sub((4u64)))) < (((dst_offset) as u64))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (301 as i32), ((b"Invalid dst buf patch at: %d src buf hdl 0x%llx src_buf address 0x%llx dst_buf_len 0x%zx, dst_offset 0x%x\0".as_ptr()) as *const u8), i, ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, iova_addr, dst_buf_len, dst_offset);
 };
                cam_mem_put_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl);
                return;
            }
            dst_cpu_addr = ((cpu_addr) as *mut u32);
            dst_cpu_addr = (((((dst_cpu_addr) as *mut u8)).wrapping_offset((dst_offset) as isize)) as *mut u32);
            value = (*(dst_cpu_addr));
            { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (315 as i32), ((b"i = %d src_buf 0x%llx src_hdl 0x%x src_buf_with_offset 0x%llx src_size 0x%llx src_flags: %x dst %p dst_offset %u dst_hdl 0x%x value 0x%x\0".as_ptr()) as *const u8), i, iova_addr, ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, ((iova_addr).wrapping_add(((((*(patch_desc).wrapping_offset((i) as isize))).src_offset) as u64))), src_buf_size, flags, dst_cpu_addr, dst_offset, ((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl, value);
 };
            if (!(((*(dst_cpu_addr))) != 0)) {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_packet_util_dump_patch_info\0".as_ptr()) as *const u8), (318 as i32), ((b"Null at dst addr %p\0".as_ptr()) as *const u8), dst_cpu_addr);
 };
            }
            cam_mem_put_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl);
        }
    }
}

// source line 324
unsafe extern "C" fn cam_packet_util_get_patch_iova(mut tbl: *mut cam_patch_unique_src_buf_tbl, mut hdl: i32, mut buf_hdl: u32, mut iova: *mut u64, mut buf_size: *mut u64, mut flags: *mut u32, mut mapped_io_list: *mut list_head) -> i32 {
    let mut idx: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut src_buf_size: u64 = 0 as u64;
    let mut iova_addr: u64 = 0 as u64;
    let mut is_found: bool = ((0 as i32)) != 0;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((50 as i32)))) { break '__kf_loop_1; }
            if ((buf_hdl) == (((((*(tbl).wrapping_offset((idx) as isize))).hdl) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (339 as i32), ((b"Matched entry for src_buf_hdl: 0x%x with src_hdl[%d]: 0x%x\0".as_ptr()) as *const u8), buf_hdl, idx, ((*(tbl).wrapping_offset((idx) as isize))).hdl);
 };
}
 };
                (*(iova)) = ((*(tbl).wrapping_offset((idx) as isize))).iova;
                (*(buf_size)) = ((*(tbl).wrapping_offset((idx) as isize))).buf_size;
                (*(flags)) = ((*(tbl).wrapping_offset((idx) as isize))).flags;
                is_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            } else {
                if ((((((*(tbl).wrapping_offset((idx) as isize))).hdl) == ((0 as i32)))) || (((((*(tbl).wrapping_offset((idx) as isize))).iova) == ((0 as u64))))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (346 as i32), ((b"New src handle detected 0x%x\0".as_ptr()) as *const u8), buf_hdl);
 };
}
 };
                    is_found = ((0 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (352 as i32), ((b"Index: %d is filled with differnt src_hdl: 0x%x\0".as_ptr()) as *const u8), idx, buf_hdl);
 };
}
 };
        }
    }
    if (!(is_found)) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (357 as i32), ((b"src_hdl 0x%x not found in table entries\0".as_ptr()) as *const u8), buf_hdl);
 };
}
 };
        rc = cam_mem_get_io_buf(((buf_hdl) as i32), hdl, (((&raw mut (iova_addr))) as *mut u64), (((&raw mut (src_buf_size))) as *mut u64), flags, mapped_io_list);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (363 as i32), ((b"unable to get iova for src_hdl: 0x%x\0".as_ptr()) as *const u8), buf_hdl);
 };
            return rc;
        }
        if ((((idx) < ((50 as i32)))) && (((((*(tbl).wrapping_offset((idx) as isize))).hdl) == ((0 as i32))))) {
            ((*(tbl).wrapping_offset((idx) as isize))).buf_size = src_buf_size;
            ((*(tbl).wrapping_offset((idx) as isize))).iova = iova_addr;
            ((*(tbl).wrapping_offset((idx) as isize))).hdl = ((buf_hdl) as i32);
            ((*(tbl).wrapping_offset((idx) as isize))).flags = (*(flags));
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_get_patch_iova\0".as_ptr()) as *const u8), (374 as i32), ((b"Updated table index: %d with src_buf_hdl: 0x%x flags: %x\0".as_ptr()) as *const u8), idx, ((*(tbl).wrapping_offset((idx) as isize))).hdl, (*(flags)));
 };
}
 };
        }
        (*(iova)) = iova_addr;
        (*(buf_size)) = src_buf_size;
    }
    return rc;
}

// source line 383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_process_patches(mut packet: *mut cam_packet, mut mapped_io_list: *mut list_head, mut iommu_hdl: i32, mut sec_mmu_hdl: i32, mut exp_mem: bool) -> i32 {
    let mut patch_desc: *mut cam_patch_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_patch_desc);
    let mut iova_addr: u64 = 0 as u64;
    let mut cpu_addr: u64 = (0 as u64);
    let mut temp: u64 = 0 as u64;
    let mut dst_cpu_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut dst_buf_len: u64 = 0 as u64;
    let mut src_buf_size: u64 = 0 as u64;
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut flags: u32 = (0 as u32);
    let mut hdl: i32 = 0 as i32;
    let mut tbl: [cam_patch_unique_src_buf_tbl; 50] = core::mem::zeroed::<[cam_patch_unique_src_buf_tbl; 50]>();
    memset((((((&raw mut (tbl))) as *mut cam_patch_unique_src_buf_tbl)) as *mut core::ffi::c_void), (0 as i32), (1600 as u64));
    patch_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).patch_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_patch_desc);
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (410 as i32), ((b"packet = %pK patch_desc = %pK size = %lu\0".as_ptr()) as *const u8), ((packet) as *mut core::ffi::c_void), ((patch_desc) as *mut core::ffi::c_void), (16u64));
 };
}
 };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_patches))) { break '__kf_loop_1; }
            hdl = (if (((cam_mem_is_secure_buf(((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl)) as i32)) != 0 { sec_mmu_hdl } else { iommu_hdl });
            rc = cam_packet_util_get_patch_iova((((((((&raw mut (tbl))) as *mut cam_patch_unique_src_buf_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_patch_unique_src_buf_tbl), hdl, ((((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl) as u32), (((&raw mut (iova_addr))) as *mut u64), (((&raw mut (src_buf_size))) as *mut u64), (((&raw mut (flags))) as *mut u32), mapped_io_list);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (422 as i32), ((b"get_iova failed for patch[%d], src_buf_hdl: 0x%x: rc: %d\0".as_ptr()) as *const u8), i, ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, rc);
 };
                return rc;
            }
            if ((((((*(patch_desc).wrapping_offset((i) as isize))).src_offset) as u64)) >= (src_buf_size)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (429 as i32), ((b"Invalid src buf patch offset: patch:src_offset: 0x%x, src_buf_size: %zu\0".as_ptr()) as *const u8), ((*(patch_desc).wrapping_offset((i) as isize))).src_offset, src_buf_size);
 };
                return ((22 as i32)).wrapping_neg();
            }
            temp = iova_addr;
            rc = cam_mem_get_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl, (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (dst_buf_len))) as *mut u64));
            if ((((((rc) < ((0 as i32)))) || ((!((cpu_addr) != 0))))) || (((dst_buf_len) == ((0 as u64))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (438 as i32), ((b"unable to get dst buf address\0".as_ptr()) as *const u8));
 };
                return rc;
            }
            dst_cpu_addr = ((cpu_addr) as *mut u32);
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (445 as i32), ((b"i = %d patch info = %x %x %x %x\0".as_ptr()) as *const u8), i, ((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl, ((*(patch_desc).wrapping_offset((i) as isize))).dst_offset, ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, ((*(patch_desc).wrapping_offset((i) as isize))).src_offset);
 };
}
 };
            if ((((dst_buf_len) < ((8u64)))) || (((((dst_buf_len).wrapping_sub((8u64)))) < (((((*(patch_desc).wrapping_offset((i) as isize))).dst_offset) as u64))))) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (451 as i32), ((b"Invalid dst buf patch offset\0".as_ptr()) as *const u8));
 };
                cam_mem_put_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl);
                return ((22 as i32)).wrapping_neg();
            }
            dst_cpu_addr = (((((dst_cpu_addr) as *mut u8)).wrapping_offset((((*(patch_desc).wrapping_offset((i) as isize))).dst_offset) as isize)) as *mut u32);
            { let __old = temp; let __nv = __old.wrapping_add(((((*(patch_desc).wrapping_offset((i) as isize))).src_offset) as u64)); temp = __nv; __nv };
            if (((((exp_mem) as i32)) != 0) && ((((cam_smmu_is_expanded_memory()) as i32)) != 0)) {
                if (((((flags) & ((((2048 as i32)) as u32)))) != 0) || ((((flags) & ((((64 as i32)) as u32)))) != 0)) {
                    (*(dst_cpu_addr)) = ((temp) as u32);
                } else {
                    if (((temp) & ((((255 as i32)) as u64)))) != 0 {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (468 as i32), ((b"Buffer address 0x%lx not aligned to 256bytes\0".as_ptr()) as *const u8), temp);
 };
                    }
                    (*(dst_cpu_addr)) = ((((temp) >> (((8 as i32)) as u32))) as u32);
                }
            } else {
                (*(dst_cpu_addr)) = ((temp) as u32);
            }
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_process_patches\0".as_ptr()) as *const u8), (481 as i32), ((b"patch is done for dst %pK with base iova 0x%lx final iova 0x%lx patched value 0x%x, shared=%s, cmd=%s, HwAndCDM %s\0".as_ptr()) as *const u8), dst_cpu_addr, iova_addr, temp, (*(dst_cpu_addr)), (if (((flags) & ((((2048 as i32)) as u32)))) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((flags) & ((((64 as i32)) as u32)))) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }), (if (((flags) & ((((65536 as i32)) as u32)))) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
            cam_mem_put_cpu_buf(((*(patch_desc).wrapping_offset((i) as isize))).dst_buf_hdl);
        }
    }
    return rc;
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_dump_io_bufs(mut packet: *mut cam_packet, mut iommu_hdl: i32, mut sec_mmu_hdl: i32, mut pf_args: *mut cam_hw_dump_pf_args, mut res_id_support: bool) {
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut pf_context_info: *mut cam_context_pf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_pf_info);
    let mut mmu_hdl: i32 = 0 as i32;
    let mut buf_fd: i32 = 0 as i32;
    let mut iova_addr: u64 = 0 as u64;
    let mut src_buf_size: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut resource_type: u32 = 0 as u32;
    if (!(!(packet).is_null())) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (501 as i32), ((b"Invalid packet\0".as_ptr()) as *const u8));
 };
        return;
    }
    io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u32)).wrapping_offset(({ let __a: u32 = (*(packet)).io_configs_offset; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize)) as *mut cam_buf_io_cfg);
    buf_fd = (((*((*(pf_args)).pf_smmu_info)).buf_info) as i32);
    pf_context_info = (((&raw mut (*(pf_args)).pf_context_info)) as *mut cam_context_pf_info);
    resource_type = (*(pf_context_info)).resource_type;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if (((((res_id_support) as i32)) != 0) && (((((*(io_cfg).wrapping_offset((i) as isize))).resource_type) != ((*(pf_context_info)).resource_type)))) {
                continue '__kf_loop_1;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize))) != 0)) {
                        break '__kf_loop_2;
                    }
                    { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (525 as i32), ((b"port: 0x%x f: %u format: %d dir %d\0".as_ptr()) as *const u8), ((*(io_cfg).wrapping_offset((i) as isize))).resource_type, ((*(io_cfg).wrapping_offset((i) as isize))).fence, ((*(io_cfg).wrapping_offset((i) as isize))).format, ((*(io_cfg).wrapping_offset((i) as isize))).direction);
 };
                    mmu_hdl = (if (((cam_mem_is_secure_buf((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)))) as i32)) != 0 { sec_mmu_hdl } else { iommu_hdl });
                    rc = cam_mem_get_io_buf((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), mmu_hdl, (((&raw mut (iova_addr))) as *mut u64), (((&raw mut (src_buf_size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (535 as i32), ((b"get src buf address fail mem_handle 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)));
 };
                        continue '__kf_loop_2;
                    }
                    if (((((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize))) >> (((16 as i32)) as u32))) == (buf_fd)) {
                        (*(pf_context_info)).mem_type = (((1 as i32)) as u32);
                        (*(pf_context_info)).buf_hdl = (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize));
                        (*(pf_context_info)).offset = (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).offsets)) as *mut u32)).wrapping_offset((j) as isize));
                        (*(pf_context_info)).resource_type = ((*(io_cfg).wrapping_offset((i) as isize))).resource_type;
                        (*(pf_context_info)).delta = { (if (((*((*(pf_args)).pf_smmu_info)).iova) > (iova_addr)) { (((*((*(pf_args)).pf_smmu_info)).iova).wrapping_sub(iova_addr)) } else { ((iova_addr).wrapping_sub((*((*(pf_args)).pf_smmu_info)).iova)) }) };
                        (*(pf_context_info)).req_id = ((*(packet)).header).request_id;
                        (*(pf_context_info)).ctx_found = ((1 as i32)) != 0;
                        resource_type = (*(pf_context_info)).resource_type;
                        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (555 as i32), ((b"Found PF at port: 0x%x mem 0x%x fd: %d plane id: %d delta: %llu\0".as_ptr()) as *const u8), ((*(io_cfg).wrapping_offset((i) as isize))).resource_type, (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), buf_fd, j, (*(pf_context_info)).delta);
 };
                    }
                    { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (565 as i32), ((b"pln %d w %d h %d s %u size %zu addr 0x%llx end_addr 0x%llx offset %u memh 0x%x\0".as_ptr()) as *const u8), j, ((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).planes)) as *mut cam_plane_cfg)).wrapping_offset((j) as isize))).width, ((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).planes)) as *mut cam_plane_cfg)).wrapping_offset((j) as isize))).height, ((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).planes)) as *mut cam_plane_cfg)).wrapping_offset((j) as isize))).plane_stride, src_buf_size, iova_addr, ((iova_addr).wrapping_add(src_buf_size)), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).offsets)) as *mut u32)).wrapping_offset((j) as isize)), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)));
 };
                }
            }
            if res_id_support {
                return;
            }
        }
    }
    if res_id_support {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_dump_io_bufs\0".as_ptr()) as *const u8), (575 as i32), ((b"getting io port for mid resource id failed req id: %llu res id: 0x%x\0".as_ptr()) as *const u8), ((*(packet)).header).request_id, resource_type);
 };
    }
}

// source line 579
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_process_generic_blob(mut length: u32, mut blob_ptr: *mut u32, mut blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, mut user_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut blob_type: u32 = 0 as u32;
    let mut blob_size: u32 = 0 as u32;
    let mut blob_block_size: u32 = 0 as u32;
    let mut len_read: u32 = 0 as u32;
    '__lbl_end: {
        rc = (0 as i32);
        len_read = (0 as u32);
        '__kf_loop_1: while ((((((len_read) as u64)).wrapping_add((4u64)))) < (((length) as u64))) {
            blob_type = (((*(blob_ptr))) & ((((255 as i32)) as u32)));
            blob_size = (((((*(blob_ptr))) & ((4294967040 as u32)))) >> (((8 as i32)) as u32));
            if (!((blob_size) != 0)) {
                break '__lbl_end;
            }
            blob_block_size = (((((4u64)).wrapping_add((({ let __a: u64 = ((((((blob_size) as u64)).wrapping_add((4u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((4u64)))))) as u32);
            { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_process_generic_blob\0".as_ptr()) as *const u8), (604 as i32), ((b"Blob type=%d size=%d block_size=%d len_read=%d total=%d\0".as_ptr()) as *const u8), blob_type, blob_size, blob_block_size, len_read, length);
 };
}
 };
            if ((((len_read).wrapping_add(blob_block_size))) > (length)) {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_blob\0".as_ptr()) as *const u8), (609 as i32), ((b"Invalid Blob %d %d %d %d\0".as_ptr()) as *const u8), blob_type, blob_size, len_read, length);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            { let __old = len_read; let __nv = __old.wrapping_add(blob_block_size); len_read = __nv; __nv };
            rc = ((blob_handler_cb).unwrap_unchecked())(user_data, blob_type, blob_size, (((blob_ptr).wrapping_offset(((1 as i32)) as isize)) as *mut u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_blob\0".as_ptr()) as *const u8), (620 as i32), ((b"Error in handling blob type %d %d\0".as_ptr()) as *const u8), blob_type, blob_size);
 };
                break '__lbl_end;
            }
            { let __old = blob_ptr; let __nv = __old.wrapping_offset(({ let __a: u64 = ((blob_block_size) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize); blob_ptr = __nv; __nv };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 630
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_packet_util_process_generic_cmd_buffer(mut cmd_buf: *mut cam_cmd_buf_desc, mut blob_handler_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32, *mut u8) -> i32>, mut user_data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cpu_addr: u64 = 0 as u64;
    let mut buf_size: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut blob_size: u64 = 0 as u64;
    let mut blob_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut blob_ptr_u: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_put_cpu_buf: {
        rc = (0 as i32);
        cpu_addr = (0 as u64);
        remain_len = (0 as u64);
        if (((!(!(cmd_buf).is_null()))) || ((!((blob_handler_cb).is_some())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (641 as i32), ((b"Invalid args %pK %pK\0".as_ptr()) as *const u8), cmd_buf, blob_handler_cb);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!(((*(cmd_buf)).length) != 0))) || ((!(((*(cmd_buf)).size) != 0)))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (647 as i32), ((b"Invalid cmd buf size %d %d\0".as_ptr()) as *const u8), (*(cmd_buf)).length, (*(cmd_buf)).size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_mem_get_cpu_buf((*(cmd_buf)).mem_handle, (((&raw mut (cpu_addr))) as *mut u64), (((&raw mut (buf_size))) as *mut u64));
        if (((((rc) != 0) || ((!((cpu_addr) != 0))))) || (((buf_size) == ((0 as u64))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (654 as i32), ((b"Failed in Get cpu addr, rc=%d, cpu_addr=%pK\0".as_ptr()) as *const u8), rc, ((cpu_addr) as *mut core::ffi::c_void));
 };
            return rc;
        }
        remain_len = buf_size;
        if ((((buf_size) < ((4u64)))) || ((((((*(cmd_buf)).offset) as u64)) > (((buf_size).wrapping_sub((4u64))))))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (662 as i32), ((b"Invalid offset for cmd buf: %zu\0".as_ptr()) as *const u8), (((*(cmd_buf)).offset) as u64));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        { let __old = remain_len; let __nv = __old.wrapping_sub((((*(cmd_buf)).offset) as u64)); remain_len = __nv; __nv };
        blob_ptr_u = (((((cpu_addr) as *mut u8)).wrapping_offset(((*(cmd_buf)).offset) as isize)) as *mut u32);
        blob_size = (((*(cmd_buf)).length) as u64);
        if ((blob_size) <= (remain_len)) {
            rc = cam_common_mem_kdup((((((&raw mut (blob_ptr))) as *mut *mut u32)) as *mut *mut core::ffi::c_void), ((blob_ptr_u) as *mut core::ffi::c_void), blob_size);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (675 as i32), ((b"Alloc and copy blob buffer failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_put_cpu_buf;
            }
        } else {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (679 as i32), ((b"Invalid blob size %u\0".as_ptr()) as *const u8), blob_size);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_cpu_buf;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (686 as i32), ((b"GenericCmdBuffer cpuaddr=%pK, blobptr=%pK, len=%d\0".as_ptr()) as *const u8), ((cpu_addr) as *mut core::ffi::c_void), ((blob_ptr) as *mut core::ffi::c_void), blob_size);
 };
}
 };
        rc = cam_packet_util_process_generic_blob(((blob_size) as u32), blob_ptr, blob_handler_cb, user_data);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_packet_util_process_generic_cmd_buffer\0".as_ptr()) as *const u8), (692 as i32), ((b"Error in parse of blob type blob data %d\0".as_ptr()) as *const u8), rc);
 };
        }
        cam_common_mem_free(((blob_ptr) as *mut core::ffi::c_void));
    } // label: put_cpu_buf
    cam_mem_put_cpu_buf((*(cmd_buf)).mem_handle);
    return rc;
    0 as i32
}

// source line 700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_retrieve_buffers_from_packet(mut packet: *mut cam_packet, mut iommu_hdl: i32, mut out_res_id: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut io_addr: [u64; 3] = core::mem::zeroed::<[u64; 3]>();
    let mut size: u64 = 0 as u64;
    if (((!(!(packet).is_null()))) || (((iommu_hdl) < ((0 as i32))))) {
        { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_retrieve_buffers_from_packet\0".as_ptr()) as *const u8), (709 as i32), ((b"Invalid params packet %pK iommu_hdl: %d\0".as_ptr()) as *const u8), packet, iommu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_retrieve_buffers_from_packet\0".as_ptr()) as *const u8), (713 as i32), ((b"Retrieving output buffer corresponding to res: 0x%x\0".as_ptr()) as *const u8), out_res_id);
 };
}
 };
    io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
            if ((((((*(io_cfg).wrapping_offset((i) as isize))).direction) != ((((2 as i32)) as u32)))) || (((((*(io_cfg).wrapping_offset((i) as isize))).resource_type) != (((out_res_id) as u32))))) {
                continue '__kf_loop_1;
            }
            memset((((((&raw mut (io_addr))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (24u64));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                    if (!(((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize))) != 0)) {
                        break '__kf_loop_2;
                    }
                    rc = cam_mem_get_io_buf((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), iommu_hdl, (((((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((j) as isize))) as *mut u64), (((&raw mut (size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_retrieve_buffers_from_packet\0".as_ptr()) as *const u8), (729 as i32), ((b"no io addr for plane%d\0".as_ptr()) as *const u8), j);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        return rc;
                    }
                    if ((((*((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((j) as isize))) >> (((32 as i32)) as u32))) != 0 {
                        { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_retrieve_buffers_from_packet\0".as_ptr()) as *const u8), (737 as i32), ((b"Invalid address, presil mapped address should be 32 bit\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        return rc;
                    }
                    { cam_print_log((3 as i32), (27 as i32), (3 as i32), ((b"cam_presil_retrieve_buffers_from_packet\0".as_ptr()) as *const u8), (745 as i32), ((b"Retrieving IO CFG buffer:%d addr: 0x%x offset 0x%x res_id: 0x%x\0".as_ptr()) as *const u8), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), (*((((&raw mut (io_addr))) as *mut u64)).wrapping_offset((j) as isize)), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).offsets)) as *mut u32)).wrapping_offset((j) as isize)), ((*(io_cfg).wrapping_offset((i) as isize))).resource_type);
 };
                    cam_mem_mgr_retrieve_buffer_from_presil((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), ((size) as u32), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).offsets)) as *mut u32)).wrapping_offset((j) as isize)), iommu_hdl);
                }
            }
        }
    }
    return rc;
}

// source line 754
unsafe extern "C" fn cam_presil_add_unique_buf_hdl_to_list(mut buf_hdl: i32, mut hdl_list: *mut i32, mut num_hdls: *mut i32, mut max_handles: i32) {
    let mut k: i32 = 0 as i32;
    let mut hdl_found: bool = ((0 as i32)) != 0;
    if (!((buf_hdl) != 0)) {
        return;
    }
    if (((*(num_hdls))) >= (max_handles)) {
        { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_add_unique_buf_hdl_to_list\0".as_ptr()) as *const u8), (765 as i32), ((b"Failed to add entry num_hdls: %d max_handles:%d\0".as_ptr()) as *const u8), (*(num_hdls)), max_handles);
 };
        return;
    }
    {
        k = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < ((*(num_hdls))))) { break '__kf_loop_1; }
            if (((*(hdl_list).wrapping_offset((k) as isize))) == (buf_hdl)) {
                hdl_found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(hdl_found)) {
        (*(hdl_list).wrapping_offset(({ let __lp = (num_hdls) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = buf_hdl;
    }
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_send_buffers_from_packet(mut packet: *mut cam_packet, mut img_iommu_hdl: i32, mut cdm_iommu_hdl: i32) -> i32 {
    let mut io_cfg: *mut cam_buf_io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
    let mut cmd_desc: *mut cam_cmd_buf_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
    let mut patch_desc: *mut cam_patch_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_patch_desc);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut unique_img_buffers: [i32; 50] = core::mem::zeroed::<[i32; 50]>();
    let mut unique_cmd_buffers: [i32; 50] = core::mem::zeroed::<[i32; 50]>();
    let mut num_img_handles: i32 = 0 as i32;
    let mut num_cmd_handles: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_send_cmd_buffers: {
            io_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_buf_io_cfg);
            cmd_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cmd_buf_desc);
            patch_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_patch_desc);
            rc = (0 as i32);
            unique_img_buffers = { let mut __init: [i32; 50] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
            unique_cmd_buffers = { let mut __init: [i32; 50] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
            num_img_handles = (0 as i32);
            num_cmd_handles = (0 as i32);
            if (!(!(packet).is_null())) {
                { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (792 as i32), ((b"Packet is NULL\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            if ((img_iommu_hdl) == (((1 as i32)).wrapping_neg())) {
                break '__lbl_send_cmd_buffers;
            }
            io_cfg = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(packet)).io_configs_offset) as isize)) as *mut cam_buf_io_cfg);
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(packet)).num_io_configs))) { break '__kf_loop_1; }
                    if ((((*(io_cfg).wrapping_offset((i) as isize))).direction) == ((((2 as i32)) as u32))) {
                        continue '__kf_loop_1;
                    }
                    {
                        j = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((3 as i32)))) { break '__kf_loop_2; }
                            if (!(((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize))) != 0)) {
                                break '__kf_loop_2;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (811 as i32), ((b"Adding IO CFG buffer:%d\0".as_ptr()) as *const u8), (*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)));
 };
}
 };
                            cam_presil_add_unique_buf_hdl_to_list((*((((&raw mut ((*(io_cfg).wrapping_offset((i) as isize))).mem_handle)) as *mut i32)).wrapping_offset((j) as isize)), (((&raw mut (unique_img_buffers))) as *mut i32), (((&raw mut (num_img_handles))) as *mut i32), (50 as i32));
                        }
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_img_handles))) { break '__kf_loop_3; }
                    { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (819 as i32), ((b"Sending Image buffer i:%d mem_handle:%d\0".as_ptr()) as *const u8), i, (*((((&raw mut (unique_img_buffers))) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
                    rc = cam_mem_mgr_send_buffer_to_presil(img_iommu_hdl, (*((((&raw mut (unique_img_buffers))) as *mut i32)).wrapping_offset((i) as isize)));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (824 as i32), ((b"Failed to send buffer i:%d mem_handle:%d rc:%d\0".as_ptr()) as *const u8), i, (*((((&raw mut (unique_img_buffers))) as *mut i32)).wrapping_offset((i) as isize)), rc);
 };
                        return rc;
                    }
                }
            }
        } // label: send_cmd_buffers
        if ((cdm_iommu_hdl) == (((1 as i32)).wrapping_neg())) {
            break '__lbl_end;
        }
        cmd_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(packet)).cmd_buf_offset) as isize)) as *mut cam_cmd_buf_desc);
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(packet)).num_cmd_buf))) { break '__kf_loop_4; }
                rc = cam_packet_util_validate_cmd_desc(((((cmd_desc).wrapping_offset((i) as isize))) as *mut cam_cmd_buf_desc));
                if (rc) != 0 {
                    return rc;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (842 as i32), ((b"Adding CMD buffer:%d\0".as_ptr()) as *const u8), ((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle);
 };
}
 };
                cam_presil_add_unique_buf_hdl_to_list(((*(cmd_desc).wrapping_offset((i) as isize))).mem_handle, (((&raw mut (unique_cmd_buffers))) as *mut i32), (((&raw mut (num_cmd_handles))) as *mut i32), (50 as i32));
            }
        }
        patch_desc = (((((((cam_packet::__fld_ptr_payload_flex(((packet) as *mut cam_packet))) as *mut [u64; 0])) as *mut u8)).wrapping_offset(((*(packet)).patch_offset) as isize)) as *mut cam_patch_desc);
        {
            i = (0 as i32);
            let mut __kf_first_5: bool = true;
            '__kf_loop_5: loop {
                if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(packet)).num_patches))) { break '__kf_loop_5; }
                { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (851 as i32), ((b"Adding Patch src buffer:%d\0".as_ptr()) as *const u8), ((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl);
 };
}
 };
                cam_presil_add_unique_buf_hdl_to_list(((*(patch_desc).wrapping_offset((i) as isize))).src_buf_hdl, (((&raw mut (unique_cmd_buffers))) as *mut i32), (((&raw mut (num_cmd_handles))) as *mut i32), (50 as i32));
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_6: bool = true;
            '__kf_loop_6: loop {
                if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_cmd_handles))) { break '__kf_loop_6; }
                { if core::hint::unlikely((((((debug_mdl) & ((134217728 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (27 as i32), (4 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (858 as i32), ((b"Sending Command buffer i:%d mem_handle:%d\0".as_ptr()) as *const u8), i, (*((((&raw mut (unique_cmd_buffers))) as *mut i32)).wrapping_offset((i) as isize)));
 };
}
 };
                rc = cam_mem_mgr_send_buffer_to_presil(cdm_iommu_hdl, (*((((&raw mut (unique_cmd_buffers))) as *mut i32)).wrapping_offset((i) as isize)));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (27 as i32), (1 as i32), ((b"cam_presil_send_buffers_from_packet\0".as_ptr()) as *const u8), (863 as i32), ((b"Failed to send buffer i:%d mem_handle:%d rc:%d\0".as_ptr()) as *const u8), i, (*((((&raw mut (unique_cmd_buffers))) as *mut i32)).wrapping_offset((i) as isize)), rc);
 };
                    return rc;
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

