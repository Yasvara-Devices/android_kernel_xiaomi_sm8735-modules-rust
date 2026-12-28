// ===========================================================================
// LAYER 1: Module Core Logic — cam_smmu_api
// Source: qcom/opensource/camera-kernel/drivers/cam_smmu/cam_smmu_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t18_trace_cam_log_event"]
    fn trace_cam_log_event(string1: *const u8, string2: *const u8, val1: u64, val2: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_num_pf_handled: i32 = (1 as i32);
    pub static __param_str_g_num_pf_handled: [u8; 17] = [103u8, 95u8, 110u8, 117u8, 109u8, 95u8, 112u8, 102u8, 95u8, 104u8, 97u8, 110u8, 100u8, 108u8, 101u8, 100u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_g_num_pf_handled: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_g_num_pf_handled))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_int))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (g_num_pf_handled))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut icp_fw: *mut cam_fw_alloc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_fw_alloc_info);
    #[unsafe(no_mangle)]
    pub static mut buf_tracking_pool: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    pub static msm_cam_smmu_dt_match: [of_device_id; 4] = unsafe { { let mut __init: [of_device_id; 4] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 109u8;
__init[0].compatible[6] = 115u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 99u8;
__init[0].compatible[10] = 97u8;
__init[0].compatible[11] = 109u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 115u8;
__init[0].compatible[14] = 109u8;
__init[0].compatible[15] = 109u8;
__init[0].compatible[16] = 117u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 109u8;
__init[1].compatible[6] = 115u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 99u8;
__init[1].compatible[10] = 97u8;
__init[1].compatible[11] = 109u8;
__init[1].compatible[12] = 45u8;
__init[1].compatible[13] = 115u8;
__init[1].compatible[14] = 109u8;
__init[1].compatible[15] = 109u8;
__init[1].compatible[16] = 117u8;
__init[1].compatible[17] = 45u8;
__init[1].compatible[18] = 99u8;
__init[1].compatible[19] = 98u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 109u8;
__init[2].compatible[6] = 115u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 45u8;
__init[2].compatible[9] = 99u8;
__init[2].compatible[10] = 97u8;
__init[2].compatible[11] = 109u8;
__init[2].compatible[12] = 45u8;
__init[2].compatible[13] = 115u8;
__init[2].compatible[14] = 109u8;
__init[2].compatible[15] = 109u8;
__init[2].compatible[16] = 117u8;
__init[2].compatible[17] = 45u8;
__init[2].compatible[18] = 102u8;
__init[2].compatible[19] = 119u8;
__init[2].compatible[20] = 45u8;
__init[2].compatible[21] = 100u8;
__init[2].compatible[22] = 101u8;
__init[2].compatible[23] = 118u8;
__init } };
    pub static mut iommu_cb_set: cam_iommu_cb_set = unsafe { core::mem::zeroed() };
    pub static cam_smmu_fatal_pf_mask: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_smmu_fatal_pf_mask_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_smmu_fw_dev_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_smmu_fw_dev_component_bind);
__init.unbind = Some(cam_smmu_fw_dev_component_unbind);
__init } };
    pub static cam_smmu_cb_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_smmu_cb_component_bind);
__init.unbind = Some(cam_smmu_cb_component_unbind);
__init } };
    pub static cam_smmu_cb_qsmmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_smmu_cb_qsmmu_component_bind);
__init.unbind = Some(cam_smmu_cb_qsmmu_component_unbind);
__init } };
    pub static cam_smmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_smmu_component_bind);
__init.unbind = Some(cam_smmu_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_smmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_smmu_probe);
__init.remove = Some(cam_smmu_remove);
__init.driver.name = ((b"msm_cam_smmu\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (msm_cam_smmu_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_num_pf_handled;
use __globals::__param_str_g_num_pf_handled;
use __globals::__param_g_num_pf_handled;
pub use __globals::icp_fw;
pub use __globals::buf_tracking_pool;
use __globals::msm_cam_smmu_dt_match;
use __globals::iommu_cb_set;
use __globals::cam_smmu_fatal_pf_mask;
use __globals::cam_smmu_fw_dev_component_ops;
use __globals::cam_smmu_cb_component_ops;
use __globals::cam_smmu_cb_qsmmu_component_ops;
use __globals::cam_smmu_component_ops;
pub use __globals::cam_smmu_driver;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_alloc_firmware: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_alloc_firmware ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_dealloc_firmware: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_dealloc_firmware ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_map_phy_mem_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_map_phy_mem_region ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_unmap_phy_mem_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_unmap_phy_mem_region ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_get_region_info: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_get_region_info ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_reserve_buf_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_reserve_buf_region ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_release_buf_region: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_release_buf_region ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_buffer_tracker_putref: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_buffer_tracker_putref ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_get_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_get_handle ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_ops: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_ops ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_map_stage2_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_map_stage2_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_unmap_stage2_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_unmap_stage2_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_map_user_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_map_user_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_map_kernel_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_map_kernel_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_get_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_get_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_get_stage2_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_get_stage2_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_unmap_user_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_unmap_user_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_unmap_kernel_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_unmap_kernel_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_put_iova: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_put_iova ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_smmu_destroy_handle: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_smmu_destroy_handle ; .previous");

// source line 405
unsafe extern "C" fn cam_smmu_update_monitor_array(mut cb_info: *mut cam_context_bank_info, mut is_map: bool, mut mapping_info: *mut cam_dma_buff_info) {
    let mut iterator: i32 = 0 as i32;
    div_u64_rem(((atomic64_add_return((((1 as i32)) as i64), (((&raw mut (*(cb_info)).monitor_head)) as *mut atomic64_t))) as u64), (((100 as i32)) as u32), (((((&raw mut (iterator))) as *mut i32)) as *mut u32));
    ktime_get_real_ts64((((&raw mut ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).timestamp)) as *mut timespec64));
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).is_map = is_map;
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).ion_fd = (*(mapping_info)).ion_fd;
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).i_ino = (*(mapping_info)).i_ino;
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).paddr = (*(mapping_info)).paddr;
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).len = (*(mapping_info)).len;
    ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((iterator) as isize))).region_id = (*(mapping_info)).region_id;
}

// source line 424
unsafe extern "C" fn cam_smmu_dump_monitor_array(mut cb_info: *mut cam_context_bank_info) {
    let mut i: i32 = (0 as i32);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    state_head = atomic64_read((((((&raw mut (*(cb_info)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        return;
    } else {
        if ((state_head) < ((((100 as i32)) as i64))) {
            num_entries = ((state_head) as u32);
            oldest_entry = (0 as u32);
        } else {
            num_entries = (((100 as i32)) as u32);
            div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((100 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_dump_monitor_array\0".as_ptr()) as *const u8), (447 as i32), ((b"========Dumping monitor information for cb %s===========\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    index = oldest_entry;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            { let mut tmp: u64 = (((((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = (((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
            { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_dump_monitor_array\0".as_ptr()) as *const u8), (466 as i32), ((b"**** %llu:%llu:%llu.%llu : Index[%d] [%s] : ion_fd=%d i_ino=%lu start=0x%llx end=0x%llx len=%zu region=%d\0".as_ptr()) as *const u8), hrs, min, sec, ms, index, (if (((((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).is_map) as i32)) != 0 { ((b"MAP\0".as_ptr()) as *mut u8) } else { ((b"UNMAP\0".as_ptr()) as *mut u8) }), ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).ion_fd, ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).i_ino, ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).paddr, ((((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).paddr).wrapping_add(((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).len)), ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).len, ((*((((&raw mut (*(cb_info)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))).region_id);
 };
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_need_shared_buffer_padding() -> bool {
    return (iommu_cb_set).need_shared_buffer_padding;
}

// source line 477
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_is_expanded_memory() -> bool {
    return (iommu_cb_set).is_expanded_memory;
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_need_force_alloc_cached(mut force_alloc_cached: *mut bool) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut curr_mode: u32 = (0 as u32);
    let mut final_mode: u32 = (0 as u32);
    let mut validate: bool = ((0 as i32)) != 0;
    if (!(!(force_alloc_cached).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (489 as i32), ((b"Invalid arg\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (494 as i32), ((b"force_cache_allocs=%d\0".as_ptr()) as *const u8), (((iommu_cb_set).force_cache_allocs) as i32));
 };
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
                continue '__kf_loop_1;
            }
            curr_mode = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).coherency_mode;
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (542 as i32), ((b"[%s] : curr_mode=%d\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), curr_mode);
 };
}
 };
            if ((curr_mode) == ((0 as u32))) {
                if (iommu_cb_set).force_cache_allocs {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (548 as i32), ((b"[%s] Can't force alloc cache with no coherency\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                if ((curr_mode) == ((((1 as i32)) as u32))) {
                    if (!((iommu_cb_set).force_cache_allocs)) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (555 as i32), ((b"[%s] Must force cache allocs for dma coherent device\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            if validate {
                if ((curr_mode) != (final_mode)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_need_force_alloc_cached\0".as_ptr()) as *const u8), (565 as i32), ((b"[%s] CBs having different coherency modes final=%d, curr=%d\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), final_mode, curr_mode);
 };
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                validate = ((1 as i32)) != 0;
                final_mode = curr_mode;
            }
        }
    }
    (*(force_alloc_cached)) = (iommu_cb_set).force_cache_allocs;
    return (0 as i32);
}

// source line 587
unsafe extern "C" fn cam_smmu_find_subregion(mut subregion_id: u32, mut subregions: *mut cam_smmu_subregion_info) -> *mut cam_smmu_subregion_info {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((*(subregions).wrapping_offset((i) as isize))).subregion_id) == (subregion_id)) {
                return ((((subregions).wrapping_offset((i) as isize))) as *mut cam_smmu_subregion_info);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
}

// source line 601
unsafe extern "C" fn cam_smmu_validate_nested_region_idx(mut cb_info: *mut cam_context_bank_info, mut nested_reg_idx: *mut i32, mut region_id: i32) -> i32 {
    '__lbl_err: {
        match ((region_id) as i128) {
            0 => '__kf_sw_1: {
                if (((*(nested_reg_idx))) > (((((*(cb_info)).firmware_info).num_regions).wrapping_sub((1 as i32))))) {
                    break '__lbl_err;
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if (((*(nested_reg_idx))) > (((((*(cb_info)).shared_info).num_regions).wrapping_sub((1 as i32))))) {
                    break '__lbl_err;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (((*(nested_reg_idx))) > (((((*(cb_info)).fwuncached_region).num_regions).wrapping_sub((1 as i32))))) {
                    break '__lbl_err;
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                if (((*(nested_reg_idx))) > (((((*(cb_info)).device_region).num_regions).wrapping_sub((1 as i32))))) {
                    (*(nested_reg_idx)) = (0 as i32);
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (((*(nested_reg_idx))) > (((((*(cb_info)).io_info).num_regions).wrapping_sub((1 as i32))))) {
                    (*(nested_reg_idx)) = (0 as i32);
                }
                break '__kf_sw_1;
            },
            5 | 4 | 2 => '__kf_sw_1: {
                (*(nested_reg_idx)) = (0 as i32);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_validate_nested_region_idx\0".as_ptr()) as *const u8), (643 as i32), ((b"Invalid region id=%u on cb=%s to get nested region index\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
                break '__kf_sw_1;
            },
        }
        return (0 as i32);
    } // label: err
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_validate_nested_region_idx\0".as_ptr()) as *const u8), (652 as i32), ((b"Nested region idx=%d exceeds max regions=%d for region_id=%d in cb=%s\0".as_ptr()) as *const u8), nested_reg_idx, ((*(cb_info)).shared_info).num_regions, region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 656
#[inline(always)]
unsafe extern "C" fn cam_smmu_get_multiregion_client_dev_idx(mut cb_info: *mut cam_context_bank_info, mut multi_client_device_idx: i32, mut region_id: i32, mut region_idx: *mut i32) -> i32 {
    (*(region_idx)) = (0 as i32);
    if ((((*(cb_info)).num_multi_regions) != 0) && ((multi_client_device_idx) != 0)) {
        (*(region_idx)) = multi_client_device_idx;
        return cam_smmu_validate_nested_region_idx(cb_info, region_idx, region_id);
    }
    return (0 as i32);
}

// source line 678
unsafe extern "C" fn cam_smmu_page_fault_work(mut work: *mut work_struct) {
    let mut j: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut payload: *mut cam_smmu_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_work_payload);
    let mut buf_info: u32 = (0 as u32);
    let mut pf_info: cam_smmu_pf_info = core::mem::zeroed::<cam_smmu_pf_info>();
    let mut in_map: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex));
    if (list_empty((((((&raw mut (iommu_cb_set).payload_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_page_fault_work\0".as_ptr()) as *const u8), (689 as i32), ((b"Payload list empty\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex));
        return;
    }
    payload = { {
}
((((((((*((((&raw mut (iommu_cb_set).payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_work_payload) };
    list_del((((&raw mut (*(payload)).list)) as *mut list_head));
    mutex_unlock((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex));
    cam_check_iommu_faults((*(payload)).domain, (((&raw mut (pf_info))) as *mut cam_smmu_pf_info));
    idx = (*(payload)).idx;
    if ((*(payload)).iova) != 0 {
        buf_info = cam_smmu_find_closest_mapping(idx, (((*(payload)).iova) as *mut core::ffi::c_void), (((&raw mut (in_map))) as *mut bool));
    }
    if ((buf_info) != ((0 as u32))) {
        { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_page_fault_work\0".as_ptr()) as *const u8), (709 as i32), ((b"closest buf 0x%x idx %d\0".as_ptr()) as *const u8), buf_info, idx);
 };
    }
    (pf_info).domain = (*(payload)).domain;
    (pf_info).dev = (*(payload)).dev;
    (pf_info).iova = (*(payload)).iova;
    (pf_info).flags = (*(payload)).flags;
    (pf_info).buf_info = buf_info;
    (pf_info).is_secure = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure;
    (pf_info).in_map_region = in_map;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((j) as isize))).is_some() {
                (pf_info).token = (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((j) as isize));
                (((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((j) as isize))).unwrap_unchecked())((((&raw mut (pf_info))) as *mut cam_smmu_pf_info));
            }
        }
    }
    cam_smmu_dump_cb_info(idx);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((payload) as *const core::ffi::c_void)); } } else { { kvfree(((payload) as *const core::ffi::c_void)); } });
}

// source line 729
unsafe extern "C" fn cam_smmu_dump_cb_info(mut idx: i32) {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut mapping_temp: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut shared_reg_len: u64 = (0 as u64);
    let mut io_reg_len: u64 = (0 as u64);
    let mut shared_free_len: u64 = (0 as u64);
    let mut io_free_len: u64 = (0 as u64);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = 0 as i32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut current_ts: timespec64 = core::mem::zeroed::<timespec64>();
    let mut cb_info: *mut cam_context_bank_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
    if ((*(cb_info)).shared_support) != 0 {
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (((*(cb_info)).shared_info).num_regions))) { break '__kf_loop_1; }
                nested_reg_info = (((((((&raw mut ((*(cb_info)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((j) as isize))) as *mut cam_smmu_nested_region_info);
                { let __old = shared_reg_len; let __nv = __old.wrapping_add(((*(nested_reg_info)).region_info).iova_len); shared_reg_len = __nv; __nv };
            }
        }
        shared_free_len = ((shared_reg_len).wrapping_sub((*(cb_info)).shared_mapping_size));
    }
    if ((*(cb_info)).io_support) != 0 {
        {
            j = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < (((*(cb_info)).io_info).num_regions))) { break '__kf_loop_2; }
                nested_reg_info = (((((((&raw mut ((*(cb_info)).io_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((j) as isize))) as *mut cam_smmu_nested_region_info);
                { let __old = io_reg_len; let __nv = __old.wrapping_add(((*(nested_reg_info)).region_info).iova_len); io_reg_len = __nv; __nv };
            }
        }
        io_free_len = ((io_reg_len).wrapping_sub((*(cb_info)).io_mapping_size));
    }
    ktime_get_real_ts64((((&raw mut (current_ts))) as *mut timespec64));
    { let mut tmp: u64 = (((current_ts).tv_sec) as u64);
ms = (({ let __a: i64 = (current_ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dump_cb_info\0".as_ptr()) as *const u8), (762 as i32), ((b"********** %llu:%llu:%llu:%llu Context bank dump for %s **********\0".as_ptr()) as *const u8), hrs, min, sec, ms, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dump_cb_info\0".as_ptr()) as *const u8), (766 as i32), ((b"Usage: shared_usage=%lu io_usage=%lu shared_free=%lu io_free=%lu\0".as_ptr()) as *const u8), (*(cb_info)).shared_mapping_size, (*(cb_info)).io_mapping_size, shared_free_len, io_free_len);
 };
    if ((iommu_cb_set).debug_cfg).cb_dump_enable {
        {
            { { let __v: *mut cam_dma_buff_info = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping_temp = __v; __v } };
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut cam_dma_buff_info = mapping_temp; mapping = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping_temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping_temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                { let mut tmp: u64 = ((((*(mapping)).ts).tv_sec) as u64);
ms = (({ let __a: i64 = ((*(mapping)).ts).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
{ let __v: u64 = (({ let mut __base: u32 = (((24 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64); hrs = __v; __v } };
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dump_cb_info\0".as_ptr()) as *const u8), (778 as i32), ((b"%llu:%llu:%llu:%llu: %u ion_fd=%d i_ino=%lu start=0x%lx end=0x%lx len=%lu region=%d\0".as_ptr()) as *const u8), hrs, min, sec, ms, i, (*(mapping)).ion_fd, (*(mapping)).i_ino, (*(mapping)).paddr, (((*(mapping)).paddr).wrapping_add((*(mapping)).len)), (*(mapping)).len, (*(mapping)).region_id);
 };
            }
        }
        cam_smmu_dump_monitor_array((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info));
    }
}

// source line 785
unsafe extern "C" fn cam_smmu_print_user_list(mut idx: i32) {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_user_list\0".as_ptr()) as *const u8), (789 as i32), ((b"index = %d\0".as_ptr()) as *const u8), idx);
 };
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_user_list\0".as_ptr()) as *const u8), (795 as i32), ((b"ion_fd = %d, i_ino=%lu, paddr= 0x%lx, len = %lu, region = %d\0".as_ptr()) as *const u8), (*(mapping)).ion_fd, (*(mapping)).i_ino, (*(mapping)).paddr, (*(mapping)).len, (*(mapping)).region_id);
 };
        }
    }
}

// source line 799
unsafe extern "C" fn cam_smmu_print_kernel_list(mut idx: i32) {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_kernel_list\0".as_ptr()) as *const u8), (803 as i32), ((b"index = %d\0".as_ptr()) as *const u8), idx);
 };
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_kernel_list\0".as_ptr()) as *const u8), (809 as i32), ((b"dma_buf = %pK, i_ino = %lu, paddr= 0x%lx, len = %lu, region = %d\0".as_ptr()) as *const u8), (*(mapping)).buf, (*(mapping)).i_ino, (*(mapping)).paddr, (*(mapping)).len, (*(mapping)).region_id);
 };
        }
    }
}

// source line 813
unsafe extern "C" fn cam_smmu_print_table() {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).num_shared_hdl))) { break '__kf_loop_2; }
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_table\0".as_ptr()) as *const u8), (823 as i32), ((b"i= %d, handle= %d, name_addr=%pK name %s\0".as_ptr()) as *const u8), i, ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle, (((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).name)) as *mut *const u8)).wrapping_offset((j) as isize))) as *mut core::ffi::c_void), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).name)) as *mut *const u8)).wrapping_offset((j) as isize)));
 };
                }
            }
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_print_table\0".as_ptr()) as *const u8), (825 as i32), ((b"dev = %pK\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).dev);
 };
        }
    }
}

// source line 829
unsafe extern "C" fn cam_smmu_find_closest_mapping(mut idx: i32, mut vaddr: *mut core::ffi::c_void, mut in_map_region: *mut bool) -> u32 {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut closest_mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut start_addr: u64 = 0 as u64;
    let mut end_addr: u64 = 0 as u64;
    let mut current_addr: u64 = 0 as u64;
    let mut buf_info: u32 = 0 as u32;
    let mut delta: i64 = 0 as i64;
    let mut lowest_delta: i64 = 0 as i64;
    '__lbl_end: {
        closest_mapping = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
        buf_info = (0 as u32);
        delta = (0 as i64);
        lowest_delta = (0 as i64);
        current_addr = ((vaddr) as u64);
        (*(in_map_region)) = ((0 as i32)) != 0;
        {
            mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                start_addr = (*(mapping)).paddr;
                end_addr = (((*(mapping)).paddr).wrapping_add((*(mapping)).len));
                if ((((start_addr) <= (current_addr))) && (((current_addr) <= (end_addr)))) {
                    closest_mapping = mapping;
                    { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_find_closest_mapping\0".as_ptr()) as *const u8), (850 as i32), ((b"Found va 0x%lx in:0x%lx-0x%lx, fd %d i_ino %lu cb:%s\0".as_ptr()) as *const u8), current_addr, start_addr, end_addr, (*(mapping)).ion_fd, (*(mapping)).i_ino, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                    break '__lbl_end;
                } else {
                    if ((start_addr) > (current_addr)) {
                        delta = ((((start_addr).wrapping_sub(current_addr))) as i64);
                    } else {
                        delta = ((((((current_addr).wrapping_sub(end_addr))).wrapping_sub((((1 as i32)) as u64)))) as i64);
                    }
                    if ((((delta) < (lowest_delta))) || (((lowest_delta) == ((0 as i64))))) {
                        lowest_delta = delta;
                        closest_mapping = mapping;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_find_closest_mapping\0".as_ptr()) as *const u8), (865 as i32), ((b"approx va %lx not in range: %lx-%lx fd = %0x i_ino %lu\0".as_ptr()) as *const u8), current_addr, start_addr, end_addr, (*(mapping)).ion_fd, (*(mapping)).i_ino);
 };
}
 };
                }
            }
        }
    } // label: end
    if !(closest_mapping).is_null() {
        buf_info = (((*(closest_mapping)).ion_fd) as u32);
        start_addr = (*(closest_mapping)).paddr;
        end_addr = (((*(closest_mapping)).paddr).wrapping_add((*(closest_mapping)).len));
        if ((((start_addr) <= (current_addr))) && (((current_addr) < (end_addr)))) {
            (*(in_map_region)) = ((1 as i32)) != 0;
        }
        { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_find_closest_mapping\0".as_ptr()) as *const u8), (882 as i32), ((b"Faulting addr 0x%lx closest map fd %d i_ino %lu %llu-%llu 0x%lx-0x%lx buf=%pK\0".as_ptr()) as *const u8), current_addr, (*(closest_mapping)).ion_fd, (*(closest_mapping)).i_ino, (*(mapping)).len, (*(closest_mapping)).len, (*(closest_mapping)).paddr, (((*(closest_mapping)).paddr).wrapping_add((*(closest_mapping)).len)), (*(closest_mapping)).buf);
 };
    } else {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_closest_mapping\0".as_ptr()) as *const u8), (886 as i32), ((b"Cannot find vaddr:%lx in SMMU %s virt address\0".as_ptr()) as *const u8), current_addr, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    }
    return buf_info;
    0 as u32
}

// source line 891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_set_client_page_fault_handler(mut handle: i32, mut handler_cb: Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>, mut token: *mut core::ffi::c_void) {
    let mut idx: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    if (((!(!(token).is_null()))) || (((handle) == (((1 as i32)).wrapping_neg())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_set_client_page_fault_handler\0".as_ptr()) as *const u8), (897 as i32), ((b"Error: token is NULL or invalid handle\0".as_ptr()) as *const u8));
 };
        return;
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_set_client_page_fault_handler\0".as_ptr()) as *const u8), (905 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return;
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_set_client_page_fault_handler\0".as_ptr()) as *const u8), (913 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return;
    }
    if (handler_cb).is_some() {
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count) == ((6 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_set_client_page_fault_handler\0".as_ptr()) as *const u8), (922 as i32), ((b"%s Should not regiester more handlers\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
            return;
        }
        { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count))) { break '__kf_loop_1; }
                if (((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = token;
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((i) as isize)) = handler_cb;
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_2; }
                if (((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) == (token)) {
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((i) as isize)) = (Option::<unsafe extern "C" fn(*mut cam_smmu_pf_info)>::None);
                    { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    break '__kf_loop_2;
                }
            }
        }
        if ((i) == ((6 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_set_client_page_fault_handler\0".as_ptr()) as *const u8), (950 as i32), ((b"Error: hdl %x no matching tokens: %s\0".as_ptr()) as *const u8), handle, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
        }
    }
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
}

// source line 955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_unset_client_page_fault_handler(mut handle: i32, mut token: *mut core::ffi::c_void) {
    let mut idx: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    if (((!(!(token).is_null()))) || (((handle) == (((1 as i32)).wrapping_neg())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unset_client_page_fault_handler\0".as_ptr()) as *const u8), (960 as i32), ((b"Error: token is NULL or invalid handle\0".as_ptr()) as *const u8));
 };
        return;
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unset_client_page_fault_handler\0".as_ptr()) as *const u8), (968 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return;
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unset_client_page_fault_handler\0".as_ptr()) as *const u8), (976 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize))) == (token)) {
                (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((i) as isize)) = (Option::<unsafe extern "C" fn(*mut cam_smmu_pf_info)>::None);
                { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    if ((i) == ((6 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unset_client_page_fault_handler\0".as_ptr()) as *const u8), (992 as i32), ((b"Error: hdl %x no matching tokens: %s\0".as_ptr()) as *const u8), handle, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    }
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
}

// source line 996
unsafe extern "C" fn cam_smmu_iommu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut cb_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: i32 = 0 as i32;
    let mut payload: *mut cam_smmu_work_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_work_payload);
    if (!(!(token).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_iommu_fault_handler\0".as_ptr()) as *const u8), (1007 as i32), ((b"token is NULL, domain = %pK, device = %pK,iova = 0x%lx, flags = 0x%x\0".as_ptr()) as *const u8), domain, dev, iova, flags);
 };
        return (0 as i32);
    }
    cb_name = ((token) as *mut u8);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            if (!((strcmp((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), ((cb_name) as *const u8))) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_iommu_fault_handler\0".as_ptr()) as *const u8), (1021 as i32), ((b"index is invalid, index = %d, token = %s, cb_num = %s\0".as_ptr()) as *const u8), idx, cb_name, (iommu_cb_set).cb_num);
 };
        return (0 as i32);
    }
    if (({ let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).pf_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }) > (g_num_pf_handled)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_smmu_iommu_fault_handler\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (6 as i32), (3 as i32), ((b"cam_smmu_iommu_fault_handler\0".as_ptr()) as *const u8), (1028 as i32), ((b"PF already handled %d %d %d\0".as_ptr()) as *const u8), g_num_pf_handled, idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).pf_count);
 };
 };
        return (0 as i32);
    }
    payload = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((64u64), (2080 as u32), ((b"cam_smmu_iommu_fault_handler\0".as_ptr()) as *const u8), (1032 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((64u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_smmu_work_payload);
    if (!(!(payload).is_null())) {
        return (0 as i32);
    }
    (*(payload)).domain = domain;
    (*(payload)).dev = dev;
    (*(payload)).iova = iova;
    (*(payload)).flags = flags;
    (*(payload)).token = token;
    (*(payload)).idx = idx;
    mutex_lock((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex));
    list_add_tail((((&raw mut (*(payload)).list)) as *mut list_head), (((&raw mut (iommu_cb_set).payload_list)) as *mut list_head));
    mutex_unlock((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex));
    cam_smmu_page_fault_work((((&raw mut (iommu_cb_set).smmu_work)) as *mut work_struct));
    if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).non_fatal_faults_en {
        if (((((((iommu_cb_set).debug_cfg).fatal_pf_mask) as u64)) & ((((1 as u64)) << ((idx) as u32))))) != 0 {
            panic(((b"CAMERA - SMMU context fault from soc: %s[cb_idx: %u]\n\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), idx);
        }
    }
    return ((38 as i32)).wrapping_neg();
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_is_cb_non_fatal_fault_en(mut smmu_hdl: i32, mut non_fatal_en: *mut bool) -> i32 {
    let mut idx: i32 = 0 as i32;
    if ((smmu_hdl) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_is_cb_non_fatal_fault_en\0".as_ptr()) as *const u8), (1067 as i32), ((b"Invalid iommu handle %d\0".as_ptr()) as *const u8), smmu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_is_cb_non_fatal_fault_en\0".as_ptr()) as *const u8), (1074 as i32), ((b"Invalid handle or idx. idx: %d, hdl: 0x%x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(non_fatal_en)) = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).non_fatal_faults_en;
    return (0 as i32);
}

// source line 1083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_reset_cb_page_fault_cnt() {
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).pf_count = (0 as i32);
        }
    }
}

// source line 1092
unsafe extern "C" fn cam_smmu_translate_dir_to_iommu_dir(mut dir: u32) -> i32 {
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            return (1 as i32);
        },
        1 => '__kf_sw_1: {
            return (2 as i32);
        },
        2 => '__kf_sw_1: {
            return (3 as i32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_translate_dir_to_iommu_dir\0".as_ptr()) as *const u8), (1104 as i32), ((b"Error: Direction is invalid. dir = %d\0".as_ptr()) as *const u8), dir);
 };
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)).wrapping_neg();
}

// source line 1110
unsafe extern "C" fn cam_smmu_translate_dir(mut dir: u32) -> u32 {
    match ((dir) as i128) {
        0 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (0 as u32);
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_translate_dir\0".as_ptr()) as *const u8), (1123 as i32), ((b"Error: Direction is invalid. dir = %d\0".as_ptr()) as *const u8), ((dir) as i32));
 };
            break '__kf_sw_1;
        },
    }
    return (((3 as i32)) as u32);
}

// source line 1129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_reset_iommu_table(mut ops: u32) {
    let mut i: u32 = 0 as u32;
    let mut j: i32 = (0 as i32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            if ((ops) == ((0 as u32))) {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex), ((b"&iommu_cb_set.cb_info[i].lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle = ((1 as i32)).wrapping_neg();
            INIT_LIST_HEAD((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).smmu_buf_list)) as *mut list_head));
            INIT_LIST_HEAD((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).smmu_buf_kernel_list)) as *mut list_head));
            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).state = (((1 as i32)) as u32);
            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).cb_count = (0 as i32);
            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).pf_count = (0 as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((6 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).token)) as *mut *mut core::ffi::c_void)).wrapping_offset((j) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                    (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handler)) as *mut Option<unsafe extern "C" fn(*mut cam_smmu_pf_info)>)).wrapping_offset((j) as isize)) = (Option::<unsafe extern "C" fn(*mut cam_smmu_pf_info)>::None);
                }
            }
            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            if ((ops) != ((0 as u32))) {
                mutex_destroy((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
            }
        }
    }
}

// source line 1159
unsafe extern "C" fn cam_smmu_is_hdl_nonunique_or_null(mut hdl: i32) -> bool {
    let mut i: i32 = 0 as i32;
    if ((((hdl) == (((1 as i32)).wrapping_neg()))) || ((!((hdl) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_is_hdl_nonunique_or_null\0".as_ptr()) as *const u8), (1164 as i32), ((b"iommu handle: %d is not valid\0".as_ptr()) as *const u8), hdl);
 };
}
 };
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            if ((((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle) == (((1 as i32)).wrapping_neg())) {
                continue '__kf_loop_1;
            }
            if ((((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle) == (hdl)) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_is_hdl_nonunique_or_null\0".as_ptr()) as *const u8), (1174 as i32), ((b"iommu handle %d conflicts\0".as_ptr()) as *const u8), hdl);
 };
}
 };
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1184
unsafe extern "C" fn cam_smmu_create_iommu_handle(mut idx: i32) -> i32 {
    let mut rand: i32 = 0 as i32;
    let mut hdl: i32 = (0 as i32);
    get_random_bytes((((((&raw mut (rand))) as *mut i32)) as *mut core::ffi::c_void), (((2 as i32)) as u64));
    hdl = ((((idx) << (((16 as i32)) as u32))) | (((rand) & ((65535 as i32)))));
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_create_iommu_handle\0".as_ptr()) as *const u8), (1190 as i32), ((b"create handle value = %x\0".as_ptr()) as *const u8), hdl);
 };
}
 };
    return hdl;
}

// source line 1194
unsafe extern "C" fn cam_smmu_attach_device(mut idx: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cb: *mut cam_context_bank_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
    rc = iommu_attach_device((*(cb)).domain, (*(cb)).dev);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_attach_device\0".as_ptr()) as *const u8), (1203 as i32), ((b"Error: ARM IOMMU attach failed. ret = %d\0".as_ptr()) as *const u8), rc);
 };
        rc = ((19 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 1210
#[inline(always)]
unsafe extern "C" fn cam_smmu_update_multiregion_dev_id(mut cb_info: *mut cam_context_bank_info, mut name: *mut u8, mut dev_cnt: i32, mut hdl: *mut i32) -> i32 {
    let mut k: i32 = 0 as i32;
    {
        k = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
            if !(((k) < ((*(cb_info)).num_multi_regions))) { break '__kf_loop_1; }
            if (!((strcmp((*((((&raw mut (*(cb_info)).multi_region_clients)) as *mut *const u8)).wrapping_offset((k) as isize)), ((name) as *const u8))) != 0)) {
                { let __lp = (hdl) as *mut i32; let __old = *__lp; let __nv = (__old | (((dev_cnt) << (((28 as i32)) as u32)))); *__lp = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_update_multiregion_dev_id\0".as_ptr()) as *const u8), (1220 as i32), ((b"%s got shared multi region handle 0x%x\0".as_ptr()) as *const u8), name, (*(hdl)));
 };
}
 };
                return (0 as i32);
            }
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_update_multiregion_dev_id\0".as_ptr()) as *const u8), (1226 as i32), ((b"%s not found as client in bank: %s\0".as_ptr()) as *const u8), name, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
    return ((22 as i32)).wrapping_neg();
}

// source line 1230
unsafe extern "C" fn cam_smmu_create_add_handle_in_table(mut name: *mut u8, mut hdl: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut handle: i32 = 0 as i32;
    '__lbl_end: {
        rc = ((22 as i32)).wrapping_neg();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).num_shared_hdl))) { break '__kf_loop_2; }
                        if (strcmp((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).name)) as *mut *const u8)).wrapping_offset((j) as isize)), ((name) as *const u8))) != 0 {
                            continue '__kf_loop_2;
                        }
                        if ((((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle) == (((1 as i32)).wrapping_neg())) {
                            mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                            '__kf_loop_3: loop {
                                '__kf_dw_3: {
                                    handle = cam_smmu_create_iommu_handle(i);
                                }
                                if !(cam_smmu_is_hdl_nonunique_or_null(handle)) { break '__kf_loop_3; }
                            }
                            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle = handle;
                            ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).cb_count = (0 as i32);
                            if ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).is_secure {
                                { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).secure_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            if ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).is_mul_client {
                                { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).device_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            (*(hdl)) = handle;
                            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_create_add_handle_in_table\0".as_ptr()) as *const u8), (1261 as i32), ((b"%s creates handle 0x%x\0".as_ptr()) as *const u8), name, handle);
 };
}
 };
                            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                            rc = (0 as i32);
                            break '__lbl_end;
                        } else {
                            mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                            if ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).is_secure {
                                { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).secure_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                (*(hdl)) = ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle;
                                mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                                return (0 as i32);
                            }
                            if ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).is_mul_client {
                                (*(hdl)) = ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle;
                                rc = (0 as i32);
                                if (((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).num_multi_regions) != 0 {
                                    rc = cam_smmu_update_multiregion_dev_id((((((iommu_cb_set).cb_info).wrapping_offset((i) as isize))) as *mut cam_context_bank_info), name, ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).device_count, hdl);
                                }
                                { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).device_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                                break '__lbl_end;
                            }
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_create_add_handle_in_table\0".as_ptr()) as *const u8), (1290 as i32), ((b"Error: %s already got handle 0x%x\0".as_ptr()) as *const u8), name, ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).handle);
 };
                            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).lock)) as *mut mutex));
                            rc = ((114 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_create_add_handle_in_table\0".as_ptr()) as *const u8), (1299 as i32), ((b"Error: Cannot find name %s or all handle exist\0".as_ptr()) as *const u8), name);
 };
        cam_smmu_print_table();
    } // label: end
    return rc;
    0 as i32
}

// source line 1305
unsafe extern "C" fn cam_smmu_init_scratch_map(mut scratch_map: *mut scratch_mapping, mut base: u64, mut size: u64, mut order: i32) -> i32 {
    let mut count: u32 = 0 as u32;
    let mut bitmap_size: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        count = ((((size) >> (((((12 as i32)).wrapping_add(order))) as u32))) as u32);
        bitmap_size = (((({ let __a: u64 = ((((((count) as u64)).wrapping_add((64 as u64)))).wrapping_sub((((1 as i32)) as u64))); let __b: u64 = (64 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((8u64)))) as u32);
        err = (0 as i32);
        if (!((count) != 0)) {
            err = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_init_scratch_map\0".as_ptr()) as *const u8), (1316 as i32), ((b"Page count is zero, size passed = %zu\0".as_ptr()) as *const u8), size);
 };
            break '__lbl_bail;
        }
        (*(scratch_map)).bitmap = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((bitmap_size) as u64), (3264 as u32), ((b"cam_smmu_init_scratch_map\0".as_ptr()) as *const u8), (1320 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } });
        if (!(!((*(scratch_map)).bitmap).is_null())) {
            err = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (*(scratch_map)).base = base;
        (*(scratch_map)).bits = (((((((8 as i32)) as u32)).wrapping_mul(bitmap_size))) as u64);
        (*(scratch_map)).order = ((order) as u32);
    } // label: bail
    return err;
    0 as i32
}

// source line 1334
unsafe extern "C" fn cam_smmu_alloc_scratch_va(mut mapping: *mut scratch_mapping, mut size: u64, mut iova: *mut u64) -> i32 {
    let mut order: u32 = ((get_order(size)) as u32);
    let mut align: u32 = (0 as u32);
    let mut count: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    count = ((((((((((((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32))).wrapping_add((((((1 as i32)) << (((*(mapping)).order) as u32))) as u64)))).wrapping_sub((((1 as i32)) as u64)))) >> (((*(mapping)).order) as u32))) as u32);
    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    if ((order) > ((*(mapping)).order)) {
        align = (((((((1 as i32)) << ((((order).wrapping_sub((*(mapping)).order))) as u32))).wrapping_sub((1 as i32)))) as u32);
    }
    start = ((bitmap_find_next_zero_area((((*(mapping)).bitmap) as *mut u64), (*(mapping)).bits, (0 as u64), count, ((align) as u64))) as u32);
    if ((((start) as u64)) >= ((*(mapping)).bits)) {
        return ((12 as i32)).wrapping_neg();
    }
    bitmap_set((((*(mapping)).bitmap) as *mut u64), start, count);
    (*(iova)) = (((*(mapping)).base).wrapping_add(((((start) << (((((*(mapping)).order).wrapping_add((((12 as i32)) as u32)))) as u32))) as u64)));
    return (0 as i32);
}

// source line 1366
unsafe extern "C" fn cam_smmu_free_scratch_va(mut mapping: *mut scratch_mapping, mut addr: u64, mut size: u64) -> i32 {
    let mut start: u32 = ((((((addr).wrapping_sub((*(mapping)).base))) >> (((((*(mapping)).order).wrapping_add((((12 as i32)) as u32)))) as u32))) as u32);
    let mut count: u32 = ((((((((((size) >> (((12 as i32)) as u32))).wrapping_add((((((1 as i32)) << (((*(mapping)).order) as u32))) as u64)))).wrapping_sub((((1 as i32)) as u64)))) >> (((*(mapping)).order) as u32))) as u32);
    if (!((addr) != 0)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_scratch_va\0".as_ptr()) as *const u8), (1375 as i32), ((b"Error: Invalid address\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((start).wrapping_add(count))) as u64)) > ((*(mapping)).bits)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_scratch_va\0".as_ptr()) as *const u8), (1380 as i32), ((b"Error: Invalid page bits in scratch map\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
    bitmap_clear((((*(mapping)).bitmap) as *mut u64), start, count);
    return (0 as i32);
}

// source line 1394
unsafe extern "C" fn cam_smmu_find_mapping_by_virt_address(mut idx: i32, mut virt_addr: u64) -> *mut cam_dma_buff_info {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(mapping)).paddr) == (virt_addr)) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_find_mapping_by_virt_address\0".as_ptr()) as *const u8), (1403 as i32), ((b"Found virtual address %lx\0".as_ptr()) as *const u8), virt_addr);
 };
}
 };
                return mapping;
            }
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_virt_address\0".as_ptr()) as *const u8), (1409 as i32), ((b"Error: Cannot find virtual address %lx by index %d\0".as_ptr()) as *const u8), virt_addr, idx);
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
}

// source line 1413
unsafe extern "C" fn cam_smmu_find_mapping_by_ion_index(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf) -> *mut cam_dma_buff_info {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut i_ino: u64 = 0 as u64;
    if ((ion_fd) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_ion_index\0".as_ptr()) as *const u8), (1420 as i32), ((b"Invalid fd %d\0".as_ptr()) as *const u8), ion_fd);
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    }
    i_ino = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_find_mapping_by_ion_index\0".as_ptr()) as *const u8), (1430 as i32), ((b"find ion_fd %d i_ino %lu\0".as_ptr()) as *const u8), ion_fd, i_ino);
 };
}
 };
                return mapping;
            }
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_ion_index\0".as_ptr()) as *const u8), (1436 as i32), ((b"Error: Cannot find entry by index %d, fd %d i_ino %lu\0".as_ptr()) as *const u8), idx, ion_fd, i_ino);
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
}

// source line 1441
unsafe extern "C" fn cam_smmu_find_mapping_by_dma_buf(mut idx: i32, mut buf: *mut dma_buf) -> *mut cam_dma_buff_info {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    if (!(!(buf).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_dma_buf\0".as_ptr()) as *const u8), (1447 as i32), ((b"Invalid dma_buf\0".as_ptr()) as *const u8));
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    }
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(mapping)).buf) == (buf)) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_find_mapping_by_dma_buf\0".as_ptr()) as *const u8), (1455 as i32), ((b"find dma_buf %pK\0".as_ptr()) as *const u8), buf);
 };
}
 };
                return mapping;
            }
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_dma_buf\0".as_ptr()) as *const u8), (1460 as i32), ((b"Error: Cannot find entry by index %d\0".as_ptr()) as *const u8), idx);
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
}

// source line 1465
unsafe extern "C" fn cam_smmu_find_mapping_by_sec_buf_idx(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf) -> *mut cam_sec_buff_info {
    let mut mapping: *mut cam_sec_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
    let mut i_ino: u64 = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_sec_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_find_mapping_by_sec_buf_idx\0".as_ptr()) as *const u8), (1476 as i32), ((b"find ion_fd %d, i_ino %lu\0".as_ptr()) as *const u8), ion_fd, i_ino);
 };
}
 };
                return mapping;
            }
        }
    }
    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_find_mapping_by_sec_buf_idx\0".as_ptr()) as *const u8), (1481 as i32), ((b"Error: Cannot find fd %d i_ino %lu by index %d\0".as_ptr()) as *const u8), ion_fd, i_ino, idx);
 };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
}

// source line 1485
unsafe extern "C" fn cam_smmu_clean_user_buffer_list(mut idx: i32) {
    let mut ret: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut temp: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    {
        { { let __v: *mut cam_dma_buff_info = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping_info = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_dma_buff_info = temp; mapping_info = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(mapping_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_clean_user_buffer_list\0".as_ptr()) as *const u8), (1494 as i32), ((b"Free mapping address %pK, i = %d, fd = %d, i_ino = %lu\0".as_ptr()) as *const u8), (((*(mapping_info)).paddr) as *mut core::ffi::c_void), idx, (*(mapping_info)).ion_fd, (*(mapping_info)).i_ino);
 };
}
 };
            if (((((*(mapping_info)).ion_fd) as u32)) == ((3735928559 as u32))) {
                ret = cam_smmu_free_scratch_buffer_remove_from_list(mapping_info, idx);
            } else {
                ret = cam_smmu_unmap_buf_and_remove_from_list(mapping_info, idx);
            }
            if ((ret) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_clean_user_buffer_list\0".as_ptr()) as *const u8), (1508 as i32), ((b"Buffer delete failed: idx = %d\0".as_ptr()) as *const u8), idx);
 };
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_clean_user_buffer_list\0".as_ptr()) as *const u8), (1512 as i32), ((b"Buffer delete failed: addr = 0x%lx, fd = %d, i_ino = %lu\0".as_ptr()) as *const u8), (*(mapping_info)).paddr, (*(mapping_info)).ion_fd, (*(mapping_info)).i_ino);
 };
                continue '__kf_loop_1;
            }
        }
    }
}

// source line 1522
unsafe extern "C" fn cam_smmu_clean_kernel_buffer_list(mut idx: i32) {
    let mut ret: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut temp: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    {
        { { let __v: *mut cam_dma_buff_info = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping_info = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_dma_buff_info = temp; mapping_info = __v; __v }; { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(mapping_info)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_clean_kernel_buffer_list\0".as_ptr()) as *const u8), (1532 as i32), ((b"Free mapping address %pK, i = %d, dma_buf = %pK\0".as_ptr()) as *const u8), (((*(mapping_info)).paddr) as *mut core::ffi::c_void), idx, (*(mapping_info)).buf);
 };
}
 };
            ret = cam_smmu_unmap_buf_and_remove_from_list(mapping_info, idx);
            if ((ret) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_clean_kernel_buffer_list\0".as_ptr()) as *const u8), (1542 as i32), ((b"Buffer delete in kernel list failed: idx = %d\0".as_ptr()) as *const u8), idx);
 };
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_clean_kernel_buffer_list\0".as_ptr()) as *const u8), (1545 as i32), ((b"Buffer delete failed: addr = 0x%lx, dma_buf = %pK\0".as_ptr()) as *const u8), (*(mapping_info)).paddr, (*(mapping_info)).buf);
 };
                continue '__kf_loop_1;
            }
        }
    }
}

// source line 1555
unsafe extern "C" fn cam_smmu_attach(mut idx: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) == ((0 as u32))) {
        ret = ((114 as i32)).wrapping_neg();
    } else {
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) == ((((1 as i32)) as u32))) {
            ret = cam_smmu_attach_device(idx);
            if ((ret) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_attach\0".as_ptr()) as *const u8), (1564 as i32), ((b"Error: ATTACH fail\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state = (0 as u32);
            ret = (0 as i32);
        } else {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_attach\0".as_ptr()) as *const u8), (1571 as i32), ((b"Error: Not detach/attach: %d\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state);
 };
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 1578
unsafe extern "C" fn cam_smmu_detach_device(mut idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cb: *mut cam_context_bank_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
    if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) == ((((1 as i32)) as u32))) {
        rc = ((114 as i32)).wrapping_neg();
    } else {
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) == ((0 as u32))) {
            iommu_detach_device((*(cb)).domain, (*(cb)).dev);
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state = (((1 as i32)) as u32);
        }
    }
    return rc;
}

// source line 1594
unsafe extern "C" fn cam_smmu_alloc_iova(mut size: u64, mut multi_client_device_idx: i32, mut smmu_hdl: i32, mut iova: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut shared_mem_pool_idx: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut vaddr: u64 = 0 as u64;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        shared_mem_pool_idx = (0 as i32);
        vaddr = (0 as u64);
        if (((((!(!(iova).is_null()))) || ((!((size) != 0))))) || (((smmu_hdl) == (((1 as i32)).wrapping_neg())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_iova\0".as_ptr()) as *const u8), (1602 as i32), ((b"Error: Input args are invalid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_iova\0".as_ptr()) as *const u8), (1607 as i32), ((b"Allocating iova size = %zu for smmu hdl=%X\0".as_ptr()) as *const u8), size, smmu_hdl);
 };
}
 };
        idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_iova\0".as_ptr()) as *const u8), (1613 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((smmu_hdl) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_iova\0".as_ptr()) as *const u8), (1620 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, smmu_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if (!((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_support) != 0)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_iova\0".as_ptr()) as *const u8), (1628 as i32), ((b"Error: Shared memory not supported for hdl = %X\0".as_ptr()) as *const u8), smmu_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        rc = cam_smmu_get_multiregion_client_dev_idx((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), multi_client_device_idx, (1 as i32), (((&raw mut (shared_mem_pool_idx))) as *mut i32));
        if (rc) != 0 {
            break '__lbl_get_addr_end;
        }
        vaddr = gen_pool_alloc((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((shared_mem_pool_idx) as isize)), size);
        if (!((vaddr) != 0)) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(iova)) = vaddr;
    } // label: get_addr_end
    return rc;
    0 as i32
}

// source line 1650
unsafe extern "C" fn cam_smmu_free_iova(mut iova: u64, mut size: u64, mut multi_client_device_idx: i32, mut smmu_hdl: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut shared_mem_pool_idx: i32 = 0 as i32;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        shared_mem_pool_idx = (0 as i32);
        if (((!((size) != 0))) || (((smmu_hdl) == (((1 as i32)).wrapping_neg())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_iova\0".as_ptr()) as *const u8), (1657 as i32), ((b"Error: Input args are invalid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_iova\0".as_ptr()) as *const u8), (1665 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((smmu_hdl) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_iova\0".as_ptr()) as *const u8), (1672 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, smmu_hdl);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        rc = cam_smmu_get_multiregion_client_dev_idx((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), multi_client_device_idx, (1 as i32), (((&raw mut (shared_mem_pool_idx))) as *mut i32));
        if (rc) != 0 {
            break '__lbl_get_addr_end;
        }
        gen_pool_free((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((shared_mem_pool_idx) as isize)), iova, size);
    } // label: get_addr_end
    return rc;
    0 as i32
}

// source line 1689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_alloc_firmware(mut smmu_hdl: i32, mut iova: *mut u64, mut cpuva: *mut u64, mut len: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = 0 as i32;
    let mut firmware_len: u64 = 0 as u64;
    let mut firmware_start: u64 = 0 as u64;
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut cb: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    '__lbl_end: {
        '__lbl_unlock_and_end: {
            '__lbl_alloc_fail: {
                nested_reg_idx = (0 as i32);
                firmware_len = (0 as u64);
                firmware_start = (0 as u64);
                if (((((((!(!(iova).is_null()))) || ((!(!(len).is_null()))))) || ((!(!(cpuva).is_null()))))) || (((smmu_hdl) == (((1 as i32)).wrapping_neg())))) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1702 as i32), ((b"Error: Input args are invalid\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
                multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
                if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1711 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                cb = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
                if (cam_smmu_get_multiregion_client_dev_idx(cb, multi_client_device_idx, (0 as i32), (((&raw mut (nested_reg_idx))) as *mut i32))) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(((*(cb)).firmware_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1723 as i32), ((b"Firmware memory not supported for this SMMU handle\0".as_ptr()) as *const u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                mutex_lock((((&raw mut (*(cb)).lock)) as *mut mutex));
                nested_reg_info = (((((((&raw mut ((*(cb)).firmware_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                if (*(nested_reg_info)).is_allocated {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1731 as i32), ((b"Trying to allocate twice\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_unlock_and_end;
                }
                firmware_len = ((*(nested_reg_info)).region_info).iova_len;
                firmware_start = ((*(nested_reg_info)).region_info).iova_start;
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1739 as i32), ((b"Firmware area from DT, firmware_start: %zu, firmware_len: %zu\0".as_ptr()) as *const u8), firmware_start, firmware_len);
 };
}
 };
                rc = cam_reserve_icp_fw(((((icp_fw).wrapping_offset((multi_client_device_idx) as isize))) as *mut cam_fw_alloc_info), firmware_len);
                if (rc) != 0 {
                    break '__lbl_unlock_and_end;
                } else {
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1747 as i32), ((b"DMA alloc returned fw = %pK, hdl = %pK\0".as_ptr()) as *const u8), ((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_kva, ((((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_hdl) as *mut core::ffi::c_void));
 };
}
 };
                }
                domain = (*(cb)).domain;
                rc = cam_iommu_map(domain, firmware_start, ((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_hdl, firmware_len, (35 as i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_firmware\0".as_ptr()) as *const u8), (1765 as i32), ((b"Failed to map FW into IOMMU\0".as_ptr()) as *const u8));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_alloc_fail;
                }
                (*(nested_reg_info)).is_allocated = ((1 as i32)) != 0;
                (*(iova)) = firmware_start;
                (*(cpuva)) = ((((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_kva) as u64);
                (*(len)) = firmware_len;
                mutex_unlock((((&raw mut (*(cb)).lock)) as *mut mutex));
                return rc;
            } // label: alloc_fail
            cam_unreserve_icp_fw(((((icp_fw).wrapping_offset((multi_client_device_idx) as isize))) as *mut cam_fw_alloc_info), firmware_len);
        } // label: unlock_and_end
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 1787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_dealloc_firmware(mut smmu_hdl: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = 0 as i32;
    let mut firmware_len: u64 = 0 as u64;
    let mut firmware_start: u64 = 0 as u64;
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut unmapped: u64 = 0 as u64;
    let mut cb: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    '__lbl_end: {
        '__lbl_unlock_and_end: {
            rc = (0 as i32);
            nested_reg_idx = (0 as i32);
            firmware_len = (0 as u64);
            firmware_start = (0 as u64);
            unmapped = (0 as u64);
            if ((smmu_hdl) == (((1 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dealloc_firmware\0".as_ptr()) as *const u8), (1799 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
            multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
            if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dealloc_firmware\0".as_ptr()) as *const u8), (1808 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cb = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
            if (cam_smmu_get_multiregion_client_dev_idx(cb, multi_client_device_idx, (0 as i32), (((&raw mut (nested_reg_idx))) as *mut i32))) != 0 {
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (!(((*(cb)).firmware_support) != 0)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dealloc_firmware\0".as_ptr()) as *const u8), (1822 as i32), ((b"Firmware memory not supported for this SMMU handle\0".as_ptr()) as *const u8));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            mutex_lock((((&raw mut (*(cb)).lock)) as *mut mutex));
            nested_reg_info = (((((((&raw mut ((*(cb)).firmware_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
            if (!((*(nested_reg_info)).is_allocated)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dealloc_firmware\0".as_ptr()) as *const u8), (1831 as i32), ((b"Trying to deallocate firmware that is not allocated\0".as_ptr()) as *const u8));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_unlock_and_end;
            }
            firmware_len = ((*(nested_reg_info)).region_info).iova_len;
            firmware_start = ((*(nested_reg_info)).region_info).iova_start;
            domain = (*(cb)).domain;
            unmapped = iommu_unmap(domain, firmware_start, firmware_len);
            if ((unmapped) != (firmware_len)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_dealloc_firmware\0".as_ptr()) as *const u8), (1846 as i32), ((b"Only %zu unmapped out of total %zu\0".as_ptr()) as *const u8), unmapped, firmware_len);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            cam_unreserve_icp_fw(((((icp_fw).wrapping_offset((multi_client_device_idx) as isize))) as *mut cam_fw_alloc_info), firmware_len);
            ((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_kva = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            ((*(icp_fw).wrapping_offset((multi_client_device_idx) as isize))).fw_hdl = (0 as u64);
            (*(nested_reg_info)).is_allocated = ((0 as i32)) != 0;
        } // label: unlock_and_end
        mutex_unlock((((&raw mut (*(cb)).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 1864
unsafe extern "C" fn cam_smmu_retrieve_region_info(mut cb_info: *mut cam_context_bank_info, mut region_id: u32, mut subregion_id: u32, mut nested_reg_idx: i32, mut is_supported: *mut bool, mut ref_cnt: *mut *mut i32, mut mapping_mask: *mut *mut u64, mut is_allocated: *mut *mut bool, mut region_info: *mut *mut cam_smmu_region_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut subregion: *mut cam_smmu_subregion_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
    let mut qdss_region: *mut cam_smmu_multi_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_multi_region_info);
    let mut device_region: *mut cam_smmu_multi_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_multi_region_info);
    let mut fw_uncached: *mut cam_smmu_multi_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_multi_region_info);
    '__lbl_end: {
        rc = (0 as i32);
        subregion = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
        match ((region_id) as i128) {
            5 => '__kf_sw_1: {
                {
                    qdss_region = (((&raw mut (*(cb_info)).qdss_info)) as *mut cam_smmu_multi_region_info);
                    (*(is_supported)) = ((*(cb_info)).qdss_support) != 0;
                    (*(is_allocated)) = (((&raw mut ((*((((&raw mut (*(qdss_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).is_allocated)) as *mut bool);
                    (*(region_info)) = (((&raw mut ((*((((&raw mut (*(qdss_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).region_info)) as *mut cam_smmu_region_info);
                    (*(ref_cnt)) = (((&raw mut ((*((((&raw mut (*(qdss_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_refcnt)) as *mut i32);
                    (*(mapping_mask)) = (((&raw mut ((*((((&raw mut (*(qdss_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_client_mask)) as *mut u64);
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                {
                    (*(is_supported)) = ((*(cb_info)).device_region_support) != 0;
                    device_region = (((&raw mut (*(cb_info)).device_region)) as *mut cam_smmu_multi_region_info);
                    if ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).subregion_support {
                        subregion = cam_smmu_find_subregion(subregion_id, (((&raw mut ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).subregions)) as *mut cam_smmu_subregion_info));
                        if IS_ERR_OR_NULL(((subregion) as *const core::ffi::c_void)) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_retrieve_region_info\0".as_ptr()) as *const u8), (1901 as i32), ((b"Failed to find subregion: %d in region: %d cb: %s\0".as_ptr()) as *const u8), subregion, region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                            rc = ((__kforge_ptr_err(((subregion) as *const core::ffi::c_void))) as i32);
                            break '__lbl_end;
                        }
                        (*(is_allocated)) = (((&raw mut (*(subregion)).is_allocated)) as *mut bool);
                        (*(region_info)) = (((&raw mut (*(subregion)).subregion_info)) as *mut cam_smmu_region_info);
                        (*(ref_cnt)) = (((&raw mut (*(subregion)).mapped_refcnt)) as *mut i32);
                        (*(mapping_mask)) = (((&raw mut (*(subregion)).mapped_client_mask)) as *mut u64);
                    } else {
                        (*(is_allocated)) = (((&raw mut ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).is_allocated)) as *mut bool);
                        (*(region_info)) = (((&raw mut ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).region_info)) as *mut cam_smmu_region_info);
                        (*(ref_cnt)) = (((&raw mut ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_refcnt)) as *mut i32);
                        (*(mapping_mask)) = (((&raw mut ((*((((&raw mut (*(device_region)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_client_mask)) as *mut u64);
                    }
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                {
                    fw_uncached = (((&raw mut (*(cb_info)).fwuncached_region)) as *mut cam_smmu_multi_region_info);
                    if ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).subregion_support {
                        subregion = cam_smmu_find_subregion(subregion_id, (((&raw mut ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).subregions)) as *mut cam_smmu_subregion_info));
                        if IS_ERR_OR_NULL(((subregion) as *const core::ffi::c_void)) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_retrieve_region_info\0".as_ptr()) as *const u8), (1929 as i32), ((b"Failed to find subregion: %d in region: %d cb: %s\0".as_ptr()) as *const u8), subregion, region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                            rc = ((__kforge_ptr_err(((subregion) as *const core::ffi::c_void))) as i32);
                            break '__lbl_end;
                        }
                        (*(is_supported)) = ((1 as i32)) != 0;
                        (*(is_allocated)) = (((&raw mut (*(subregion)).is_allocated)) as *mut bool);
                        (*(region_info)) = (((&raw mut (*(subregion)).subregion_info)) as *mut cam_smmu_region_info);
                        (*(ref_cnt)) = (((&raw mut (*(subregion)).mapped_refcnt)) as *mut i32);
                        (*(mapping_mask)) = (((&raw mut (*(subregion)).mapped_client_mask)) as *mut u64);
                    } else {
                        (*(is_allocated)) = (((&raw mut ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).is_allocated)) as *mut bool);
                        (*(region_info)) = (((&raw mut ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).region_info)) as *mut cam_smmu_region_info);
                        (*(ref_cnt)) = (((&raw mut ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_refcnt)) as *mut i32);
                        (*(mapping_mask)) = (((&raw mut ((*((((&raw mut (*(fw_uncached)).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))).mapped_client_mask)) as *mut u64);
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_retrieve_region_info\0".as_ptr()) as *const u8), (1951 as i32), ((b"Unsupported region: %u in cb: %s for mapping known phy addr\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 1960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_map_phy_mem_region(mut smmu_hdl: i32, mut region_id: u32, mut subregion_id: u32, mut iova: *mut u64, mut len: *mut u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut prot: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = 0 as i32;
    let mut ref_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut map_client_mask: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut region_len: u64 = 0 as u64;
    let mut region_start: u64 = 0 as u64;
    let mut is_supported: bool = false;
    let mut is_allocated: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut cb_info: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut region_info: *mut cam_smmu_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
    '__lbl_end: {
        '__lbl_unlock_and_end: {
            prot = (3 as i32);
            multi_client_device_idx = (0 as i32);
            nested_reg_idx = (0 as i32);
            region_len = (0 as u64);
            is_supported = ((0 as i32)) != 0;
            region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
            if (((((!(!(iova).is_null()))) || ((!(!(len).is_null()))))) || (((smmu_hdl) == (((1 as i32)).wrapping_neg())))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (1977 as i32), ((b"Error: Input args are invalid\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
            multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
            if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (1986 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((smmu_hdl) as u64)) & ((268435455 as u64))))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (1994 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, smmu_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cb_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
            rc = cam_smmu_get_multiregion_client_dev_idx((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), multi_client_device_idx, ((region_id) as i32), (((&raw mut (nested_reg_idx))) as *mut i32));
            if (rc) != 0 {
                break '__lbl_end;
            }
            rc = cam_smmu_retrieve_region_info(cb_info, region_id, subregion_id, nested_reg_idx, (((&raw mut (is_supported))) as *mut bool), (((&raw mut (ref_cnt))) as *mut *mut i32), (((&raw mut (map_client_mask))) as *mut *mut u64), (((&raw mut (is_allocated))) as *mut *mut bool), (((&raw mut (region_info))) as *mut *mut cam_smmu_region_info));
            if (rc) != 0 {
                break '__lbl_end;
            }
            if (!(is_supported)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2014 as i32), ((b"region: %u not supported for phy addr mapping in cb: %s\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            mutex_lock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
            if (*(is_allocated)) {
                if (((generic_test_bit(((multi_client_device_idx) as u64), ((map_client_mask) as *const u64))) as i32)) != 0 {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2024 as i32), ((b"Trying to allocate region: %u [subregion: %u] twice on cb: %s\0".as_ptr()) as *const u8), region_id, subregion_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_unlock_and_end;
                }
                set_bit(((multi_client_device_idx) as i64), ((map_client_mask) as *mut u64));
                { let __lp = (ref_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2033 as i32), ((b"Trying to allocate region: %u [subregion: %u] on cb: %s for different clients: 0x%x ref_cnt: %u\0".as_ptr()) as *const u8), region_id, subregion_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (*(map_client_mask)), (*(ref_cnt)));
 };
}
 };
                (*(iova)) = (*(region_info)).iova_start;
                (*(len)) = (*(region_info)).iova_len;
                rc = (0 as i32);
                break '__lbl_unlock_and_end;
            }
            if (!(((*(region_info)).phy_addr) != 0)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2044 as i32), ((b"Invalid phy addr for region: %u [subregion: %u] on cb: %s\0".as_ptr()) as *const u8), region_id, subregion_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_unlock_and_end;
            }
            region_len = (*(region_info)).iova_len;
            region_start = (*(region_info)).iova_start;
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2054 as i32), ((b"mapping region= %u [subregion = %u] for va = 0x%x len = %zu phy = 0x%x prot=0x%x\0".as_ptr()) as *const u8), region_id, subregion_id, region_start, region_len, (*(region_info)).phy_addr, prot);
 };
}
 };
            domain = (*(cb_info)).domain;
            if ((region_id) == ((((7 as i32)) as u32))) {
                { let __old = prot; let __nv = (__old | ((16 as i32))); prot = __nv; __nv };
            }
            rc = cam_iommu_map(domain, region_start, (*(region_info)).phy_addr, region_len, prot);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_phy_mem_region\0".as_ptr()) as *const u8), (2070 as i32), ((b"Failed to map region = %u into IOMMU cb = %s\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                break '__lbl_unlock_and_end;
            }
            (*(is_allocated)) = ((1 as i32)) != 0;
            { let __lp = (ref_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(iova)) = (*(region_info)).iova_start;
            (*(len)) = (*(region_info)).iova_len;
            set_bit(((multi_client_device_idx) as i64), ((map_client_mask) as *mut u64));
            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
            return rc;
        } // label: unlock_and_end
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 2090
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_unmap_phy_mem_region(mut smmu_hdl: i32, mut region_id: u32, mut subregion_id: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = 0 as i32;
    let mut ref_cnt: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut map_client_mask: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut len: u64 = 0 as u64;
    let mut start: u64 = 0 as u64;
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut unmapped: u64 = 0 as u64;
    let mut is_supported: bool = false;
    let mut is_allocated: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut cb_info: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut region_info: *mut cam_smmu_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
    '__lbl_end: {
        '__lbl_unlock_and_end: {
            rc = (0 as i32);
            multi_client_device_idx = (0 as i32);
            nested_reg_idx = (0 as i32);
            len = (0 as u64);
            start = (0 as u64);
            unmapped = (0 as u64);
            is_supported = ((0 as i32)) != 0;
            is_allocated = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
            region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
            if ((smmu_hdl) == (((1 as i32)).wrapping_neg())) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2107 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
            idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
            multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
            if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2116 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((smmu_hdl) as u64)) & ((268435455 as u64))))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2124 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, smmu_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cb_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
            rc = cam_smmu_get_multiregion_client_dev_idx(cb_info, multi_client_device_idx, ((region_id) as i32), (((&raw mut (nested_reg_idx))) as *mut i32));
            if (rc) != 0 {
                break '__lbl_end;
            }
            rc = cam_smmu_retrieve_region_info(cb_info, region_id, subregion_id, nested_reg_idx, (((&raw mut (is_supported))) as *mut bool), (((&raw mut (ref_cnt))) as *mut *mut i32), (((&raw mut (map_client_mask))) as *mut *mut u64), (((&raw mut (is_allocated))) as *mut *mut bool), (((&raw mut (region_info))) as *mut *mut cam_smmu_region_info));
            if (rc) != 0 {
                break '__lbl_end;
            }
            if (!(is_supported)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2144 as i32), ((b"region: %u not supported for this SMMU handle cb: %s\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
            if (!((*(is_allocated)))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2153 as i32), ((b"Trying to free region: %u that is not allocated on cb: %s\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_unlock_and_end;
            }
            { let __lp = (ref_cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            clear_bit(((multi_client_device_idx) as i64), ((map_client_mask) as *mut u64));
            if (((*(ref_cnt))) > ((0 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2163 as i32), ((b"Mapping for region: %u on cb: %s still in use refcnt: %d mapping_mask: 0x%x\0".as_ptr()) as *const u8), region_id, (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (*(ref_cnt)), (*(map_client_mask)));
 };
}
 };
                break '__lbl_unlock_and_end;
            }
            len = (*(region_info)).iova_len;
            start = (*(region_info)).iova_start;
            domain = (*(cb_info)).domain;
            unmapped = iommu_unmap(domain, start, len);
            if ((unmapped) != (len)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_phy_mem_region\0".as_ptr()) as *const u8), (2175 as i32), ((b"Only %zu unmapped out of total %zu\0".as_ptr()) as *const u8), unmapped, len);
 };
                rc = ((22 as i32)).wrapping_neg();
            }
            (*(is_allocated)) = ((0 as i32)) != 0;
            (*(ref_cnt)) = (0 as i32);
            (*(map_client_mask)) = (0 as u64);
        } // label: unlock_and_end
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    } // label: end
    return rc;
    0 as i32
}

// source line 2190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_io_region_info(mut smmu_hdl: i32, mut iova: *mut u64, mut len: *mut u64, mut discard_iova_start: *mut u64, mut discard_iova_len: *mut u64) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = (0 as i32);
    let mut nested_reg_idx: i32 = (0 as i32);
    let mut io_region: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    if (((((((((!(!(iova).is_null()))) || ((!(!(len).is_null()))))) || ((!(!(discard_iova_start).is_null()))))) || ((!(!(discard_iova_len).is_null()))))) || (((smmu_hdl) == (((1 as i32)).wrapping_neg())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_io_region_info\0".as_ptr()) as *const u8), (2200 as i32), ((b"Error: Input args are invalid\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_io_region_info\0".as_ptr()) as *const u8), (2209 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).io_support) != 0)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_io_region_info\0".as_ptr()) as *const u8), (2215 as i32), ((b"I/O memory not supported for this SMMU handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_smmu_get_multiregion_client_dev_idx((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), multi_client_device_idx, (3 as i32), (((&raw mut (nested_reg_idx))) as *mut i32));
    if (rc) != 0 {
        return rc;
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    io_region = (((((((&raw mut (((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).io_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
    (*(iova)) = ((*(io_region)).region_info).iova_start;
    (*(len)) = ((*(io_region)).region_info).iova_len;
    (*(discard_iova_start)) = ((*(io_region)).region_info).discard_iova_start;
    (*(discard_iova_len)) = ((*(io_region)).region_info).discard_iova_len;
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_io_region_info\0".as_ptr()) as *const u8), (2237 as i32), ((b"I/O area for hdl = %x Region:[%pK %zu] Discard:[%pK %zu]\0".as_ptr()) as *const u8), smmu_hdl, (*(iova)), (*(len)), (*(discard_iova_start)), (*(discard_iova_len)));
 };
}
 };
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_region_info(mut smmu_hdl: i32, mut region_id: u32, mut region_info: *mut cam_smmu_region_info) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = (0 as i32);
    let mut nested_reg_idx: i32 = (0 as i32);
    let mut cb: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    if (!(!(region_info).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2251 as i32), ((b"Invalid params\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((smmu_hdl) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2256 as i32), ((b"Invalid handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2264 as i32), ((b"Handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (cam_smmu_get_multiregion_client_dev_idx((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), multi_client_device_idx, ((region_id) as i32), (((&raw mut (nested_reg_idx))) as *mut i32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    cb = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
    if (!(!(cb).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2275 as i32), ((b"SMMU context bank pointer invalid\0".as_ptr()) as *const u8));
 };
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    match ((region_id) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
                if (!(((*(cb)).firmware_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2285 as i32), ((b"Firmware not supported\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                nested_reg_info = (((((((&raw mut ((*(cb)).firmware_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                (*(region_info)).iova_start = ((*(nested_reg_info)).region_info).iova_start;
                (*(region_info)).iova_len = ((*(nested_reg_info)).region_info).iova_len;
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
                if (!(((*(cb)).shared_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2300 as i32), ((b"Shared mem not supported\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                nested_reg_info = (((((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                (*(region_info)).iova_start = ((*(nested_reg_info)).region_info).iova_start;
                (*(region_info)).iova_len = ((*(nested_reg_info)).region_info).iova_len;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (!(((*(cb)).scratch_buf_support) != 0)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2313 as i32), ((b"Scratch memory not supported\0".as_ptr()) as *const u8));
 };
                mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                return ((19 as i32)).wrapping_neg();
            }
            (*(region_info)).iova_start = ((*(cb)).scratch_info).iova_start;
            (*(region_info)).iova_len = ((*(cb)).scratch_info).iova_len;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            {
                let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
                if (!(((*(cb)).io_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2325 as i32), ((b"IO memory not supported\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                nested_reg_info = (((((((&raw mut ((*(cb)).io_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                (*(region_info)).iova_start = ((*(nested_reg_info)).region_info).iova_start;
                (*(region_info)).iova_len = ((*(nested_reg_info)).region_info).iova_len;
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (!(((*(cb)).secheap_support) != 0)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2338 as i32), ((b"Secondary heap not supported\0".as_ptr()) as *const u8));
 };
                mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                return ((19 as i32)).wrapping_neg();
            }
            (*(region_info)).iova_start = ((*(cb)).secheap_info).iova_start;
            (*(region_info)).iova_len = ((*(cb)).secheap_info).iova_len;
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
                if (!(((*(cb)).fwuncached_region_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (2 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2350 as i32), ((b"FW uncached region not supported\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                nested_reg_info = (((((((&raw mut ((*(cb)).fwuncached_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                (*(region_info)).iova_start = ((*(nested_reg_info)).region_info).iova_start;
                (*(region_info)).iova_len = ((*(nested_reg_info)).region_info).iova_len;
            }
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            {
                let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
                if (!(((*(cb)).device_region_support) != 0)) {
                    { cam_print_log((3 as i32), (6 as i32), (2 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2365 as i32), ((b"device memory region not supported\0".as_ptr()) as *const u8));
 };
                    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
                    return ((19 as i32)).wrapping_neg();
                }
                nested_reg_info = (((((((&raw mut ((*(cb)).device_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                (*(region_info)).iova_start = ((*(nested_reg_info)).region_info).iova_start;
                (*(region_info)).iova_len = ((*(nested_reg_info)).region_info).iova_len;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_region_info\0".as_ptr()) as *const u8), (2378 as i32), ((b"Invalid region id: %d for smmu hdl: %X\0".as_ptr()) as *const u8), smmu_hdl, region_id);
 };
            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_reserve_buf_region(mut region: u32, mut smmu_hdl: i32, mut buf: *mut dma_buf, mut iova: *mut u64, mut request_len: *mut u64) -> i32 {
    let mut cb_info: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut buf_info: *mut region_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut region_buf_info);
    let mut region_info: *mut cam_smmu_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
    let mut subregion_info: *mut cam_smmu_subregion_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
    let mut is_buf_allocated: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut region_supported: bool = false;
    let mut size: i64 = 0 as i64;
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut prot: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = 0 as i32;
    let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    '__lbl_err_out: {
        '__lbl_err_put: {
            '__lbl_err_detach: {
                '__lbl_err_unmap_sg: {
                    buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut region_buf_info);
                    region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
                    subregion_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
                    size = (0 as i64);
                    rc = (0 as i32);
                    nested_reg_idx = (0 as i32);
                    idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
                    multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
                    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2406 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    cb_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
                    rc = cam_smmu_get_multiregion_client_dev_idx(cb_info, multi_client_device_idx, ((region) as i32), (((&raw mut (nested_reg_idx))) as *mut i32));
                    if (rc) != 0 {
                        return rc;
                    }
                    if ((region) == ((((4 as i32)) as u32))) {
                        region_supported = ((*(cb_info)).secheap_support) != 0;
                    } else {
                        if ((region) == ((((6 as i32)) as u32))) {
                            region_supported = ((*(cb_info)).fwuncached_region_support) != 0;
                        } else {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2422 as i32), ((b"Region not supported for reserving %d\0".as_ptr()) as *const u8), region);
 };
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    if (!(region_supported)) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2428 as i32), ((b"Reserve for region %d not supported\0".as_ptr()) as *const u8), region);
 };
                        return ((22 as i32)).wrapping_neg();
                    }
                    mutex_lock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                    if ((region) == ((((4 as i32)) as u32))) {
                        is_buf_allocated = (((&raw mut (*(cb_info)).is_secheap_allocated)) as *mut bool);
                        buf_info = (((&raw mut ((*(cb_info)).secheap_info).buf_info)) as *mut region_buf_info);
                        region_info = (((&raw mut (*(cb_info)).secheap_info)) as *mut cam_smmu_region_info);
                    } else {
                        if ((region) == ((((6 as i32)) as u32))) {
                            nested_reg_info = (((((((&raw mut ((*(cb_info)).fwuncached_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
                            if (*(nested_reg_info)).subregion_support {
                                subregion_info = cam_smmu_find_subregion((0 as u32), (((&raw mut (*(nested_reg_info)).subregions)) as *mut cam_smmu_subregion_info));
                                if IS_ERR_OR_NULL(((subregion_info) as *const core::ffi::c_void)) {
                                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2451 as i32), ((b"Failed to find free uncached subregion on cb: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                                    mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                                    return ((22 as i32)).wrapping_neg();
                                }
                                region_info = (((&raw mut (*(subregion_info)).subregion_info)) as *mut cam_smmu_region_info);
                                buf_info = (((&raw mut ((*(subregion_info)).subregion_info).buf_info)) as *mut region_buf_info);
                                is_buf_allocated = (((&raw mut (*(subregion_info)).is_allocated)) as *mut bool);
                            } else {
                                region_info = (((&raw mut (*(nested_reg_info)).region_info)) as *mut cam_smmu_region_info);
                                buf_info = (((&raw mut ((*(nested_reg_info)).region_info).buf_info)) as *mut region_buf_info);
                                is_buf_allocated = (((&raw mut (*(nested_reg_info)).is_allocated)) as *mut bool);
                            }
                        } else {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2465 as i32), ((b"Region not supported for reserving %d\0".as_ptr()) as *const u8), region);
 };
                            mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                    if (*(is_buf_allocated)) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2472 as i32), ((b"Trying to allocate twice for region %d\0".as_ptr()) as *const u8), region);
 };
                        rc = ((12 as i32)).wrapping_neg();
                        mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                        return rc;
                    }
                    if IS_ERR_OR_NULL(((buf) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2481 as i32), ((b"Error: dma get buf failed. rc = %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_err_out;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2486 as i32), ((b"Map region=%d iova=0x%x len=0x%x\0".as_ptr()) as *const u8), region, (*(region_info)).iova_start, (*(region_info)).iova_len);
 };
}
 };
                    (*(buf_info)).buf = buf;
                    (*(buf_info)).attach = dma_buf_attach((*(buf_info)).buf, (*(cb_info)).dev);
                    if IS_ERR_OR_NULL((((*(buf_info)).attach) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(buf_info)).attach) as *const core::ffi::c_void))) as i32);
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2493 as i32), ((b"Error: dma buf attach failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err_put;
                    }
                    (*(buf_info)).table = cam_compat_dmabuf_map_attach((*(buf_info)).attach, (0 as u32));
                    if IS_ERR_OR_NULL((((*(buf_info)).table) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err((((*(buf_info)).table) as *const core::ffi::c_void))) as i32);
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2501 as i32), ((b"Error: dma buf map attachment failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err_detach;
                    }
                    prot = (3 as i32);
                    if (iommu_cb_set).force_cache_allocs {
                        { let __old = prot; let __nv = (__old | ((4 as i32))); prot = __nv; __nv };
                    }
                    size = cam_iommu_map_sg((*(cb_info)).domain, (*(region_info)).iova_start, (*((*(buf_info)).table)).sgl, (((*((*(buf_info)).table)).orig_nents) as u64), prot);
                    if ((((size) < ((0 as i64)))) || ((((*(region_info)).iova_len) < (((size) as u64))))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_reserve_buf_region\0".as_ptr()) as *const u8), (2517 as i32), ((b"IOMMU mapping failed for size=%zu available iova_len=%zu\0".as_ptr()) as *const u8), size, (*(region_info)).iova_len);
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_err_unmap_sg;
                    }
                    (*(iova)) = (((((*(region_info)).iova_start) as u32)) as u64);
                    (*(request_len)) = ((size) as u64);
                    (*(is_buf_allocated)) = ((1 as i32)) != 0;
                    mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                    return rc;
                } // label: err_unmap_sg
                cam_compat_dmabuf_unmap_attach((*(buf_info)).attach, (*(buf_info)).table, (0 as u32));
            } // label: err_detach
            dma_buf_detach((*(buf_info)).buf, (*(buf_info)).attach);
        } // label: err_put
        dma_buf_put((*(buf_info)).buf);
    } // label: err_out
    mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_release_buf_region(mut region: u32, mut smmu_hdl: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut multi_client_device_idx: i32 = 0 as i32;
    let mut nested_reg_idx: i32 = (0 as i32);
    let mut size: u64 = (0 as u64);
    let mut buf_info: *mut region_buf_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut region_buf_info);
    let mut cb_info: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut is_buf_allocated: *mut bool = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool);
    let mut region_supported: bool = false;
    let mut region_info: *mut cam_smmu_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_region_info);
    let mut subregion_info: *mut cam_smmu_subregion_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
    idx = ((((((((((smmu_hdl) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    multi_client_device_idx = ((smmu_hdl) >> (((28 as i32)) as u32));
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2562 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, smmu_hdl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cb_info = (((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info);
    if (cam_smmu_get_multiregion_client_dev_idx(cb_info, multi_client_device_idx, ((region) as i32), (((&raw mut (nested_reg_idx))) as *mut i32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((region) == ((((4 as i32)) as u32))) {
        region_supported = ((*(cb_info)).secheap_support) != 0;
    } else {
        if ((region) == ((((6 as i32)) as u32))) {
            region_supported = ((*(cb_info)).fwuncached_region_support) != 0;
        } else {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2577 as i32), ((b"Region not supported for release %d\0".as_ptr()) as *const u8), region);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (!(region_supported)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2582 as i32), ((b"region: %d not supported\0".as_ptr()) as *const u8), region);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
    if ((region) == ((((4 as i32)) as u32))) {
        is_buf_allocated = (((&raw mut (*(cb_info)).is_secheap_allocated)) as *mut bool);
        buf_info = (((&raw mut ((*(cb_info)).secheap_info).buf_info)) as *mut region_buf_info);
        region_info = (((&raw mut (*(cb_info)).secheap_info)) as *mut cam_smmu_region_info);
    } else {
        if ((region) == ((((6 as i32)) as u32))) {
            let mut nested_reg_info: *mut cam_smmu_nested_region_info = (((((((&raw mut ((*(cb_info)).fwuncached_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((nested_reg_idx) as isize))) as *mut cam_smmu_nested_region_info);
            if (*(nested_reg_info)).subregion_support {
                subregion_info = cam_smmu_find_subregion((0 as u32), (((&raw mut (*(nested_reg_info)).subregions)) as *mut cam_smmu_subregion_info));
                if IS_ERR_OR_NULL(((subregion_info) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2602 as i32), ((b"Failed to find uncached subregion on cb: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                    mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
                    return ((22 as i32)).wrapping_neg();
                }
                is_buf_allocated = (((&raw mut (*(subregion_info)).is_allocated)) as *mut bool);
                buf_info = (((&raw mut ((*(subregion_info)).subregion_info).buf_info)) as *mut region_buf_info);
                region_info = (((&raw mut (*(subregion_info)).subregion_info)) as *mut cam_smmu_region_info);
            } else {
                is_buf_allocated = (((&raw mut (*(nested_reg_info)).is_allocated)) as *mut bool);
                buf_info = (((&raw mut ((*(nested_reg_info)).region_info).buf_info)) as *mut region_buf_info);
                region_info = (((&raw mut (*(nested_reg_info)).region_info)) as *mut cam_smmu_region_info);
            }
        } else {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2617 as i32), ((b"Region not supported for release %d\0".as_ptr()) as *const u8), region);
 };
            mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (!((*(is_buf_allocated)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2625 as i32), ((b"Trying to release freed region cb: %s region: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb_info)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region);
 };
        mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
        return ((12 as i32)).wrapping_neg();
    }
    size = iommu_unmap((*(cb_info)).domain, (*(region_info)).iova_start, (*(region_info)).iova_len);
    if ((size) != ((*(region_info)).iova_len)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_release_buf_region\0".as_ptr()) as *const u8), (2636 as i32), ((b"Failed: Unmapped = %zu, requested = %zu\0".as_ptr()) as *const u8), size, (*(region_info)).iova_len);
 };
    }
    cam_compat_dmabuf_unmap_attach((*(buf_info)).attach, (*(buf_info)).table, (0 as u32));
    dma_buf_detach((*(buf_info)).buf, (*(buf_info)).attach);
    (*(is_buf_allocated)) = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(cb_info)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2649
unsafe extern "C" fn cam_smmu_util_return_map_entry(mut entry: *mut cam_smmu_buffer_tracker) -> i32 {
    spin_lock_bh((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head));
    spin_unlock_bh((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 2658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_buffer_tracker_putref(mut track_list: *mut list_head) {
    let mut buffer_tracker: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    let mut temp: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    if (iommu_cb_set).is_track_buf_disabled {
        return;
    }
    if (((!(!(track_list).is_null()))) || ((list_empty(((track_list) as *const list_head))) != 0)) {
        return;
    }
    {
        { { let __v: *mut cam_smmu_buffer_tracker = { {
}
((((((((*(track_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) }; buffer_tracker = __v; __v }; { let __v: *mut cam_smmu_buffer_tracker = { {
}
(((((((((*(buffer_tracker)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cam_smmu_buffer_tracker = temp; buffer_tracker = __v; __v }; { let __v: *mut cam_smmu_buffer_tracker = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(buffer_tracker)).list)) as *mut list_head)) as *const list_head), ((track_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(!(buffer_tracker).is_null()))) || ((!(!((*(buffer_tracker)).ref_count).is_null())))) {
                continue '__kf_loop_1;
            }
            if refcount_dec_and_test((((&raw mut (*((*(buffer_tracker)).ref_count)).refcount)) as *mut refcount_struct)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_buffer_tracker_putref\0".as_ptr()) as *const u8), (2675 as i32), ((b"[SMMU_BT] Unexpected - buffer reference [fd: 0x%x ino: 0x%x cb: %s] zeroed prior to unmap invocation\0".as_ptr()) as *const u8), (*(buffer_tracker)).ion_fd, (*(buffer_tracker)).i_ino, (*(buffer_tracker)).cb_name);
 };
            } else {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_buffer_tracker_putref\0".as_ptr()) as *const u8), (2681 as i32), ((b"[SMMU_BT] kref_count after put, [fd: 0x%x ino: 0x%x cb: %s], count: %d\0".as_ptr()) as *const u8), (*(buffer_tracker)).ion_fd, (*(buffer_tracker)).i_ino, (*(buffer_tracker)).cb_name, kref_read((((*(buffer_tracker)).ref_count) as *const kref)));
 };
}
 };
            }
            list_del_init((((&raw mut (*(buffer_tracker)).list)) as *mut list_head));
            cam_smmu_util_return_map_entry(buffer_tracker);
        }
    }
}

// source line 2691
unsafe extern "C" fn cam_smmu_map_buffer_validate(mut buf: *mut dma_buf, mut idx: i32, mut multi_client_device_idx: i32, mut dma_dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32, mut dis_delayed_unmap: bool, mut mapping_info: *mut *mut cam_dma_buff_info) -> i32 {
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut size: i64 = 0 as i64;
    let mut iova: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut prot: i32 = 0 as i32;
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        '__lbl_err_detach: {
            '__lbl_err_unmap_sg: {
                '__lbl_err_alloc: {
                    attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                    table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                    iova = (0 as u64);
                    rc = (0 as i32);
                    prot = (0 as i32);
                    microsec = (0 as i64);
                    if IS_ERR_OR_NULL(((buf) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((buf) as *const core::ffi::c_void))) as i32);
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2708 as i32), ((b"Error: dma get buf failed. rc = %d\0".as_ptr()) as *const u8), rc);
 };
                        break '__lbl_err_out;
                    }
                    if (!(!(mapping_info).is_null())) {
                        rc = ((22 as i32)).wrapping_neg();
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2714 as i32), ((b"Error: mapping_info is invalid\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err_out;
                    }
                    if ((iommu_cb_set).debug_cfg).map_profile_enable {
                        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
                    }
                    attach = dma_buf_attach(buf, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev);
                    if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((attach) as *const core::ffi::c_void))) as i32);
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2724 as i32), ((b"Error: dma buf attach failed\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err_out;
                    }
                    if ((region_id) == ((((1 as i32)) as u32))) {
                        table = cam_compat_dmabuf_map_attach(attach, dma_dir);
                        if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err(((table) as *const core::ffi::c_void))) as i32);
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2732 as i32), ((b"Error: dma map attachment failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_detach;
                        }
                        if (!(!((*(table)).sgl).is_null())) {
                            rc = ((22 as i32)).wrapping_neg();
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2738 as i32), ((b"Error: table sgl is null\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_unmap_sg;
                        }
                        domain = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).domain;
                        if (!(!(domain).is_null())) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2744 as i32), ((b"CB has no domain set\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_unmap_sg;
                        }
                        rc = cam_smmu_alloc_iova((*(len_ptr)), multi_client_device_idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, (((&raw mut (iova))) as *mut u64));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2754 as i32), ((b"IOVA alloc failed for shared memory, size=%zu, idx=%d, handle=%d\0".as_ptr()) as *const u8), (*(len_ptr)), idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle);
 };
                            break '__lbl_err_unmap_sg;
                        }
                        prot = (3 as i32);
                        if (iommu_cb_set).force_cache_allocs {
                            { let __old = prot; let __nv = (__old | ((4 as i32))); prot = __nv; __nv };
                        }
                        size = cam_iommu_map_sg(domain, iova, (*(table)).sgl, (((*(table)).orig_nents) as u64), prot);
                        if ((((size) < ((0 as i64)))) || (((((size) as u64)) < ((*(len_ptr)))))) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2764 as i32), ((b"IOMMU mapping failed\0".as_ptr()) as *const u8));
 };
                            rc = cam_smmu_free_iova(iova, ((size) as u64), multi_client_device_idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle);
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2769 as i32), ((b"IOVA free failed\0".as_ptr()) as *const u8));
 };
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_unmap_sg;
                        } else {
                            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2775 as i32), ((b"iommu_map_sg returned iova=%pK, size=%zu\0".as_ptr()) as *const u8), iova, size);
 };
}
 };
                            (*(paddr_ptr)) = iova;
                            (*(len_ptr)) = ((size) as u64);
                        }
                        { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_mapping_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(len_ptr))); *__lp = __nv; __nv };
                    } else {
                        if ((region_id) == ((((3 as i32)) as u32))) {
                            if (!(dis_delayed_unmap)) {
                                { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((131072 as u64))); *__lp = __nv; __nv };
                            }
                            table = cam_compat_dmabuf_map_attach(attach, dma_dir);
                            if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                                rc = ((__kforge_ptr_err(((table) as *const core::ffi::c_void))) as i32);
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2788 as i32), ((b"Error: dma map attachment failed, size=%zu, rc %d dma_dir %d\0".as_ptr()) as *const u8), (*(buf)).size, rc, dma_dir);
 };
                                break '__lbl_err_detach;
                            }
                            (*(paddr_ptr)) = (*((*(table)).sgl)).dma_address;
                            (*(len_ptr)) = (*(buf)).size;
                            { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).io_mapping_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((*(len_ptr))); *__lp = __nv; __nv };
                        } else {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2796 as i32), ((b"Error: Wrong region id passed\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_detach;
                        }
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2805 as i32), ((b"DMA buf: %pK, device: %pK, attach: %pK, table: %pK\0".as_ptr()) as *const u8), ((buf) as *mut core::ffi::c_void), ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev) as *mut core::ffi::c_void), ((attach) as *mut core::ffi::c_void), ((table) as *mut core::ffi::c_void));
 };
}
 };
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2808 as i32), ((b"table sgl: %pK, rc: %d, dma_address: 0x%x\0".as_ptr()) as *const u8), (((*(table)).sgl) as *mut core::ffi::c_void), rc, (((*((*(table)).sgl)).dma_address) as u32));
 };
}
 };
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2811 as i32), ((b"iova=%pK, region_id=%d, paddr=0x%llx, len=%zu, dma_map_attrs=%d\0".as_ptr()) as *const u8), iova, region_id, (*(paddr_ptr)), (*(len_ptr)), (*(attach)).dma_map_attrs);
 };
}
 };
                    if ((iommu_cb_set).debug_cfg).map_profile_enable {
                        ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
                        { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                        trace_cam_log_event(((b"SMMUMapProfile\0".as_ptr()) as *const u8), ((b"size and time in micro\0".as_ptr()) as *const u8), (*(len_ptr)), ((microsec) as u64));
                    }
                    (*(mapping_info)) = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((136u64), (3264 as u32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2821 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_dma_buff_info);
                    if (!(!((*(mapping_info))).is_null())) {
                        rc = ((28 as i32)).wrapping_neg();
                        break '__lbl_err_alloc;
                    }
                    (*((*(mapping_info)))).buf = buf;
                    (*((*(mapping_info)))).attach = attach;
                    (*((*(mapping_info)))).table = table;
                    (*((*(mapping_info)))).paddr = (*(paddr_ptr));
                    (*((*(mapping_info)))).len = (*(len_ptr));
                    (*((*(mapping_info)))).dir = dma_dir;
                    (*((*(mapping_info)))).map_count = (1 as i32);
                    (*((*(mapping_info)))).region_id = region_id;
                    (*((*(mapping_info)))).multi_client_device_idx = multi_client_device_idx;
                    if (((!(((*(paddr_ptr))) != 0))) || ((!(((*(len_ptr))) != 0)))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2838 as i32), ((b"Error: Space Allocation failed\0".as_ptr()) as *const u8));
 };
                        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(mapping_info))) as *const core::ffi::c_void)); } } else { { kvfree((((*(mapping_info))) as *const core::ffi::c_void)); } });
                        (*(mapping_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
                        rc = ((28 as i32)).wrapping_neg();
                        break '__lbl_err_alloc;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_validate\0".as_ptr()) as *const u8), (2848 as i32), ((b"idx=%d, dma_buf=%pK, dev=%pOFfp, paddr=0x%llx, len=%zu\0".as_ptr()) as *const u8), idx, buf, (*(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev)).of_node, (*(paddr_ptr)), (*(len_ptr)));
 };
}
 };
                    if ((region_id) == ((((1 as i32)) as u32))) {
                        cam_compat_dmabuf_unmap_attach(attach, table, dma_dir);
                    }
                    return (0 as i32);
                } // label: err_alloc
                if ((region_id) == ((((1 as i32)) as u32))) {
                    cam_smmu_free_iova(iova, ((size) as u64), multi_client_device_idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle);
                    iommu_unmap(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).domain, (*(paddr_ptr)), (*(len_ptr)));
                }
            } // label: err_unmap_sg
            cam_compat_dmabuf_unmap_attach(attach, table, dma_dir);
        } // label: err_detach
        dma_buf_detach(buf, attach);
    } // label: err_out
    return rc;
    0 as i32
}

// source line 2876
unsafe extern "C" fn cam_smmu_map_buffer_and_add_to_list(mut handle: i32, mut ion_fd: i32, mut dis_delayed_unmap: bool, mut dma_dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32, mut is_internal: bool, mut buf: *mut dma_buf, mut ref_count: *mut *mut kref) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut idx: i32 = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    let mut multi_client_device_idx: i32 = ((handle) >> (((28 as i32)) as u32));
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    rc = cam_smmu_map_buffer_validate(buf, idx, multi_client_device_idx, dma_dir, paddr_ptr, len_ptr, region_id, dis_delayed_unmap, (((&raw mut (mapping_info))) as *mut *mut cam_dma_buff_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_buffer_and_add_to_list\0".as_ptr()) as *const u8), (2890 as i32), ((b"buffer validation failure\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(mapping_info)).ion_fd = ion_fd;
    (*(mapping_info)).i_ino = (*(file_inode((((*(buf)).file) as *const file)))).i_ino;
    (*(mapping_info)).is_internal = is_internal;
    kref_init((((&raw mut (*(mapping_info)).ref_count)) as *mut kref));
    (*(ref_count)) = (((&raw mut (*(mapping_info)).ref_count)) as *mut kref);
    ktime_get_real_ts64((((&raw mut (*(mapping_info)).ts)) as *mut timespec64));
    list_add((((&raw mut (*(mapping_info)).list)) as *mut list_head), (((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head));
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_buffer_and_add_to_list\0".as_ptr()) as *const u8), (2904 as i32), ((b"fd %d i_ino %lu dmabuf %pK\0".as_ptr()) as *const u8), ion_fd, (*(mapping_info)).i_ino, buf);
 };
}
 };
    cam_smmu_update_monitor_array((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), ((1 as i32)) != 0, mapping_info);
    return (0 as i32);
}

// source line 2912
unsafe extern "C" fn cam_smmu_map_kernel_buffer_and_add_to_list(mut handle: i32, mut buf: *mut dma_buf, mut dma_dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32) -> i32 {
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    let mut idx: i32 = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    let mut multi_client_device_idx: i32 = ((handle) >> (((28 as i32)) as u32));
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    rc = cam_smmu_map_buffer_validate(buf, idx, multi_client_device_idx, dma_dir, paddr_ptr, len_ptr, region_id, ((0 as i32)) != 0, (((&raw mut (mapping_info))) as *mut *mut cam_dma_buff_info));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_buffer_and_add_to_list\0".as_ptr()) as *const u8), (2926 as i32), ((b"buffer validation failure\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(mapping_info)).ion_fd = ((1 as i32)).wrapping_neg();
    (*(mapping_info)).i_ino = (*(file_inode((((*(buf)).file) as *const file)))).i_ino;
    ktime_get_real_ts64((((&raw mut (*(mapping_info)).ts)) as *mut timespec64));
    list_add((((&raw mut (*(mapping_info)).list)) as *mut list_head), (((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head));
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_kernel_buffer_and_add_to_list\0".as_ptr()) as *const u8), (2939 as i32), ((b"fd %d i_ino %lu dmabuf %pK\0".as_ptr()) as *const u8), (*(mapping_info)).ion_fd, (*(mapping_info)).i_ino, buf);
 };
}
 };
    cam_smmu_update_monitor_array((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), ((1 as i32)) != 0, mapping_info);
    return (0 as i32);
}

// source line 2948
unsafe extern "C" fn cam_smmu_unmap_buf_and_remove_from_list(mut mapping_info: *mut cam_dma_buff_info, mut idx: i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut ts1: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    if (((((!(!((*(mapping_info)).buf).is_null()))) || ((!(!((*(mapping_info)).table).is_null()))))) || ((!(!((*(mapping_info)).attach).is_null())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2963 as i32), ((b"Error: Invalid params dev = %pK, table = %pK\0".as_ptr()) as *const u8), ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev) as *mut core::ffi::c_void), (((*(mapping_info)).table) as *mut core::ffi::c_void));
 };
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2966 as i32), ((b"Error:dma_buf = %pK, attach = %pK\0".as_ptr()) as *const u8), (((*(mapping_info)).buf) as *mut core::ffi::c_void), (((*(mapping_info)).attach) as *mut core::ffi::c_void));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cam_smmu_update_monitor_array((((((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))) as *mut cam_context_bank_info), ((0 as i32)) != 0, mapping_info);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2976 as i32), ((b"region_id=%d, paddr=0x%llx, len=%d, dma_map_attrs=%d\0".as_ptr()) as *const u8), (*(mapping_info)).region_id, (*(mapping_info)).paddr, (*(mapping_info)).len, (*((*(mapping_info)).attach)).dma_map_attrs);
 };
}
 };
    if ((iommu_cb_set).debug_cfg).map_profile_enable {
        ktime_get_real_ts64((((&raw mut (ts1))) as *mut timespec64));
    }
    if (((*(mapping_info)).region_id) == ((((1 as i32)) as u32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2984 as i32), ((b"Removing SHARED buffer paddr = 0x%llx, len = %zu\0".as_ptr()) as *const u8), (*(mapping_info)).paddr, (*(mapping_info)).len);
 };
}
 };
        domain = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).domain;
        size = iommu_unmap(domain, (*(mapping_info)).paddr, (*(mapping_info)).len);
        if ((size) != ((*(mapping_info)).len)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2993 as i32), ((b"IOMMU unmap failed\0".as_ptr()) as *const u8));
 };
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (2996 as i32), ((b"Unmapped = %zu, requested = %zu\0".as_ptr()) as *const u8), size, (*(mapping_info)).len);
 };
        }
        rc = cam_smmu_free_iova((*(mapping_info)).paddr, (*(mapping_info)).len, (*(mapping_info)).multi_client_device_idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (3004 as i32), ((b"IOVA free failed\0".as_ptr()) as *const u8));
 };
        }
        { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_mapping_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((*(mapping_info)).len); *__lp = __nv; __nv };
    } else {
        if (((*(mapping_info)).region_id) == ((((3 as i32)) as u32))) {
            if (*(mapping_info)).is_internal {
                { let __lp = ((&raw mut (*((*(mapping_info)).attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
            }
            cam_compat_dmabuf_unmap_attach((*(mapping_info)).attach, (*(mapping_info)).table, (*(mapping_info)).dir);
            { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).io_mapping_size)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_sub((*(mapping_info)).len); *__lp = __nv; __nv };
        }
    }
    dma_buf_detach((*(mapping_info)).buf, (*(mapping_info)).attach);
    if ((iommu_cb_set).debug_cfg).map_profile_enable {
        ktime_get_real_ts64((((&raw mut (ts2))) as *mut timespec64));
        { microsec = (0 as i64);
if (((ts2).tv_nsec) >= ((ts1).tv_nsec)) {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_sub((ts1).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts2).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts1).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts2).tv_sec).wrapping_sub((ts1).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
        trace_cam_log_event(((b"SMMUUnmapProfile\0".as_ptr()) as *const u8), ((b"size and time in micro\0".as_ptr()) as *const u8), (*(mapping_info)).len, ((microsec) as u64));
    }
    (*(mapping_info)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    list_del_init((((&raw mut (*(mapping_info)).list)) as *mut list_head));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((mapping_info) as *const core::ffi::c_void)); } } else { { kvfree(((mapping_info) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 3037
unsafe extern "C" fn cam_smmu_util_get_free_map_entry(mut entry: *mut *mut cam_smmu_buffer_tracker) -> i32 {
    spin_lock_bh((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
    if (list_empty((((((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head)) as *const list_head))) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (2 as i32), ((b"cam_smmu_util_get_free_map_entry\0".as_ptr()) as *const u8), (3041 as i32), ((b"[SMMU_BT] Not enough mem to track buffer\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
        return ((12 as i32)).wrapping_neg();
    }
    (*(entry)) = { {
}
((((((((*((((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_smmu_buffer_tracker) };
    list_del_init((((&raw mut (*((*(entry)))).list)) as *mut list_head));
    spin_unlock_bh((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 3055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_add_buf_to_track_list(mut ion_fd: i32, mut inode: u64, mut ref_count: *mut *mut kref, mut buf_tracker: *mut list_head, mut idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut buf: *mut cam_smmu_buffer_tracker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_buffer_tracker);
    if (iommu_cb_set).is_track_buf_disabled {
        return rc;
    }
    rc = cam_smmu_util_get_free_map_entry((((&raw mut (buf))) as *mut *mut cam_smmu_buffer_tracker));
    if ((rc) == (((12 as i32)).wrapping_neg())) {
        rc = (0 as i32);
        return rc;
    }
    kref_get((*(ref_count)));
    (*(buf)).ion_fd = ion_fd;
    (*(buf)).i_ino = inode;
    (*(buf)).ref_count = (*(ref_count));
    (*(buf)).cb_name = (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize));
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_add_buf_to_track_list\0".as_ptr()) as *const u8), (3079 as i32), ((b"[SMMU_BT] ref_cnt increased for fd 0x%x, ino 0x%x: %d, cb: %s\0".as_ptr()) as *const u8), (*(buf)).ion_fd, (*(buf)).i_ino, kref_read((((*(buf)).ref_count) as *const kref)), (*(buf)).cb_name);
 };
}
 };
    list_add((((&raw mut (*(buf)).list)) as *mut list_head), buf_tracker);
    return rc;
}

// source line 3086
unsafe extern "C" fn cam_smmu_check_fd_in_list(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut ts_mapping: *mut *mut timespec64, mut inode: *mut u64, mut ref_count: *mut *mut kref) -> u32 {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut i_ino: u64 = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                (*(paddr_ptr)) = (*(mapping)).paddr;
                (*(len_ptr)) = (*(mapping)).len;
                (*(ts_mapping)) = (((&raw mut (*(mapping)).ts)) as *mut timespec64);
                (*(inode)) = i_ino;
                (*(ref_count)) = (((&raw mut (*(mapping)).ref_count)) as *mut kref);
                return (0 as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3110
unsafe extern "C" fn cam_smmu_user_reuse_fd_in_list(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut ts_mapping: *mut *mut timespec64, mut ref_count: *mut *mut kref) -> u32 {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut i_ino: u64 = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                (*(paddr_ptr)) = (*(mapping)).paddr;
                (*(len_ptr)) = (*(mapping)).len;
                (*(ts_mapping)) = (((&raw mut (*(mapping)).ts)) as *mut timespec64);
                { let __lp = ((&raw mut (*(mapping)).map_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(ref_count)) = (((&raw mut (*(mapping)).ref_count)) as *mut kref);
                return (0 as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3134
unsafe extern "C" fn cam_smmu_check_dma_buf_in_list(mut idx: i32, mut buf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64) -> u32 {
    let mut mapping: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_dma_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_dma_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(mapping)).buf) == (buf)) {
                (*(paddr_ptr)) = (*(mapping)).paddr;
                (*(len_ptr)) = (*(mapping)).len;
                return (0 as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3151
unsafe extern "C" fn cam_smmu_check_secure_fd_in_list(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut ref_count: *mut *mut kref) -> u32 {
    let mut mapping: *mut cam_sec_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
    let mut i_ino: u64 = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_sec_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                (*(paddr_ptr)) = (*(mapping)).paddr;
                (*(len_ptr)) = (*(mapping)).len;
                { let __lp = ((&raw mut (*(mapping)).map_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(ref_count)) = (((&raw mut (*(mapping)).ref_count)) as *mut kref);
                return (0 as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3175
unsafe extern "C" fn cam_smmu_validate_secure_fd_in_list(mut idx: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut inode: *mut u64, mut ref_count: *mut *mut kref) -> u32 {
    let mut mapping: *mut cam_sec_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
    let mut i_ino: u64 = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
    {
        mapping = { {
}
((((((((*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_sec_buff_info = { {
}
(((((((((*(mapping)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_sec_buff_info) }; mapping = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mapping)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(mapping)).ion_fd) == (ion_fd))) && ((((*(mapping)).i_ino) == (i_ino)))) {
                (*(paddr_ptr)) = (*(mapping)).paddr;
                (*(len_ptr)) = (*(mapping)).len;
                (*(inode)) = i_ino;
                (*(ref_count)) = (((&raw mut (*(mapping)).ref_count)) as *mut kref);
                return (0 as u32);
            }
        }
    }
    return (((1 as i32)) as u32);
}

// source line 3199
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_handle(mut identifier: *mut u8, mut handle_ptr: *mut i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(identifier).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_handle\0".as_ptr()) as *const u8), (3204 as i32), ((b"Error: iommu hardware name is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(handle_ptr).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_handle\0".as_ptr()) as *const u8), (3209 as i32), ((b"Error: handle pointer is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_smmu_create_add_handle_in_table(identifier, handle_ptr);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_handle\0".as_ptr()) as *const u8), (3217 as i32), ((b"Error: %s get handle fail, rc %d\0".as_ptr()) as *const u8), identifier, rc);
 };
    }
    return rc;
}

// source line 3223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_ops(mut handle: i32, mut ops: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut idx: i32 = 0 as i32;
    if ((handle) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_ops\0".as_ptr()) as *const u8), (3228 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_ops\0".as_ptr()) as *const u8), (3235 as i32), ((b"Error: Index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_ops\0".as_ptr()) as *const u8), (3243 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    match ((ops) as i128) {
        0 => '__kf_sw_1: {
            {
                ret = cam_smmu_attach(idx);
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                ret = cam_smmu_detach_device(idx);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_ops\0".as_ptr()) as *const u8), (3260 as i32), ((b"Error: idx = %d, ops = %d\0".as_ptr()) as *const u8), idx, ops);
 };
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return ret;
}

// source line 3268
unsafe extern "C" fn cam_smmu_alloc_scratch_buffer_add_to_list(mut idx: i32, mut virt_len: u64, mut phys_len: u64, mut iommu_dir: u32, mut virt_addr: *mut u64) -> i32 {
    let mut nents: u64 = 0 as u64;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    let mut unmapped: u64 = 0 as u64;
    let mut iova: u64 = 0 as u64;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_table_alloc: {
        '__lbl_err_sg_alloc: {
            '__lbl_err_page_alloc: {
                '__lbl_err_iommu_map: {
                    '__lbl_err_mapping_info: {
                        nents = { let __a: u64 = virt_len; let __b: u64 = phys_len; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                        mapping_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
                        iova = (0 as u64);
                        i = (0 as i32);
                        domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
                        table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3286 as i32), ((b"nents = %lu, idx = %d, virt_len  = %zx\0".as_ptr()) as *const u8), nents, idx, virt_len);
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3288 as i32), ((b"phys_len = %zx, iommu_dir = %d, virt_addr = %pK\0".as_ptr()) as *const u8), phys_len, iommu_dir, virt_addr);
 };
}
 };
                        table = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((16u64), (3264 as u32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3294 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((16u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut sg_table);
                        if (!(!(table).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_table_alloc;
                        }
                        rc = sg_alloc_table(table, ((nents) as u32), (3264 as u32));
                        if ((rc) < ((0 as i32))) {
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_err_sg_alloc;
                        }
                        page = { { let mut _res__1: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_pages_noprof((3264 as u32), ((get_order(phys_len)) as u32));
    {
    }
} else {
    _res__1 = alloc_pages_noprof((3264 as u32), ((get_order(phys_len)) as u32));
}
_res__1 } };
                        if (!(!(page).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_page_alloc;
                        }
                        {
                            { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(table)).sgl; sg = __v; __v } };
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
                                if !(((((i) as u32)) < ((*(table)).nents))) { break '__kf_loop_1; }
                                sg_set_page(sg, page, ((phys_len) as u32), (0 as u32));
                            }
                        }
                        domain = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).domain;
                        rc = cam_smmu_alloc_scratch_va((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).scratch_map)) as *mut scratch_mapping), virt_len, (((&raw mut (iova))) as *mut u64));
                        if ((rc) < ((0 as i32))) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3325 as i32), ((b"Could not find valid iova for scratch buffer\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_iommu_map;
                        }
                        if (iommu_cb_set).force_cache_allocs {
                            { let __old = iommu_dir; let __nv = (__old | ((((4 as i32)) as u32))); iommu_dir = __nv; __nv };
                        }
                        if ((((cam_iommu_map_sg(domain, iova, (*(table)).sgl, (((*(table)).nents) as u64), ((iommu_dir) as i32))) as u64)) != (virt_len)) {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3337 as i32), ((b"iommu_map_sg() failed\0".as_ptr()) as *const u8));
 };
                            break '__lbl_err_iommu_map;
                        }
                        mapping_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((136u64), (3264 as u32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3342 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } })) as *mut cam_dma_buff_info);
                        if (!(!(mapping_info).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_err_mapping_info;
                        }
                        (*(mapping_info)).ion_fd = (((3735928559 as u32)) as i32);
                        (*(mapping_info)).i_ino = (0 as u64);
                        (*(mapping_info)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
                        (*(mapping_info)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                        (*(mapping_info)).table = table;
                        (*(mapping_info)).paddr = iova;
                        (*(mapping_info)).len = virt_len;
                        (*(mapping_info)).iommu_dir = ((iommu_dir) as i32);
                        (*(mapping_info)).map_count = (1 as i32);
                        (*(mapping_info)).phys_len = phys_len;
                        (*(mapping_info)).region_id = (((2 as i32)) as u32);
                        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3362 as i32), ((b"paddr = %pK, len = %zx, phys_len = %zx\0".as_ptr()) as *const u8), (((*(mapping_info)).paddr) as *mut core::ffi::c_void), (*(mapping_info)).len, (*(mapping_info)).phys_len);
 };
}
 };
                        list_add((((&raw mut (*(mapping_info)).list)) as *mut list_head), (((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head));
                        (*(virt_addr)) = iova;
                        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3369 as i32), ((b"mapped virtual address = %lx\0".as_ptr()) as *const u8), (*(virt_addr)));
 };
}
 };
                        return (0 as i32);
                    } // label: err_mapping_info
                    unmapped = iommu_unmap(domain, iova, virt_len);
                    if ((unmapped) != (virt_len)) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_alloc_scratch_buffer_add_to_list\0".as_ptr()) as *const u8), (3376 as i32), ((b"Unmapped only %zx instead of %zx\0".as_ptr()) as *const u8), unmapped, virt_len);
 };
                    }
                } // label: err_iommu_map
                __free_pages(page, ((get_order(phys_len)) as u32));
            } // label: err_page_alloc
            sg_free_table(table);
        } // label: err_sg_alloc
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((table) as *const core::ffi::c_void)); } } else { { kvfree(((table) as *const core::ffi::c_void)); } });
    } // label: err_table_alloc
    return rc;
    0 as i32
}

// source line 3387
unsafe extern "C" fn cam_smmu_free_scratch_buffer_remove_from_list(mut mapping_info: *mut cam_dma_buff_info, mut idx: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut unmapped: u64 = 0 as u64;
    let mut domain: *mut iommu_domain = ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).domain;
    let mut scratch_map: *mut scratch_mapping = (((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).scratch_map)) as *mut scratch_mapping);
    if (!(!((*(mapping_info)).table).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_scratch_buffer_remove_from_list\0".as_ptr()) as *const u8), (3402 as i32), ((b"Error: Invalid params: dev = %pK, table = %pK\0".as_ptr()) as *const u8), ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev) as *mut core::ffi::c_void), (((*(mapping_info)).table) as *mut core::ffi::c_void));
 };
        return ((22 as i32)).wrapping_neg();
    }
    unmapped = iommu_unmap(domain, (*(mapping_info)).paddr, (*(mapping_info)).len);
    if ((unmapped) != ((*(mapping_info)).len)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_scratch_buffer_remove_from_list\0".as_ptr()) as *const u8), (3410 as i32), ((b"Unmapped only %zx instead of %zx\0".as_ptr()) as *const u8), unmapped, (*(mapping_info)).len);
 };
    }
    rc = cam_smmu_free_scratch_va(scratch_map, (*(mapping_info)).paddr, (*(mapping_info)).len);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_free_scratch_buffer_remove_from_list\0".as_ptr()) as *const u8), (3417 as i32), ((b"Error: Invalid iova while freeing scratch buffer\0".as_ptr()) as *const u8));
 };
        rc = ((22 as i32)).wrapping_neg();
    }
    __free_pages(sg_page((*((*(mapping_info)).table)).sgl), ((get_order((*(mapping_info)).phys_len)) as u32));
    sg_free_table((*(mapping_info)).table);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(mapping_info)).table) as *const core::ffi::c_void)); } } else { { kvfree((((*(mapping_info)).table) as *const core::ffi::c_void)); } });
    list_del_init((((&raw mut (*(mapping_info)).list)) as *mut list_head));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((mapping_info) as *const core::ffi::c_void)); } } else { { kvfree(((mapping_info) as *const core::ffi::c_void)); } });
    mapping_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    return rc;
}

// source line 3433
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_scratch_iova(mut handle: i32, mut dir: u32, mut paddr_ptr: *mut u64, mut virt_len: u64, mut phys_len: u64) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut iommu_dir: u32 = 0 as u32;
    '__lbl_error: {
        if (((((!(!(paddr_ptr).is_null()))) || ((!((virt_len) != 0))))) || ((!((phys_len) != 0)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3443 as i32), ((b"Error: Input pointer or lengths invalid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((virt_len) < (phys_len)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3448 as i32), ((b"Error: virt_len > phys_len\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((handle) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3453 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        iommu_dir = ((cam_smmu_translate_dir_to_iommu_dir(dir)) as u32);
        if ((iommu_dir) == (((((1 as i32)).wrapping_neg()) as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3460 as i32), ((b"Error: translate direction failed. dir = %d\0".as_ptr()) as *const u8), dir);
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3468 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3476 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).scratch_buf_support) != 0)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3483 as i32), ((b"Error: Context bank does not support scratch bufs\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3489 as i32), ((b"smmu handle = %x, idx = %d, dir = %d\0".as_ptr()) as *const u8), handle, idx, dir);
 };
}
 };
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3491 as i32), ((b"virt_len = %zx, phys_len  = %zx\0".as_ptr()) as *const u8), phys_len, virt_len);
 };
}
 };
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3496 as i32), ((b"Err:Dev %s should call SMMU attach before map buffer\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((virt_len) & ((4095 as u64)))) == ((0 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3503 as i32), ((b"Requested scratch buffer length not page aligned\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (!(((((virt_len) & (((phys_len).wrapping_sub((((1 as i32)) as u64)))))) == ((0 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3510 as i32), ((b"Requested virt length not aligned with phys length\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = cam_smmu_alloc_scratch_buffer_add_to_list(idx, virt_len, phys_len, iommu_dir, paddr_ptr);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_scratch_iova\0".as_ptr()) as *const u8), (3521 as i32), ((b"Error: mapping or add list fail\0".as_ptr()) as *const u8));
 };
        }
    } // label: error
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_put_scratch_iova(mut handle: i32, mut paddr: u64) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    '__lbl_handle_err: {
        rc = ((1 as i32)).wrapping_neg();
        if ((handle) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3536 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3545 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3553 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_handle_err;
        }
        if (!((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).scratch_buf_support) != 0)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3560 as i32), ((b"Error: Context bank does not support scratch buffers\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_handle_err;
        }
        mapping_info = cam_smmu_find_mapping_by_virt_address(idx, paddr);
        if (!(!(mapping_info).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3570 as i32), ((b"Error: Invalid params\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_handle_err;
        }
        rc = cam_smmu_free_scratch_buffer_remove_from_list(mapping_info, idx);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_scratch_iova\0".as_ptr()) as *const u8), (3578 as i32), ((b"Error: unmap or remove list fail\0".as_ptr()) as *const u8));
 };
            break '__lbl_handle_err;
        }
    } // label: handle_err
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3587
unsafe extern "C" fn cam_smmu_map_stage2_buffer_and_add_to_list(mut idx: i32, mut ion_fd: i32, mut dma_dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut dmabuf: *mut dma_buf, mut ref_count: *mut *mut kref) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut table: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut mapping_info: *mut cam_sec_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        '__lbl_err_detach: {
            '__lbl_err_unmap_sg: {
                rc = (0 as i32);
                attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
                table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
                (*(paddr_ptr)) = (0 as u64);
                (*(len_ptr)) = (0 as u64);
                attach = dma_buf_attach(dmabuf, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev);
                if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_buffer_and_add_to_list\0".as_ptr()) as *const u8), (3609 as i32), ((b"Error: dma buf attach failed, idx=%d, ion_fd=%d\0".as_ptr()) as *const u8), idx, ion_fd);
 };
                    rc = ((__kforge_ptr_err(((attach) as *const core::ffi::c_void))) as i32);
                    break '__lbl_err_out;
                }
                { let __lp = ((&raw mut (*(attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
                if ((if ((((((iommu_cb_set).csf_version).arch_ver) == ((((2 as i32)) as u32)))) && (((((iommu_cb_set).csf_version).max_ver) == ((((5 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    (*(attach)).dma_map_attrs = cam_update_dma_map_attributes((*(attach)).dma_map_attrs);
                }
                table = cam_compat_dmabuf_map_attach(attach, dma_dir);
                if IS_ERR_OR_NULL(((table) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_buffer_and_add_to_list\0".as_ptr()) as *const u8), (3622 as i32), ((b"Error: dma buf map attachment failed\0".as_ptr()) as *const u8));
 };
                    rc = ((__kforge_ptr_err(((table) as *const core::ffi::c_void))) as i32);
                    break '__lbl_err_detach;
                }
                if ((if ((((((iommu_cb_set).csf_version).arch_ver) == ((((2 as i32)) as u32)))) && (((((iommu_cb_set).csf_version).max_ver) == ((((5 as i32)) as u32))))) { (1 as i32) } else { (0 as i32) })) != 0 {
                    (*(paddr_ptr)) = (*((*(table)).sgl)).dma_address;
                } else {
                    (*(paddr_ptr)) = sg_phys((*(table)).sgl);
                }
                (*(len_ptr)) = (((*((*(table)).sgl)).dma_length) as u64);
                mapping_info = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((88u64), (3264 as u32), ((b"cam_smmu_map_stage2_buffer_and_add_to_list\0".as_ptr()) as *const u8), (3637 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((88u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sec_buff_info);
                if (!(!(mapping_info).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_unmap_sg;
                }
                (*(mapping_info)).ion_fd = ion_fd;
                (*(mapping_info)).i_ino = (*(file_inode((((*(dmabuf)).file) as *const file)))).i_ino;
                (*(mapping_info)).paddr = (*(paddr_ptr));
                (*(mapping_info)).len = (*(len_ptr));
                (*(mapping_info)).dir = dma_dir;
                (*(mapping_info)).map_count = (1 as i32);
                (*(mapping_info)).buf = dmabuf;
                (*(mapping_info)).attach = attach;
                (*(mapping_info)).table = table;
                kref_init((((&raw mut (*(mapping_info)).ref_count)) as *mut kref));
                (*(ref_count)) = (((&raw mut (*(mapping_info)).ref_count)) as *mut kref);
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_stage2_buffer_and_add_to_list\0".as_ptr()) as *const u8), (3659 as i32), ((b"idx=%d, ion_fd=%d, i_ino=%lu, dev=%pOFfp, paddr=0x%llx, len=%zu\0".as_ptr()) as *const u8), idx, ion_fd, (*(mapping_info)).i_ino, (*(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev)).of_node, (*(paddr_ptr)), (*(len_ptr)));
 };
}
 };
                list_add((((&raw mut (*(mapping_info)).list)) as *mut list_head), (((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head));
                return (0 as i32);
            } // label: err_unmap_sg
            cam_compat_dmabuf_unmap_attach(attach, table, dma_dir);
        } // label: err_detach
        dma_buf_detach(dmabuf, attach);
    } // label: err_out
    return rc;
    0 as i32
}

// source line 3674
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_map_stage2_iova(mut handle: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut ref_count: *mut *mut kref) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut dma_dir: u32 = 0 as u32;
    let mut buf_state: u32 = 0 as u32;
    '__lbl_get_addr_end: {
        if (((!(!(paddr_ptr).is_null()))) || ((!(!(len_ptr).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3685 as i32), ((b"Error: Invalid inputs, paddr_ptr:%pK, len_ptr: %pK\0".as_ptr()) as *const u8), paddr_ptr, len_ptr);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(paddr_ptr)) = (0 as u64);
        (*(len_ptr)) = (0 as u64);
        dma_dir = cam_smmu_translate_dir(dir);
        if ((dma_dir) == ((((3 as i32)) as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3695 as i32), ((b"Error: translate direction failed. dir = %d\0".as_ptr()) as *const u8), dir);
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((((handle) == (((1 as i32)).wrapping_neg()))) || (((idx) < ((0 as i32)))))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3705 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3712 as i32), ((b"Error: can't map secure mem to non secure cb, idx=%d\0".as_ptr()) as *const u8), idx);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3720 as i32), ((b"Error: hdl is not valid, idx=%d, table_hdl=%x, hdl=%x\0".as_ptr()) as *const u8), idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        buf_state = cam_smmu_check_secure_fd_in_list(idx, ion_fd, dmabuf, paddr_ptr, len_ptr, ref_count);
        if ((buf_state) == ((0 as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3730 as i32), ((b"fd:%d already in list idx:%d, handle=%d give same addr back\0".as_ptr()) as *const u8), ion_fd, idx, handle);
 };
}
 };
            rc = (0 as i32);
            break '__lbl_get_addr_end;
        }
        rc = cam_smmu_map_stage2_buffer_and_add_to_list(idx, ion_fd, dma_dir, paddr_ptr, len_ptr, dmabuf, ref_count);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_stage2_iova\0".as_ptr()) as *const u8), (3739 as i32), ((b"Error: mapping or add list fail, idx=%d, handle=%d, fd=%d, rc=%d\0".as_ptr()) as *const u8), idx, handle, ion_fd, rc);
 };
            break '__lbl_get_addr_end;
        }
    } // label: get_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3749
unsafe extern "C" fn cam_smmu_secure_unmap_buf_and_remove_from_list(mut mapping_info: *mut cam_sec_buff_info, mut idx: i32) -> i32 {
    if (((((!(!((*(mapping_info)).buf).is_null()))) || ((!(!((*(mapping_info)).table).is_null()))))) || ((!(!((*(mapping_info)).attach).is_null())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_secure_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (3757 as i32), ((b"Error: Invalid params dev = %pK, table = %pK\0".as_ptr()) as *const u8), ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).dev) as *mut core::ffi::c_void), (((*(mapping_info)).table) as *mut core::ffi::c_void));
 };
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_secure_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (3760 as i32), ((b"Error:dma_buf = %pK, attach = %pK\n\0".as_ptr()) as *const u8), (((*(mapping_info)).buf) as *mut core::ffi::c_void), (((*(mapping_info)).attach) as *mut core::ffi::c_void));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*((*(mapping_info)).attach)).dma_map_attrs)) as *mut u64; let __old = *__lp; let __nv = (__old | ((32 as u64))); *__lp = __nv; __nv };
    cam_compat_dmabuf_unmap_attach((*(mapping_info)).attach, (*(mapping_info)).table, (*(mapping_info)).dir);
    dma_buf_detach((*(mapping_info)).buf, (*(mapping_info)).attach);
    (*(mapping_info)).buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    list_del_init((((&raw mut (*(mapping_info)).list)) as *mut list_head));
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_secure_unmap_buf_and_remove_from_list\0".as_ptr()) as *const u8), (3776 as i32), ((b"unmap fd: %d, i_ino : %lu, idx : %d\0".as_ptr()) as *const u8), (*(mapping_info)).ion_fd, (*(mapping_info)).i_ino, idx);
 };
}
 };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((mapping_info) as *const core::ffi::c_void)); } } else { { kvfree(((mapping_info) as *const core::ffi::c_void)); } });
    return (0 as i32);
}

// source line 3783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_unmap_stage2_iova(mut handle: i32, mut ion_fd: i32, mut dma_buf: *mut dma_buf, mut force_unmap: bool) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mapping_info: *mut cam_sec_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sec_buff_info);
    '__lbl_put_addr_end: {
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((((handle) == (((1 as i32)).wrapping_neg()))) || (((idx) < ((0 as i32)))))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3796 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3802 as i32), ((b"Error: can't unmap secure mem from non secure cb\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3810 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_addr_end;
        }
        mapping_info = cam_smmu_find_mapping_by_sec_buf_idx(idx, ion_fd, dma_buf);
        if (!(!(mapping_info).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3820 as i32), ((b"Error: Invalid params! idx = %d, fd = %d\0".as_ptr()) as *const u8), idx, ion_fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_addr_end;
        }
        { let __lp = ((&raw mut (*(mapping_info)).map_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(mapping_info)).map_count) > ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3829 as i32), ((b"idx: %d fd = %d map_count: %d\0".as_ptr()) as *const u8), idx, ion_fd, (*(mapping_info)).map_count);
 };
}
 };
            rc = (0 as i32);
            break '__lbl_put_addr_end;
        }
        (*(mapping_info)).map_count = (0 as i32);
        if (((!(force_unmap))) && (((kref_read((((((&raw mut (*(mapping_info)).ref_count)) as *mut kref)) as *const kref))) > ((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3838 as i32), ((b"[SMMU_BT] Error: can't unmap buffer as it's still active, idx: %d, cb: %s, fd: 0x%x, ino: 0x%x, ref_count: %d\0".as_ptr()) as *const u8), idx, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), ion_fd, (*(mapping_info)).i_ino, kref_read((((((&raw mut (*(mapping_info)).ref_count)) as *mut kref)) as *const kref)));
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_put_addr_end;
        }
        rc = cam_smmu_secure_unmap_buf_and_remove_from_list(mapping_info, idx);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_stage2_iova\0".as_ptr()) as *const u8), (3846 as i32), ((b"Error: unmap or remove list fail\0".as_ptr()) as *const u8));
 };
            break '__lbl_put_addr_end;
        }
    } // label: put_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 3856
unsafe extern "C" fn cam_smmu_map_iova_validate_params(mut handle: i32, mut dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut dma_dir: u32 = 0 as u32;
    if (((!(!(paddr_ptr).is_null()))) || ((!(!(len_ptr).is_null())))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_iova_validate_params\0".as_ptr()) as *const u8), (3865 as i32), ((b"Input pointers are invalid\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((handle) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_iova_validate_params\0".as_ptr()) as *const u8), (3870 as i32), ((b"Invalid handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(paddr_ptr)) = (0 as u64);
    if ((region_id) != ((((1 as i32)) as u32))) {
        (*(len_ptr)) = (0 as u64);
    }
    dma_dir = cam_smmu_translate_dir(dir);
    if ((dma_dir) == ((((3 as i32)) as u32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_iova_validate_params\0".as_ptr()) as *const u8), (3881 as i32), ((b"translate direction failed. dir = %d\0".as_ptr()) as *const u8), dir);
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_iova_validate_params\0".as_ptr()) as *const u8), (3888 as i32), ((b"handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 3895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_supports_shared_region(mut handle: i32) -> bool {
    let mut idx: i32 = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    let mut is_shared: bool = false;
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    is_shared = ((if (((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).shared_support) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return is_shared;
}

// source line 3907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_buffer_tracker_buffer_putref(mut entry: *mut cam_smmu_buffer_tracker) {
    if (!(!(entry).is_null())) {
        { cam_print_log((3 as i32), (3 as i32), (2 as i32), ((b"cam_smmu_buffer_tracker_buffer_putref\0".as_ptr()) as *const u8), (3911 as i32), ((b"[SMMU_BT] track buffer entry is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    if refcount_dec_and_test((((&raw mut (*((*(entry)).ref_count)).refcount)) as *mut refcount_struct)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_buffer_tracker_buffer_putref\0".as_ptr()) as *const u8), (3918 as i32), ((b"[SMMU_BT] Unexpected - buffer reference [fd: 0x%x ino: 0x%x cb: %s] zeroed prior to unmap invocation\0".as_ptr()) as *const u8), (*(entry)).ion_fd, (*(entry)).i_ino, (*(entry)).cb_name);
 };
    } else {
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_buffer_tracker_buffer_putref\0".as_ptr()) as *const u8), (3922 as i32), ((b"[SMMU_BT] kref_count after put, [fd: 0x%x ino: 0x%x cb: %s], count: %d\0".as_ptr()) as *const u8), (*(entry)).ion_fd, (*(entry)).i_ino, (*(entry)).cb_name, kref_read((((*(entry)).ref_count) as *const kref)));
 };
}
 };
    }
    list_del_init((((&raw mut (*(entry)).list)) as *mut list_head));
    cam_smmu_util_return_map_entry(entry);
}

// source line 3931
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_map_user_iova(mut handle: i32, mut ion_fd: i32, mut dmabuf: *mut dma_buf, mut dis_delayed_unmap: bool, mut dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32, mut is_internal: bool, mut ref_count: *mut *mut kref) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ts: *mut timespec64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timespec64);
    let mut buf_state: u32 = 0 as u32;
    let mut dma_dir: u32 = 0 as u32;
    let mut ms: u64 = 0 as u64;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__1: u32 = 0 as u32;
    let mut __rem__2: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timespec64);
        rc = cam_smmu_map_iova_validate_params(handle, dir, paddr_ptr, len_ptr, region_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (3944 as i32), ((b"initial checks failed, unable to proceed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        dma_dir = dir;
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (3954 as i32), ((b"Error: can't map non-secure mem to secure cb idx=%d\0".as_ptr()) as *const u8), idx);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (3962 as i32), ((b"hdl is not valid, idx=%d, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), idx, ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (3970 as i32), ((b"Err:Dev %s should call SMMU attach before map buffer\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        buf_state = cam_smmu_user_reuse_fd_in_list(idx, ion_fd, dmabuf, paddr_ptr, len_ptr, (((&raw mut (ts))) as *mut *mut timespec64), ref_count);
        if ((buf_state) == ((0 as u32))) {
            ms = (0 as u64);
            hrs = (0 as u64);
            min = (0 as u64);
            sec = (0 as u64);
            if !(ts).is_null() {
                { let mut tmp: u64 = ((((*(ts))).tv_sec) as u64);
ms = (({ let __a: i64 = ((*(ts))).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__1: u32 = (((60 as i32)) as u32);
let mut __rem__2: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__1) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__2 }) as u64);
{ let __v: u64 = (({ let mut __base__3: u32 = (((24 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64); hrs = __v; __v } };
            }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (6 as i32), (3 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (3987 as i32), ((b"fd=%d already in list [%llu:%llu:%lu:%llu] cb=%s idx=%d handle=%d len=%llu,give same addr back\0".as_ptr()) as *const u8), ion_fd, hrs, min, sec, ms, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), idx, handle, (*(len_ptr)));
 };
 };
            rc = (0 as i32);
            break '__lbl_get_addr_end;
        }
        rc = cam_smmu_map_buffer_and_add_to_list(handle, ion_fd, dis_delayed_unmap, dma_dir, paddr_ptr, len_ptr, region_id, is_internal, dmabuf, ref_count);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_user_iova\0".as_ptr()) as *const u8), (4000 as i32), ((b"mapping or add list fail cb:%s idx=%d, fd=%d, region=%d, rc=%d\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), idx, ion_fd, region_id, rc);
 };
            cam_smmu_dump_cb_info(idx);
        }
    } // label: get_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_map_kernel_iova(mut handle: i32, mut buf: *mut dma_buf, mut dir: u32, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut region_id: u32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut buf_state: u32 = 0 as u32;
    let mut dma_dir: u32 = 0 as u32;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        rc = cam_smmu_map_iova_validate_params(handle, dir, paddr_ptr, len_ptr, region_id);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4021 as i32), ((b"initial checks failed, unable to proceed\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        dma_dir = cam_smmu_translate_dir(dir);
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4030 as i32), ((b"Error: can't map non-secure mem to secure cb\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4037 as i32), ((b"hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4045 as i32), ((b"Err:Dev %s should call SMMU attach before map buffer\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        buf_state = cam_smmu_check_dma_buf_in_list(idx, buf, paddr_ptr, len_ptr);
        if ((buf_state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4054 as i32), ((b"dma_buf :%pK already in the list\0".as_ptr()) as *const u8), buf);
 };
            rc = ((114 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        rc = cam_smmu_map_kernel_buffer_and_add_to_list(handle, buf, dma_dir, paddr_ptr, len_ptr, region_id);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_map_kernel_iova\0".as_ptr()) as *const u8), (4062 as i32), ((b"mapping or add list fail\0".as_ptr()) as *const u8));
 };
        }
    } // label: get_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_iova(mut handle: i32, mut ion_fd: i32, mut dma_buf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut buf_tracker: *mut list_head, mut ref_count: *mut *mut kref) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ts: *mut timespec64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timespec64);
    let mut buf_state: u32 = 0 as u32;
    let mut i_ino: u64 = 0 as u64;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        ts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut timespec64);
        if (((!(!(paddr_ptr).is_null()))) || ((!(!(len_ptr).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4080 as i32), ((b"Error: Input pointers are invalid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((handle) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4085 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(paddr_ptr)) = (0 as u64);
        (*(len_ptr)) = (0 as u64);
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4097 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4103 as i32), ((b"Error: can't get non-secure mem from secure cb\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4111 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        buf_state = cam_smmu_check_fd_in_list(idx, ion_fd, dma_buf, paddr_ptr, len_ptr, (((&raw mut (ts))) as *mut *mut timespec64), (((&raw mut (i_ino))) as *mut u64), ref_count);
        if ((buf_state) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova\0".as_ptr()) as *const u8), (4119 as i32), ((b"ion_fd:%d not in the mapped list\0".as_ptr()) as *const u8), ion_fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            cam_smmu_dump_cb_info(idx);
            break '__lbl_get_addr_end;
        }
        if !(buf_tracker).is_null() {
            rc = cam_smmu_add_buf_to_track_list(ion_fd, i_ino, ref_count, buf_tracker, idx);
        }
    } // label: get_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_get_stage2_iova(mut handle: i32, mut ion_fd: i32, mut dma_buf: *mut dma_buf, mut paddr_ptr: *mut u64, mut len_ptr: *mut u64, mut buf_tracker: *mut list_head, mut ref_count: *mut *mut kref) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut buf_state: u32 = 0 as u32;
    let mut i_ino: u64 = 0 as u64;
    '__lbl_get_addr_end: {
        rc = (0 as i32);
        if (((!(!(paddr_ptr).is_null()))) || ((!(!(len_ptr).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4143 as i32), ((b"Error: Input pointers are invalid\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((handle) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4148 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(paddr_ptr)) = (0 as u64);
        (*(len_ptr)) = (0 as u64);
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4160 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4166 as i32), ((b"Error: can't get secure mem from non secure cb\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4174 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        buf_state = cam_smmu_validate_secure_fd_in_list(idx, ion_fd, dma_buf, paddr_ptr, len_ptr, (((&raw mut (i_ino))) as *mut u64), ref_count);
        if ((buf_state) == ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_stage2_iova\0".as_ptr()) as *const u8), (4183 as i32), ((b"ion_fd:%d not in the mapped list\0".as_ptr()) as *const u8), ion_fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_get_addr_end;
        }
        if !(buf_tracker).is_null() {
            rc = cam_smmu_add_buf_to_track_list(ion_fd, i_ino, ref_count, buf_tracker, idx);
        }
    } // label: get_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4197
unsafe extern "C" fn cam_smmu_unmap_validate_params(mut handle: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    if ((handle) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_validate_params\0".as_ptr()) as *const u8), (4202 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_validate_params\0".as_ptr()) as *const u8), (4211 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_unmap_user_iova(mut handle: i32, mut ion_fd: i32, mut dma_buf: *mut dma_buf, mut region_id: u32, mut force_unmap: bool) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    '__lbl_unmap_end: {
        rc = cam_smmu_unmap_validate_params(handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4227 as i32), ((b"unmap util validation failure\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4235 as i32), ((b"Error: can't unmap non-secure mem from secure cb\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4243 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        mapping_info = cam_smmu_find_mapping_by_ion_index(idx, ion_fd, dma_buf);
        if (!(!(mapping_info).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4254 as i32), ((b"Error: Invalid params idx = %d, fd = %d\0".as_ptr()) as *const u8), idx, ion_fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        { let __lp = ((&raw mut (*(mapping_info)).map_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((*(mapping_info)).map_count) > ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4265 as i32), ((b"idx: %d, cb: %s fd = %d , ino: 0x%x, map_count: %d, ref_count: %d\0".as_ptr()) as *const u8), idx, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), ion_fd, (*(mapping_info)).i_ino, (*(mapping_info)).map_count, kref_read((((((&raw mut (*(mapping_info)).ref_count)) as *mut kref)) as *const kref)));
 };
}
 };
            rc = (0 as i32);
            break '__lbl_unmap_end;
        }
        (*(mapping_info)).map_count = (0 as i32);
        if (((!(force_unmap))) && (((kref_read((((((&raw mut (*(mapping_info)).ref_count)) as *mut kref)) as *const kref))) > ((((1 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4274 as i32), ((b"[SMMU_BT] Error: can't unmap buffer as it's still active, idx: %d, cb: %s, fd: 0x%x, ino: 0x%x, ref_count: %d\0".as_ptr()) as *const u8), idx, (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), ion_fd, (*(mapping_info)).i_ino, kref_read((((((&raw mut (*(mapping_info)).ref_count)) as *mut kref)) as *const kref)));
 };
            rc = ((1 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4280 as i32), ((b"SMMU: removing buffer idx = %d\0".as_ptr()) as *const u8), idx);
 };
}
 };
        rc = cam_smmu_unmap_buf_and_remove_from_list(mapping_info, idx);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_user_iova\0".as_ptr()) as *const u8), (4283 as i32), ((b"Error: unmap or remove list fail\0".as_ptr()) as *const u8));
 };
        }
    } // label: unmap_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_unmap_kernel_iova(mut handle: i32, mut buf: *mut dma_buf, mut region_id: u32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    '__lbl_unmap_end: {
        rc = cam_smmu_unmap_validate_params(handle);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4299 as i32), ((b"unmap util validation failure\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4307 as i32), ((b"Error: can't unmap non-secure mem from secure cb\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4315 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        mapping_info = cam_smmu_find_mapping_by_dma_buf(idx, buf);
        if (!(!(mapping_info).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4326 as i32), ((b"Error: Invalid params idx = %d, dma_buf = %pK\0".as_ptr()) as *const u8), idx, buf);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unmap_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4332 as i32), ((b"SMMU: removing buffer idx = %d\0".as_ptr()) as *const u8), idx);
 };
}
 };
        rc = cam_smmu_unmap_buf_and_remove_from_list(mapping_info, idx);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_unmap_kernel_iova\0".as_ptr()) as *const u8), (4335 as i32), ((b"Error: unmap or remove list fail\0".as_ptr()) as *const u8));
 };
        }
    } // label: unmap_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4344
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_put_iova(mut handle: i32, mut ion_fd: i32, mut dma_buf: *mut dma_buf) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut mapping_info: *mut cam_dma_buff_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_buff_info);
    '__lbl_put_addr_end: {
        rc = (0 as i32);
        if ((handle) == (((1 as i32)).wrapping_neg())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_iova\0".as_ptr()) as *const u8), (4351 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
        if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_iova\0".as_ptr()) as *const u8), (4360 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) != (handle)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_iova\0".as_ptr()) as *const u8), (4368 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_addr_end;
        }
        mapping_info = cam_smmu_find_mapping_by_ion_index(idx, ion_fd, dma_buf);
        if (!(!(mapping_info).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_put_iova\0".as_ptr()) as *const u8), (4377 as i32), ((b"Error: Invalid params idx = %d, fd = %d\0".as_ptr()) as *const u8), idx, ion_fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_put_addr_end;
        }
    } // label: put_addr_end
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 4388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_destroy_handle(mut handle: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    if ((handle) == (((1 as i32)).wrapping_neg())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_destroy_handle\0".as_ptr()) as *const u8), (4393 as i32), ((b"Error: Invalid handle\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    idx = ((((((((((handle) as u64)) & ((268435455 as u64)))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u64)))) as i32);
    if ((((idx) < ((0 as i32)))) || (((((idx) as u32)) >= ((iommu_cb_set).cb_num)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_destroy_handle\0".as_ptr()) as *const u8), (4401 as i32), ((b"Error: handle or index invalid. idx = %d hdl = %x\0".as_ptr()) as *const u8), idx, handle);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    if ((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle) as u64)) != (((((handle) as u64)) & ((268435455 as u64))))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_destroy_handle\0".as_ptr()) as *const u8), (4409 as i32), ((b"Error: hdl is not valid, table_hdl = %x, hdl = %x\0".as_ptr()) as *const u8), ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle, handle);
 };
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((list_empty_careful((((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_list)) as *mut list_head)) as *const list_head))) != 0)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_destroy_handle\0".as_ptr()) as *const u8), (4416 as i32), ((b"UMD %s buffer list is not clean\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
        cam_smmu_print_user_list(idx);
        cam_smmu_clean_user_buffer_list(idx);
    }
    if (!((list_empty_careful((((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).smmu_buf_kernel_list)) as *mut list_head)) as *const list_head))) != 0)) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_destroy_handle\0".as_ptr()) as *const u8), (4424 as i32), ((b"KMD %s buffer list is not clean\0".as_ptr()) as *const u8), (*((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
        cam_smmu_print_kernel_list(idx);
        cam_smmu_clean_kernel_buffer_list(idx);
    }
    if ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_secure {
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).secure_count) == ((0 as i32))) {
            mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
            return ((1 as i32)).wrapping_neg();
        }
        { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).secure_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).secure_count) == ((0 as i32))) {
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count = (0 as i32);
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle = ((1 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return (0 as i32);
    }
    if (((((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).is_mul_client) as i32)) != 0) && ((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).device_count) != 0)) {
        { let __lp = ((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).device_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (!((((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).device_count) != 0)) {
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count = (0 as i32);
            ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle = ((1 as i32)).wrapping_neg();
        }
        mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
        return (0 as i32);
    }
    ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).device_count = (0 as i32);
    ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).cb_count = (0 as i32);
    ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).handle = ((1 as i32)).wrapping_neg();
    mutex_unlock((((&raw mut ((*((iommu_cb_set).cb_info).wrapping_offset((idx) as isize))).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 4465
unsafe extern "C" fn cam_smmu_deinit_cb(mut cb: *mut cam_context_bank_info) {
    let mut i: i32 = 0 as i32;
    if ((((((*(cb)).io_support) as i32)) != 0) && (!((*(cb)).domain).is_null())) {
        (*(cb)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    }
    if ((*(cb)).shared_support) != 0 {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((*(cb)).shared_info).num_regions))) { break '__kf_loop_1; }
                if !((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize))).is_null() {
                    gen_pool_destroy((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)));
                    (*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
                }
            }
        }
    }
    if ((*(cb)).scratch_buf_support) != 0 {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cb)).scratch_map).bitmap) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cb)).scratch_map).bitmap) as *const core::ffi::c_void)); } });
        ((*(cb)).scratch_map).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
}

// source line 4487
unsafe extern "C" fn cam_smmu_release_cb(mut pdev: *mut platform_device) {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
            cam_smmu_deinit_cb((((((iommu_cb_set).cb_info).wrapping_offset((i) as isize))) as *mut cam_context_bank_info));
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((iommu_cb_set).cb_info) as *const core::ffi::c_void)); } } else { { kvfree((((iommu_cb_set).cb_info) as *const core::ffi::c_void)); } });
    (iommu_cb_set).cb_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    (iommu_cb_set).cb_num = (0 as u32);
}

// source line 4499
unsafe extern "C" fn cam_smmu_setup_cb(mut cb: *mut cam_context_bank_info, mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(cb).is_null()))) || ((!(!(dev).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4505 as i32), ((b"Error: invalid input params\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(cb)).dev = dev;
        (*(cb)).is_secheap_allocated = ((0 as i32)) != 0;
        atomic64_set((((&raw mut (*(cb)).monitor_head)) as *mut atomic64_t), ((((1 as i32)).wrapping_neg()) as i64));
        if ((*(cb)).shared_support) != 0 {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*(cb)).shared_info).num_regions))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)) = gen_pool_create((16 as i32), ((1 as i32)).wrapping_neg());
                    if (!(!((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize))).is_null())) {
                        break '__lbl_end;
                    }
                    rc = gen_pool_add((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)), (((*((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((i) as isize))).region_info).iova_start, (((*((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((i) as isize))).region_info).iova_len, ((1 as i32)).wrapping_neg());
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4528 as i32), ((b"Genpool chunk creation failed\0".as_ptr()) as *const u8));
 };
                        gen_pool_destroy((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)));
                        (*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
                        break '__lbl_end;
                    }
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4537 as i32), ((b"cb: %s Shared mem start->%lX len->%zu\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((i) as isize))).region_info).iova_start, (((*((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((i) as isize))).region_info).iova_len);
 };
}
 };
                }
            }
        }
        if ((*(cb)).scratch_buf_support) != 0 {
            rc = cam_smmu_init_scratch_map((((&raw mut (*(cb)).scratch_map)) as *mut scratch_mapping), ((*(cb)).scratch_info).iova_start, ((*(cb)).scratch_info).iova_len, (0 as i32));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4548 as i32), ((b"Error: failed to create scratch map\0".as_ptr()) as *const u8));
 };
                rc = ((19 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        if ((*(cb)).io_support) != 0 {
            (*(cb)).domain = iommu_get_domain_for_dev(dev);
            if IS_ERR_OR_NULL((((*(cb)).domain) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4558 as i32), ((b"Error: create domain Failed\0".as_ptr()) as *const u8));
 };
                rc = ((19 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            cam_smmu_util_iommu_custom(dev, (*(cb)).discard_iova_start, (*(cb)).discard_iova_len);
            (*(cb)).state = (0 as u32);
        } else {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_setup_cb\0".as_ptr()) as *const u8), (4569 as i32), ((b"Context bank does not have IO region\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        return rc;
    } // label: end
    if ((*(cb)).shared_support) != 0 {
        {
            { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                if !((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize))).is_null() {
                    gen_pool_destroy((*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)));
                    (*((((&raw mut (*(cb)).shared_mem_pool)) as *mut *mut gen_pool)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen_pool);
                }
            }
        }
    }
    if ((*(cb)).scratch_buf_support) != 0 {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(cb)).scratch_map).bitmap) as *const core::ffi::c_void)); } } else { { kvfree(((((*(cb)).scratch_map).bitmap) as *const core::ffi::c_void)); } });
        ((*(cb)).scratch_map).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return rc;
    0 as i32
}

// source line 4594
unsafe extern "C" fn cam_alloc_smmu_context_banks(mut dev: *mut device) -> i32 {
    let mut domains_child_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_alloc_smmu_context_banks\0".as_ptr()) as *const u8), (4599 as i32), ((b"Error: Invalid device\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (iommu_cb_set).cb_num = (0 as u32);
    {
        domains_child_node = of_get_next_available_child((((*(dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*(dev)).of_node) as *const device_node), domains_child_node); domains_child_node = __v; __v }; }
            if !(((domains_child_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            if (of_device_is_compatible(((domains_child_node) as *const device_node), ((b"qcom,msm-cam-smmu-cb\0".as_ptr()) as *const u8))) != 0 {
                { let __lp = ((&raw mut (iommu_cb_set).cb_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (of_device_is_compatible(((domains_child_node) as *const device_node), ((b"qcom,qsmmu-cam-cb\0".as_ptr()) as *const u8))) != 0 {
                { let __lp = ((&raw mut (iommu_cb_set).cb_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    if (((iommu_cb_set).cb_num) == ((0 as u32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_alloc_smmu_context_banks\0".as_ptr()) as *const u8), (4617 as i32), ((b"Error: no context banks present\0".as_ptr()) as *const u8));
 };
        return ((2 as i32)).wrapping_neg();
    }
    (iommu_cb_set).cb_info = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((iommu_cb_set).cb_num) as u64)).wrapping_mul((14256u64))), (3264 as u32), ((b"cam_alloc_smmu_context_banks\0".as_ptr()) as *const u8), (4623 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((iommu_cb_set).cb_num) as u64)).wrapping_mul((14256u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((iommu_cb_set).cb_num) as u64)).wrapping_mul((14256u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((iommu_cb_set).cb_num) as u64), (14256u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((iommu_cb_set).cb_num) as u64), (14256u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_context_bank_info);
    if (!(!((iommu_cb_set).cb_info).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_alloc_smmu_context_banks\0".as_ptr()) as *const u8), (4626 as i32), ((b"Error: cannot allocate context banks\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    cam_smmu_reset_iommu_table((0 as u32));
    (iommu_cb_set).cb_init_count = (0 as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_alloc_smmu_context_banks\0".as_ptr()) as *const u8), (4633 as i32), ((b"no of context banks :%d\0".as_ptr()) as *const u8), (iommu_cb_set).cb_num);
 };
}
 };
    return (0 as i32);
}

// source line 4637
unsafe extern "C" fn cam_smmu_get_discard_memory_regions(mut of_node: *mut device_node, mut discard_iova_start: *mut u64, mut discard_iova_len: *mut u64) -> i32 {
    let mut discard_iova: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut num_values: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (((!(!(discard_iova_start).is_null()))) || ((!(!(discard_iova_len).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(discard_iova_start)) = (0 as u64);
    (*(discard_iova_len)) = (0 as u64);
    num_values = of_property_count_u32_elems(((of_node) as *const device_node), ((b"iova-region-discard\0".as_ptr()) as *const u8));
    if ((num_values) <= ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_smmu_get_discard_memory_regions\0".as_ptr()) as *const u8), (4653 as i32), ((b"No discard region specified\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    } else {
        if ((num_values) != ((2 as i32))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_smmu_get_discard_memory_regions\0".as_ptr()) as *const u8), (4657 as i32), ((b"Invalid discard region specified %d\0".as_ptr()) as *const u8), num_values);
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = of_property_read_u32_array(((of_node) as *const device_node), ((b"iova-region-discard\0".as_ptr()) as *const u8), (((&raw mut (discard_iova))) as *mut u32), ((num_values) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_smmu_get_discard_memory_regions\0".as_ptr()) as *const u8), (4665 as i32), ((b"Can not read discard region %d\0".as_ptr()) as *const u8), num_values);
 };
        return rc;
    } else {
        if (((!(((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))) || ((!(((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0)))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_smmu_get_discard_memory_regions\0".as_ptr()) as *const u8), (4670 as i32), ((b"Incorrect Discard region specified [0x%x 0x%x]\0".as_ptr()) as *const u8), (*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_smmu_get_discard_memory_regions\0".as_ptr()) as *const u8), (4675 as i32), ((b"Discard region [0x%x 0x%x]\0".as_ptr()) as *const u8), (*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))));
 };
}
 };
    (*(discard_iova_start)) = (((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(discard_iova_len)) = (((*((((&raw mut (discard_iova))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64);
    return (0 as i32);
}

// source line 4683
unsafe extern "C" fn cam_smmu_get_iova_info_util(mut child_node: *mut *mut device_node, mut region_start: *mut u64, mut region_len: *mut u64, mut region_id: *mut u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut id: u32 = 0 as u32;
    let mut start: u64 = (0 as u64);
    let mut len: u64 = (0 as u64);
    if (iommu_cb_set).is_expanded_memory {
        rc = of_property_read_u64((((*(child_node))) as *const device_node), ((b"iova-region-start\0".as_ptr()) as *const u8), (((&raw mut (start))) as *mut u64));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova_info_util\0".as_ptr()) as *const u8), (4695 as i32), ((b"Failed to read iova-region-start\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = of_property_read_u64((((*(child_node))) as *const device_node), ((b"iova-region-len\0".as_ptr()) as *const u8), (((&raw mut (len))) as *mut u64));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova_info_util\0".as_ptr()) as *const u8), (4702 as i32), ((b"Failed to read iova-region-len\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        rc = of_property_read_u32((((*(child_node))) as *const device_node), ((b"iova-region-start\0".as_ptr()) as *const u8), (((((&raw mut (start))) as *mut u64)) as *mut u32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova_info_util\0".as_ptr()) as *const u8), (4709 as i32), ((b"Failed to read iova-region-start\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = of_property_read_u32((((*(child_node))) as *const device_node), ((b"iova-region-len\0".as_ptr()) as *const u8), (((((&raw mut (len))) as *mut u64)) as *mut u32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova_info_util\0".as_ptr()) as *const u8), (4716 as i32), ((b"Failed to read iova-region-len\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = of_property_read_u32((((*(child_node))) as *const device_node), ((b"iova-region-id\0".as_ptr()) as *const u8), (((&raw mut (id))) as *mut u32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_iova_info_util\0".as_ptr()) as *const u8), (4723 as i32), ((b"Failed to read iova-region-id\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(region_start)) = start;
    (*(region_len)) = len;
    (*(region_id)) = id;
    return (0 as i32);
}

// source line 4734
unsafe extern "C" fn cam_smmu_get_subregions_memory_info(mut of_node: *mut *mut device_node, mut nested_regions: *mut cam_smmu_nested_region_info, mut cb: *mut cam_context_bank_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut subregion_count: u32 = 0 as u32;
    let mut subregion_mask: u32 = 0 as u32;
    let mut subregion_id: u32 = 0 as u32;
    let mut sub_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut subregion_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut subregion_start: u64 = 0 as u64;
    let mut subregion_len: u64 = 0 as u64;
    let mut subregions: *mut cam_smmu_subregion_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
    let mut child_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_err: {
        '__lbl_repeated_subregion: {
            subregion_count = (0 as u32);
            subregion_mask = (0 as u32);
            sub_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            subregion_start = (0 as u64);
            subregion_len = (0 as u64);
            subregions = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_subregion_info);
            child_node = (*(of_node));
            {
                sub_node = of_get_next_available_child(((child_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((child_node) as *const device_node), sub_node); sub_node = __v; __v }; }
                    if !(((sub_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                    { let __old = subregion_count; let __nv = (__old).wrapping_add(1); subregion_count = __nv; __old };
                }
            }
            if ((subregion_count) > ((((6 as i32)) as u32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4756 as i32), ((b"Invalid number of subregions max=%u count=%u cb=%s\0".as_ptr()) as *const u8), (6 as i32), subregion_count, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                return ((22 as i32)).wrapping_neg();
            }
            {
                sub_node = of_get_next_available_child(((child_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((child_node) as *const device_node), sub_node); sub_node = __v; __v }; }
                    if !(((sub_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_2; }
                    subregions = (((((((&raw mut (*(nested_regions)).subregions)) as *mut cam_smmu_subregion_info)).wrapping_offset(((*(nested_regions)).num_subregions) as isize))) as *mut cam_smmu_subregion_info);
                    rc = of_property_read_string(((sub_node) as *const device_node), ((b"iova-region-name\0".as_ptr()) as *const u8), (((&raw mut (subregion_name))) as *mut *const u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4767 as i32), ((b"IOVA subregion not found\0".as_ptr()) as *const u8));
 };
                        break '__lbl_err;
                    }
                    rc = cam_smmu_get_iova_info_util((((&raw mut (sub_node))) as *mut *mut device_node), (((&raw mut (subregion_start))) as *mut u64), (((&raw mut (subregion_len))) as *mut u64), (((&raw mut (subregion_id))) as *mut u32));
                    if (rc) != 0 {
                        break '__lbl_err;
                    }
                    match ((subregion_id) as i128) {
                        0 => '__kf_sw_3: {
                            if (((((subregion_mask) as u64)) & ((((1 as u64)) << ((subregion_id) as u32))))) != 0 {
                                break '__lbl_repeated_subregion;
                            }
                            (*(subregions)).subregion_id = subregion_id;
                            ((*(subregions)).subregion_info).iova_len = subregion_len;
                            ((*(subregions)).subregion_info).iova_start = subregion_start;
                            break '__kf_sw_3;
                        },
                        1 | 2 | 3 | 4 | 5 => '__kf_sw_3: {
                            if (((((subregion_mask) as u64)) & ((((1 as u64)) << ((subregion_id) as u32))))) != 0 {
                                break '__lbl_repeated_subregion;
                            }
                            (*(subregions)).subregion_id = subregion_id;
                            ((*(subregions)).subregion_info).iova_len = subregion_len;
                            ((*(subregions)).subregion_info).iova_start = subregion_start;
                            rc = of_property_read_u32(((sub_node) as *const device_node), ((b"phy-addr\0".as_ptr()) as *const u8), (((((&raw mut ((*(subregions)).subregion_info).phy_addr)) as *mut u64)) as *mut u32));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4799 as i32), ((b"Failed to read phy addr\0".as_ptr()) as *const u8));
 };
                                break '__lbl_err;
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4804 as i32), ((b"Unsupported subregion_id: %d\0".as_ptr()) as *const u8), subregion_id);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_err;
                        },
                    }
                    { let __old = subregion_mask; let __nv = (__old | ((((((1 as u64)) << ((subregion_id) as u32))) as u32))); subregion_mask = __nv; __nv };
                    { let __lp = ((&raw mut (*(nested_regions)).num_subregions)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4815 as i32), ((b"cb=%s region=%d iova=0x%x len=0x%x phy=0x%pK num_subregions=%u\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), subregion_id, ((*(subregions)).subregion_info).iova_start, ((*(subregions)).subregion_info).iova_len, ((*(subregions)).subregion_info).phy_addr, (*(nested_regions)).num_subregions);
 };
}
 };
                }
            }
            return (0 as i32);
        } // label: repeated_subregion
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_subregions_memory_info\0".as_ptr()) as *const u8), (4823 as i32), ((b"Subregion=%u was already populated in cb=%s subregion_mask=0x%x\0".as_ptr()) as *const u8), subregion_id, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), subregion_mask);
 };
        rc = ((22 as i32)).wrapping_neg();
    } // label: err
    of_node_put(child_node);
    return rc;
    0 as i32
}

// source line 4830
unsafe extern "C" fn cam_smmu_validate_discard_iova_region(mut cb: *mut cam_context_bank_info, mut region_info: *mut cam_smmu_region_info) -> i32 {
    if (((((*(cb)).discard_iova_start) != ((*(region_info)).discard_iova_start))) || ((((*(cb)).discard_iova_len) != ((*(region_info)).discard_iova_len)))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_validate_discard_iova_region\0".as_ptr()) as *const u8), (4844 as i32), ((b"Mismatch Discard region specified, [0x%x 0x%x] [0x%x 0x%x]\0".as_ptr()) as *const u8), (*(cb)).discard_iova_start, (*(cb)).discard_iova_len, (*(region_info)).discard_iova_start, (*(region_info)).discard_iova_len);
 };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((((*(cb)).discard_iova_start) != 0) && (((*(cb)).discard_iova_len) != 0)) {
            if (((((((*(cb)).discard_iova_start) <= ((*(region_info)).iova_start))) || ((((*(cb)).discard_iova_start) >= ((((*(region_info)).iova_start).wrapping_add((*(region_info)).iova_len))))))) || ((((((*(cb)).discard_iova_start).wrapping_add((*(cb)).discard_iova_len))) >= ((((*(region_info)).iova_start).wrapping_add((*(region_info)).iova_len)))))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_validate_discard_iova_region\0".as_ptr()) as *const u8), (4859 as i32), ((b"[%s] : Incorrect Discard region specified [0x%x 0x%x] in [0x%x 0x%x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (*(cb)).discard_iova_start, (((*(cb)).discard_iova_start).wrapping_add((*(cb)).discard_iova_len)), (*(region_info)).iova_start, (((*(region_info)).iova_start).wrapping_add((*(region_info)).iova_len)));
 };
                return ((22 as i32)).wrapping_neg();
            }
            { cam_print_log((3 as i32), (6 as i32), (3 as i32), ((b"cam_smmu_validate_discard_iova_region\0".as_ptr()) as *const u8), (4869 as i32), ((b"[%s] : Discard region specified [0x%x 0x%x] in [0x%x 0x%x]\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (*(cb)).discard_iova_start, (((*(cb)).discard_iova_start).wrapping_add((*(cb)).discard_iova_len)), (*(region_info)).iova_start, (((*(region_info)).iova_start).wrapping_add((*(region_info)).iova_len)));
 };
        }
    }
    return (0 as i32);
}

// source line 4875
unsafe extern "C" fn cam_smmu_get_memory_regions_info(mut of_node: *mut device_node, mut cb: *mut cam_context_bank_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut mem_map_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut region_start: u64 = 0 as u64;
    let mut region_len: u64 = 0 as u64;
    let mut region_id: u32 = 0 as u32;
    let mut region_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut num_regions: i32 = 0 as i32;
    let mut num_firmware_regions: i32 = 0 as i32;
    let mut nested_reg_info: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut num_shared_regions: i32 = 0 as i32;
    let mut nested_reg_info__1: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut num_io_regions: i32 = 0 as i32;
    let mut nested_reg_info__2: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut num_fwuncached_regions: i32 = 0 as i32;
    let mut nested_reg_info__3: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut num_qdss_regions: i32 = 0 as i32;
    let mut nested_reg_info__4: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    let mut num_device_regions: i32 = 0 as i32;
    let mut nested_reg_info__5: *mut cam_smmu_nested_region_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_nested_region_info);
    '__lbl_end: {
        rc = (0 as i32);
        mem_map_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        child_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        region_start = (0 as u64);
        region_len = (0 as u64);
        num_regions = (0 as i32);
        if (((!(!(of_node).is_null()))) || ((!(!(cb).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (4888 as i32), ((b"Invalid argument(s)\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mem_map_node = of_get_child_by_name(((of_node) as *const device_node), ((b"iova-mem-map\0".as_ptr()) as *const u8));
        (*(cb)).is_secure = of_property_read_bool(((of_node) as *const device_node), ((b"qcom,secure-cb\0".as_ptr()) as *const u8));
        if (!(!(mem_map_node).is_null())) {
            if (*(cb)).is_secure {
                return (0 as i32);
            }
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (4902 as i32), ((b"iova-mem-map not present\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            child_node = of_get_next_available_child(((mem_map_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child(((mem_map_node) as *const device_node), child_node); child_node = __v; __v }; }
                if !(((child_node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                { let __old = num_regions; let __nv = (__old).wrapping_add(1); num_regions = __nv; __old };
                rc = of_property_read_string(((child_node) as *const device_node), ((b"iova-region-name\0".as_ptr()) as *const u8), (((&raw mut (region_name))) as *mut *const u8));
                if ((rc) < ((0 as i32))) {
                    of_node_put(mem_map_node);
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (4913 as i32), ((b"IOVA region not found\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_smmu_get_iova_info_util((((&raw mut (child_node))) as *mut *mut device_node), (((&raw mut (region_start))) as *mut u64), (((&raw mut (region_len))) as *mut u64), (((&raw mut (region_id))) as *mut u32));
                if (rc) != 0 {
                    of_node_put(mem_map_node);
                    return rc;
                }
                match ((region_id) as i128) {
                    0 => '__kf_sw_2: {
                        {
                            num_firmware_regions = ((*(cb)).firmware_info).num_regions;
                            if ((num_firmware_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (4933 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_firmware_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info = (((((((&raw mut ((*(cb)).firmware_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_firmware_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info)).subregion_support {
                                rc = cam_smmu_get_subregions_memory_info((((&raw mut (child_node))) as *mut *mut device_node), nested_reg_info, cb);
                                if (rc) != 0 {
                                    break '__lbl_end;
                                }
                            }
                            ((*(nested_reg_info)).region_info).iova_start = region_start;
                            ((*(nested_reg_info)).region_info).iova_len = region_len;
                            { let __lp = ((&raw mut ((*(cb)).firmware_info).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).firmware_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        {
                            num_shared_regions = ((*(cb)).shared_info).num_regions;
                            if ((num_shared_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (4964 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_shared_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info__1 = (((((((&raw mut ((*(cb)).shared_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_shared_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info__1)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info__1)).subregion_support {
                                rc = cam_smmu_get_subregions_memory_info((((&raw mut (child_node))) as *mut *mut device_node), nested_reg_info__1, cb);
                                if (rc) != 0 {
                                    break '__lbl_end;
                                }
                            }
                            ((*(nested_reg_info__1)).region_info).iova_start = region_start;
                            ((*(nested_reg_info__1)).region_info).iova_len = region_len;
                            { let __lp = ((&raw mut ((*(cb)).shared_info).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).shared_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*(cb)).scratch_buf_support = (((1 as i32)) as u8);
                        ((*(cb)).scratch_info).iova_start = region_start;
                        ((*(cb)).scratch_info).iova_len = region_len;
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        {
                            num_io_regions = ((*(cb)).io_info).num_regions;
                            if ((num_io_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5000 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_io_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info__2 = (((((((&raw mut ((*(cb)).io_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_io_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info__2)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info__2)).subregion_support {
                                rc = cam_smmu_get_subregions_memory_info((((&raw mut (child_node))) as *mut *mut device_node), nested_reg_info__2, cb);
                                if (rc) != 0 {
                                    break '__lbl_end;
                                }
                            }
                            ((*(nested_reg_info__2)).region_info).iova_start = region_start;
                            ((*(nested_reg_info__2)).region_info).iova_len = region_len;
                            rc = cam_smmu_get_discard_memory_regions(child_node, (((&raw mut ((*(nested_reg_info__2)).region_info).discard_iova_start)) as *mut u64), (((&raw mut ((*(nested_reg_info__2)).region_info).discard_iova_len)) as *mut u64));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5024 as i32), ((b"Invalid Discard region specified in IO region, rc: %d cb: %s\0".as_ptr()) as *const u8), rc, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                                break '__lbl_end;
                            }
                            { let __lp = ((&raw mut ((*(cb)).io_info).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).io_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    4 => '__kf_sw_2: {
                        (*(cb)).secheap_support = (((1 as i32)) as u8);
                        ((*(cb)).secheap_info).iova_start = region_start;
                        ((*(cb)).secheap_info).iova_len = region_len;
                        break '__kf_sw_2;
                    },
                    6 => '__kf_sw_2: {
                        {
                            num_fwuncached_regions = ((*(cb)).fwuncached_region).num_regions;
                            if ((num_fwuncached_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5044 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_fwuncached_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info__3 = (((((((&raw mut ((*(cb)).fwuncached_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_fwuncached_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info__3)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info__3)).subregion_support {
                                rc = cam_smmu_get_subregions_memory_info((((&raw mut (child_node))) as *mut *mut device_node), nested_reg_info__3, cb);
                                if (rc) != 0 {
                                    break '__lbl_end;
                                }
                            }
                            ((*(nested_reg_info__3)).region_info).iova_start = region_start;
                            ((*(nested_reg_info__3)).region_info).iova_len = region_len;
                            { let __lp = ((&raw mut ((*(cb)).fwuncached_region).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).fwuncached_region_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    5 => '__kf_sw_2: {
                        {
                            num_qdss_regions = ((*(cb)).qdss_info).num_regions;
                            if ((num_qdss_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5076 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_qdss_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info__4 = (((((((&raw mut ((*(cb)).qdss_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_qdss_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info__4)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info__4)).subregion_support {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5089 as i32), ((b"Subregion for QDSS not supported, failing cb: %s initialization\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                                break '__lbl_end;
                            }
                            ((*(nested_reg_info__4)).region_info).iova_start = region_start;
                            ((*(nested_reg_info__4)).region_info).iova_len = region_len;
                            rc = of_property_read_u32(((child_node) as *const device_node), ((b"qdss-phy-addr\0".as_ptr()) as *const u8), (((((&raw mut ((*(nested_reg_info__4)).region_info).phy_addr)) as *mut u64)) as *mut u32));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5100 as i32), ((b"No phy-addr field for qdss in cb: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                                break '__lbl_end;
                            }
                            { let __lp = ((&raw mut ((*(cb)).qdss_info).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).qdss_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    7 => '__kf_sw_2: {
                        {
                            num_device_regions = ((*(cb)).device_region).num_regions;
                            if ((num_device_regions) >= ((2 as i32))) {
                                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5116 as i32), ((b"Exceeding max supported number of regions max: %u current: %u in cb: %s for region: %d\0".as_ptr()) as *const u8), (2 as i32), num_device_regions, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), region_id);
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            nested_reg_info__5 = (((((((&raw mut ((*(cb)).device_region).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((num_device_regions) as isize))) as *mut cam_smmu_nested_region_info);
                            (*(nested_reg_info__5)).subregion_support = of_property_read_bool(((child_node) as *const device_node), ((b"subregion_support\0".as_ptr()) as *const u8));
                            if (*(nested_reg_info__5)).subregion_support {
                                rc = cam_smmu_get_subregions_memory_info((((&raw mut (child_node))) as *mut *mut device_node), nested_reg_info__5, cb);
                                if (rc) != 0 {
                                    break '__lbl_end;
                                }
                            }
                            ((*(nested_reg_info__5)).region_info).iova_start = region_start;
                            ((*(nested_reg_info__5)).region_info).iova_len = region_len;
                            rc = of_property_read_u32(((child_node) as *const device_node), ((b"phy-addr\0".as_ptr()) as *const u8), (((((&raw mut ((*(nested_reg_info__5)).region_info).phy_addr)) as *mut u64)) as *mut u32));
                            if (rc) != 0 {
                                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5139 as i32), ((b"No phy-addr field in device in cb: %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
                                rc = (0 as i32);
                            }
                            { let __lp = ((&raw mut ((*(cb)).device_region).num_regions)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            (*(cb)).device_region_support = (((1 as i32)) as u8);
                        }
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5150 as i32), ((b"Incorrect region id present in DT file: %d\0".as_ptr()) as *const u8), region_id);
 };
                    },
                }
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5153 as i32), ((b"Found label -> %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5154 as i32), ((b"Found region -> %s\0".as_ptr()) as *const u8), region_name);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5155 as i32), ((b"region_start -> 0x%lx\0".as_ptr()) as *const u8), region_start);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5156 as i32), ((b"region_len -> 0x%lx\0".as_ptr()) as *const u8), region_len);
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5157 as i32), ((b"region_id -> 0x%x\0".as_ptr()) as *const u8), region_id);
 };
}
 };
            }
        }
        if ((*(cb)).io_support) != 0 {
            rc = cam_smmu_get_discard_memory_regions(of_node, (((&raw mut (*(cb)).discard_iova_start)) as *mut u64), (((&raw mut (*(cb)).discard_iova_len)) as *mut u64));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5167 as i32), ((b"Invalid Discard region specified in CB, rc=%d\0".as_ptr()) as *const u8), rc);
 };
                return ((22 as i32)).wrapping_neg();
            }
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (((*(cb)).io_info).num_regions))) { break '__kf_loop_3; }
                    rc = cam_smmu_validate_discard_iova_region(cb, (((&raw mut ((*((((&raw mut ((*(cb)).io_info).nested_regions)) as *mut cam_smmu_nested_region_info)).wrapping_offset((i) as isize))).region_info)) as *mut cam_smmu_region_info));
                    if (rc) != 0 {
                        break '__lbl_end;
                    }
                }
            }
        }
        if (!((num_regions) != 0)) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_get_memory_regions_info\0".as_ptr()) as *const u8), (5181 as i32), ((b"No memory regions found, at least one needed\0".as_ptr()) as *const u8));
 };
            rc = ((19 as i32)).wrapping_neg();
        }
        return rc;
    } // label: end
    of_node_put(mem_map_node);
    return rc;
    0 as i32
}

// source line 5192
unsafe extern "C" fn cam_smmu_check_for_fault_properties(mut fault_property: *const u8, mut cb: *mut cam_context_bank_info) {
    if (!((strcmp(fault_property, ((b"non-fatal\0".as_ptr()) as *const u8))) != 0)) {
        (*(cb)).non_fatal_faults_en = ((1 as i32)) != 0;
    } else {
        if (!((strcmp(fault_property, ((b"stall-disable\0".as_ptr()) as *const u8))) != 0)) {
            (*(cb)).stall_disable_en = ((1 as i32)) != 0;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_check_for_fault_properties\0".as_ptr()) as *const u8), (5201 as i32), ((b"iommu fault property: %s found for cb: %s\0".as_ptr()) as *const u8), fault_property, (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
}

// source line 5204
unsafe extern "C" fn cam_populate_smmu_context_banks(mut dev: *mut device, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_fault_props: i32 = 0 as i32;
    let mut cb: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut ctx: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dma_coherent: bool = false;
    let mut dma_coherent_hint: bool = false;
    let mut is_found: bool = false;
    let mut fault_property: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_cb_init_fail: {
        '__lbl_end: {
            rc = (0 as i32);
            num_fault_props = (0 as i32);
            ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            if (!(!(dev).is_null())) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5213 as i32), ((b"Error: Invalid device\0".as_ptr()) as *const u8));
 };
                return ((19 as i32)).wrapping_neg();
            }
            if (((iommu_cb_set).cb_init_count) >= ((iommu_cb_set).cb_num)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5219 as i32), ((b"Error: populate more than allocated cb\0".as_ptr()) as *const u8));
 };
                rc = ((521 as i32)).wrapping_neg();
                break '__lbl_cb_init_fail;
            }
            cb = (((((iommu_cb_set).cb_info).wrapping_offset(((iommu_cb_set).cb_init_count) as isize))) as *mut cam_context_bank_info);
            (*(cb)).is_mul_client = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"multiple-client-devices\0".as_ptr()) as *const u8));
            (*(cb)).num_shared_hdl = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"cam-smmu-label\0".as_ptr()) as *const u8));
            if (((*(cb)).num_shared_hdl) > ((6 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5235 as i32), ((b"Invalid count of client names count=%d\0".as_ptr()) as *const u8), (*(cb)).num_shared_hdl);
 };
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(cb)).num_shared_hdl))) { break '__kf_loop_1; }
                    rc = of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"cam-smmu-label\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5246 as i32), ((b"Error: failed to read label from sub device\0".as_ptr()) as *const u8));
 };
                        break '__lbl_cb_init_fail;
                    }
                }
            }
            (*(cb)).num_multi_regions = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"multiple-same-region-clients\0".as_ptr()) as *const u8));
            if (((*(cb)).num_multi_regions) < ((0 as i32))) {
                (*(cb)).num_multi_regions = (0 as i32);
            }
            if (((*(cb)).num_multi_regions) > ((2 as i32))) {
                { cam_print_log((3 as i32), (0 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5260 as i32), ((b"Invalid count of multi region clients = %d\0".as_ptr()) as *const u8), (*(cb)).num_multi_regions);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_cb_init_fail;
            }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((*(cb)).num_multi_regions))) { break '__kf_loop_2; }
                    is_found = ((0 as i32)) != 0;
                    rc = of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"multiple-same-region-clients\0".as_ptr()) as *const u8), j, (((((((&raw mut (*(cb)).multi_region_clients)) as *mut *const u8)).wrapping_offset((j) as isize))) as *mut *const u8));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5272 as i32), ((b"Error: failed to read label from sub device\0".as_ptr()) as *const u8));
 };
                        break '__lbl_cb_init_fail;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((*(cb)).num_shared_hdl))) { break '__kf_loop_3; }
                            if (strcmp((*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (*(cb)).multi_region_clients)) as *mut *const u8)).wrapping_offset((j) as isize)))) != 0 {
                                is_found = ((1 as i32)) != 0;
                                break '__kf_loop_3;
                            }
                        }
                    }
                    if (!(is_found)) {
                        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5287 as i32), ((b"%s multi region client not found in shared client list cb = %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).multi_region_clients)) as *mut *const u8)).wrapping_offset((j) as isize)), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_cb_init_fail;
                    }
                }
            }
            rc = cam_smmu_get_memory_regions_info((*(dev)).of_node, cb);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5295 as i32), ((b"Error: Getting region info\0".as_ptr()) as *const u8));
 };
                return rc;
            }
            if (*(cb)).is_secure {
                (*(cb)).dev = dev;
                { let __lp = ((&raw mut (iommu_cb_set).cb_init_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return (0 as i32);
            }
            if ((r#type) == ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5309 as i32), ((b"Error: QSMMU ctx not supported for : %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                return ((19 as i32)).wrapping_neg();
            }
            ctx = dev;
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5314 as i32), ((b"getting Arm SMMU ctx : %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
            (*(cb)).coherency_mode = (0 as u32);
            dma_coherent = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"dma-coherent\0".as_ptr()) as *const u8));
            dma_coherent_hint = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"dma-coherent-hint-cached\0".as_ptr()) as *const u8));
            if (((((dma_coherent) as i32)) != 0) && ((((dma_coherent_hint) as i32)) != 0)) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5325 as i32), ((b"[%s] : Cannot enable both dma-coherent and dma-coherent-hint-cached\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                return ((53 as i32)).wrapping_neg();
            }
            if dma_coherent {
                (*(cb)).coherency_mode = (((1 as i32)) as u32);
            } else {
                if dma_coherent_hint {
                    (*(cb)).coherency_mode = (((2 as i32)) as u32);
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5335 as i32), ((b"[%s] : io cohereny mode %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), (*(cb)).coherency_mode);
 };
}
 };
            rc = cam_smmu_setup_cb(cb, ctx);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5340 as i32), ((b"Error: failed to setup cb : %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
                break '__lbl_cb_init_fail;
            }
            if ((((((*(cb)).io_support) as i32)) != 0) && (!((*(cb)).domain).is_null())) {
                if (((*((*(cb)).domain)).cookie_type) == ((0 as u32))) {
                    iommu_set_fault_handler((*(cb)).domain, Some(cam_smmu_iommu_fault_handler), (((*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void));
                }
                num_fault_props = of_property_count_strings((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-faults\0".as_ptr()) as *const u8));
                if ((num_fault_props) > ((0 as i32))) {
                    fault_property = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num_fault_props))) { break '__kf_loop_4; }
                            rc = of_property_read_string_index((((*(dev)).of_node) as *const device_node), ((b"qcom,iommu-faults\0".as_ptr()) as *const u8), i, (((&raw mut (fault_property))) as *mut *const u8));
                            if (!((rc) != 0)) {
                                cam_smmu_check_for_fault_properties(fault_property, cb);
                            }
                        }
                    }
                    rc = (0 as i32);
                }
            }
            if (!(!((*(dev)).dma_parms).is_null())) {
                (*(dev)).dma_parms = ((devm_kzalloc(dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
            }
            if (!(!((*(dev)).dma_parms).is_null())) {
                { cam_print_log((3 as i32), (6 as i32), (2 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5370 as i32), ((b"Failed to allocate dma_params\0".as_ptr()) as *const u8));
 };
                (*(dev)).dma_parms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_dma_parameters);
                break '__lbl_end;
            }
            dma_set_max_seg_size(dev, (((4294967295 as u64)) as u32));
            dma_set_seg_boundary(dev, (18446744073709551615 as u64));
            if (iommu_cb_set).is_expanded_memory {
                { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5379 as i32), ((b"[%s] setting max address mask\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
                rc = dma_set_mask_and_coherent(dev, (18446744073709551615 as u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5384 as i32), ((b"[%s] Failed in setting max address mask, rc %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset(((0 as i32)) as isize)), rc);
 };
                }
            }
        } // label: end
        { let __lp = ((&raw mut (iommu_cb_set).cb_init_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_populate_smmu_context_banks\0".as_ptr()) as *const u8), (5390 as i32), ((b"X: cb init count :%d\0".as_ptr()) as *const u8), (iommu_cb_set).cb_init_count);
 };
}
 };
    } // label: cb_init_fail
    return rc;
    0 as i32
}

// source line 5396
unsafe extern "C" fn cam_smmu_mini_dump_entries(mut target: *mut cam_smmu_mini_dump_cb_info, mut src: *mut cam_context_bank_info) {
    let mut i: i32 = (0 as i32);
    let mut state_head: i64 = (0 as i64);
    let mut index: u32 = 0 as u32;
    let mut num_entries: u32 = 0 as u32;
    let mut oldest_entry: u32 = 0 as u32;
    state_head = atomic64_read((((((&raw mut (*(src)).monitor_head)) as *mut atomic64_t)) as *const atomic64_t));
    if ((state_head) == (((((1 as i32)).wrapping_neg()) as i64))) {
        return;
    } else {
        if ((state_head) < ((((100 as i32)) as i64))) {
            num_entries = ((state_head) as u32);
            oldest_entry = (0 as u32);
        } else {
            num_entries = (((100 as i32)) as u32);
            div_u64_rem(((((state_head).wrapping_add((((1 as i32)) as i64)))) as u64), (((100 as i32)) as u32), (((&raw mut (oldest_entry))) as *mut u32));
        }
    }
    index = oldest_entry;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_entries))) { break '__kf_loop_1; }
            memcpy((((((((((&raw mut (*(target)).mapping)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))) as *mut cam_smmu_monitor)) as *mut core::ffi::c_void), (((((((((&raw mut (*(src)).monitor_entries)) as *mut cam_smmu_monitor)).wrapping_offset((index) as isize))) as *mut cam_smmu_monitor)) as *const core::ffi::c_void), (56u64));
            index = { let __a: u32 = ((index).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
        }
    }
}

// source line 5427
unsafe extern "C" fn cam_smmu_mini_dump_cb(mut dst: *mut core::ffi::c_void, mut len: u64, mut priv_data: *mut core::ffi::c_void) -> u64 {
    let mut cb_md: *mut cam_smmu_mini_dump_cb_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_mini_dump_cb_info);
    let mut md: *mut cam_smmu_mini_dump_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_smmu_mini_dump_info);
    let mut cb: *mut cam_context_bank_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_context_bank_info);
    let mut dumped_len: u64 = 0 as u64;
    let mut remain_len: u64 = 0 as u64;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    '__lbl_end: {
        dumped_len = (0 as u64);
        remain_len = len;
        i = (0 as u32);
        j = (0 as u32);
        if (((!(!(dst).is_null()))) || (((len) < ((16u64))))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_mini_dump_cb\0".as_ptr()) as *const u8), (5439 as i32), ((b"Invalid params dst: %pk len:%lu\0".as_ptr()) as *const u8), dst, len);
 };
            return (0 as u64);
        }
        md = ((dst) as *mut cam_smmu_mini_dump_info);
        (*(md)).cb_num = (0 as u32);
        (*(md)).cb = (((((dst) as *mut u8)).wrapping_offset(((16u64)) as isize)) as *mut cam_smmu_mini_dump_cb_info);
        { let __old = dumped_len; let __nv = __old.wrapping_add((16u64)); dumped_len = __nv; __nv };
        remain_len = ((len).wrapping_sub(dumped_len));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((iommu_cb_set).cb_num))) { break '__kf_loop_1; }
                if ((remain_len) < ((6360u64))) {
                    break '__lbl_end;
                }
                cb = (((((iommu_cb_set).cb_info).wrapping_offset((i) as isize))) as *mut cam_context_bank_info);
                cb_md = (((((*(md)).cb).wrapping_offset((i) as isize))) as *mut cam_smmu_mini_dump_cb_info);
                (*(cb_md)).is_mul_client = (*(cb)).is_mul_client;
                (*(cb_md)).is_secure = (*(cb)).is_secure;
                (*(cb_md)).is_secheap_allocated = (*(cb)).is_secheap_allocated;
                (*(cb_md)).is_qdss_allocated = (*(cb)).is_qdss_allocated;
                (*(cb_md)).scratch_buf_support = (*(cb)).scratch_buf_support;
                (*(cb_md)).firmware_support = (*(cb)).firmware_support;
                (*(cb_md)).shared_support = (*(cb)).shared_support;
                (*(cb_md)).io_support = (*(cb)).io_support;
                (*(cb_md)).fwuncached_region_support = (*(cb)).fwuncached_region_support;
                (*(cb_md)).qdss_support = (*(cb)).qdss_support;
                (*(cb_md)).coherency_mode = (*(cb)).coherency_mode;
                (*(cb_md)).state = (*(cb)).state;
                (*(cb_md)).va_start = (*(cb)).va_start;
                (*(cb_md)).discard_iova_start = (*(cb)).discard_iova_start;
                (*(cb_md)).qdss_phy_addr = (*(cb)).qdss_phy_addr;
                (*(cb_md)).va_len = (*(cb)).va_len;
                (*(cb_md)).io_mapping_size = (*(cb)).io_mapping_size;
                (*(cb_md)).shared_mapping_size = (*(cb)).shared_mapping_size;
                (*(cb_md)).discard_iova_len = (*(cb)).discard_iova_len;
                (*(cb_md)).handle = (*(cb)).handle;
                (*(cb_md)).device_count = (*(cb)).device_count;
                (*(cb_md)).num_shared_hdl = (*(cb)).num_shared_hdl;
                (*(cb_md)).secure_count = (*(cb)).secure_count;
                (*(cb_md)).cb_count = (*(cb)).cb_count;
                (*(cb_md)).pf_count = (*(cb)).pf_count;
                memcpy((((((&raw mut (*(cb_md)).scratch_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).scratch_info)) as *mut cam_smmu_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).firmware_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).firmware_info)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).shared_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).shared_info)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).io_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).io_info)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).secheap_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).secheap_info)) as *mut cam_smmu_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).fwuncached_region)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).fwuncached_region)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).qdss_info)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).qdss_info)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                memcpy((((((&raw mut (*(cb_md)).device_mem_region)) as *mut cam_smmu_region_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cb)).device_region)) as *mut cam_smmu_multi_region_info)) as *const core::ffi::c_void), (64u64));
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((((*((iommu_cb_set).cb_info).wrapping_offset((i) as isize))).num_shared_hdl) as u32)))) { break '__kf_loop_2; }
                        scnprintf((((((((&raw mut (*(cb_md)).name)) as *mut [u8; 16])).wrapping_offset((j) as isize))) as *mut u8), (((16 as i32)) as u64), (*((((&raw mut (*(cb)).name)) as *mut *const u8)).wrapping_offset((j) as isize)));
                    }
                }
                cam_smmu_mini_dump_entries(cb_md, cb);
                { let __old = dumped_len; let __nv = __old.wrapping_add((6360u64)); dumped_len = __nv; __nv };
                remain_len = ((len).wrapping_sub(dumped_len));
                { let __lp = ((&raw mut (*(md)).cb_num)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    } // label: end
    return dumped_len;
    0 as u64
}

// source line 5510
unsafe extern "C" fn cam_smmu_set_fatal_pf_mask(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    ((iommu_cb_set).debug_cfg).fatal_pf_mask = ((val) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_set_fatal_pf_mask\0".as_ptr()) as *const u8), (5514 as i32), ((b"Set fatal page fault value: 0x%llx\0".as_ptr()) as *const u8), ((iommu_cb_set).debug_cfg).fatal_pf_mask);
 };
}
 };
    return (0 as i32);
}

// source line 5518
unsafe extern "C" fn cam_smmu_get_fatal_pf_mask(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    (*(val)) = ((((iommu_cb_set).debug_cfg).fatal_pf_mask) as u64);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_get_fatal_pf_mask\0".as_ptr()) as *const u8), (5522 as i32), ((b"Get fatal page fault value: 0x%llx\0".as_ptr()) as *const u8), (*(val)));
 };
}
 };
    return (0 as i32);
}

// source line 112
unsafe extern "C" fn cam_smmu_fatal_pf_mask_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16llu\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_smmu_get_fatal_pf_mask), Some(cam_smmu_set_fatal_pf_mask), ((b"%16llu\0".as_ptr()) as *const u8));
}

// source line 5529
unsafe extern "C" fn cam_smmu_create_debug_fs() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"smmu\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_create_debug_fs\0".as_ptr()) as *const u8), (5539 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        ((iommu_cb_set).debug_cfg).dentry = dbgfileptr;
        debugfs_create_bool(((b"cb_dump_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), ((iommu_cb_set).debug_cfg).dentry, (((&raw mut ((iommu_cb_set).debug_cfg).cb_dump_enable)) as *mut bool));
        debugfs_create_bool(((b"map_profile_enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), ((iommu_cb_set).debug_cfg).dentry, (((&raw mut ((iommu_cb_set).debug_cfg).map_profile_enable)) as *mut bool));
        debugfs_create_file_full(((b"fatal_pf_mask\0".as_ptr()) as *const u8), (((420 as i32)) as u16), ((iommu_cb_set).debug_cfg).dentry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_smmu_fatal_pf_mask))) as *const file_operations));
        debugfs_create_bool(((b"disable_buf_tracking\0".as_ptr()) as *const u8), (((420 as i32)) as u16), ((iommu_cb_set).debug_cfg).dentry, (((&raw mut ((iommu_cb_set).debug_cfg).disable_buf_tracking)) as *mut bool));
    } // label: end
    return rc;
    0 as i32
}

// source line 5559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_driver_init(mut csf_ver: *mut cam_csf_version, mut num_cbs: *mut i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        if (((!(!(csf_ver).is_null()))) || ((!(!(num_cbs).is_null())))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_driver_init\0".as_ptr()) as *const u8), (5565 as i32), ((b"Invalid params csf: %p num_cbs: %p\0".as_ptr()) as *const u8), csf_ver, num_cbs);
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(num_cbs)) = (((iommu_cb_set).cb_num) as i32);
        memcpy(((csf_ver) as *mut core::ffi::c_void), (((((&raw mut (iommu_cb_set).csf_version)) as *mut cam_csf_version)) as *const core::ffi::c_void), (12u64));
        (iommu_cb_set).is_track_buf_disabled = ((iommu_cb_set).debug_cfg).disable_buf_tracking;
        if (!((iommu_cb_set).is_track_buf_disabled)) {
            buf_tracking_pool = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((28800 as u64), (3264 as u32), ((b"cam_smmu_driver_init\0".as_ptr()) as *const u8), (5576 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((28800 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((28800 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((600 as i32)) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((600 as i32)) as u64), (48u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut cam_smmu_buffer_tracker);
            if (!(!(buf_tracking_pool).is_null())) {
                { cam_print_log((3 as i32), (6 as i32), (2 as i32), ((b"cam_smmu_driver_init\0".as_ptr()) as *const u8), (5579 as i32), ((b"[SMMU_BT] Not enough mem for buffer tracker pool\0".as_ptr()) as *const u8));
 };
                break '__lbl_end;
            }
            INIT_LIST_HEAD((((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((600 as i32)))) { break '__kf_loop_1; }
                    INIT_LIST_HEAD((((&raw mut ((*(buf_tracking_pool).wrapping_offset((i) as isize))).list)) as *mut list_head));
                    list_add_tail((((&raw mut ((*(buf_tracking_pool).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head));
                }
            }
        }
    } // label: end
    return (0 as i32);
    0 as i32
}

// source line 5595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_driver_deinit() {
    INIT_LIST_HEAD((((&raw mut (iommu_cb_set).buf_tracker_free_list)) as *mut list_head));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((buf_tracking_pool) as *const core::ffi::c_void)); } } else { { kvfree(((buf_tracking_pool) as *const core::ffi::c_void)); } });
}

// source line 5601
unsafe extern "C" fn cam_smmu_fw_dev_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut i: i32 = 0 as i32;
    let mut num_mem_region: i32 = 0 as i32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
    num_mem_region = of_count_phandle_with_args((((*(dev)).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((((num_mem_region) < ((0 as i32)))) || (((num_mem_region) > ((2 as i32))))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_fw_dev_component_bind\0".as_ptr()) as *const u8), (5614 as i32), ((b"Failed at parsing number of memory region: %d, expected maximum memory region: %d\0".as_ptr()) as *const u8), num_mem_region, (2 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_fw_dev_component_bind\0".as_ptr()) as *const u8), (5618 as i32), ((b"Number of ICP fw memory region: %d\0".as_ptr()) as *const u8), num_mem_region);
 };
}
 };
    icp_fw = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((num_mem_region) as u64)).wrapping_mul((32u64))), (3264 as u32), ((b"cam_smmu_fw_dev_component_bind\0".as_ptr()) as *const u8), (5619 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((num_mem_region) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((num_mem_region) as u64)).wrapping_mul((32u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((num_mem_region) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((num_mem_region) as u64), (32u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } } })) as *mut cam_fw_alloc_info);
    if (!(!(icp_fw).is_null())) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_fw_dev_component_bind\0".as_ptr()) as *const u8), (5621 as i32), ((b"Failed at allocating space for icp fw\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mem_region))) { break '__kf_loop_1; }
            ((*(icp_fw).wrapping_offset((i) as isize))).fw_dev = dev;
            ((*(icp_fw).wrapping_offset((i) as isize))).fw_id = ((i) as u32);
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_fw_dev_component_bind\0".as_ptr()) as *const u8), (5630 as i32), ((b"Binding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
    return (0 as i32);
}

// source line 5637
unsafe extern "C" fn cam_smmu_fw_dev_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((icp_fw) as *const core::ffi::c_void)); } } else { { kvfree(((icp_fw) as *const core::ffi::c_void)); } });
    icp_fw = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_fw_alloc_info);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_fw_dev_component_unbind\0".as_ptr()) as *const u8), (5645 as i32), ((b"Unbinding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
}

// source line 5653
unsafe extern "C" fn cam_smmu_cb_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
    rc = cam_populate_smmu_context_banks(dev, (((2 as i32)) as u32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_cb_component_bind\0".as_ptr()) as *const u8), (5664 as i32), ((b"Error: populating context banks\0".as_ptr()) as *const u8));
 };
        cam_smmu_release_cb(pdev);
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_cb_component_bind\0".as_ptr()) as *const u8), (5669 as i32), ((b"CB component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
    return (0 as i32);
}

// source line 5676
unsafe extern "C" fn cam_smmu_cb_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_cb_component_unbind\0".as_ptr()) as *const u8), (5681 as i32), ((b"Unbinding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
}

// source line 5689
unsafe extern "C" fn cam_smmu_cb_qsmmu_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
    rc = cam_populate_smmu_context_banks(dev, (((1 as i32)) as u32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_cb_qsmmu_component_bind\0".as_ptr()) as *const u8), (5700 as i32), ((b"Failed in populating context banks\0".as_ptr()) as *const u8));
 };
        return ((12 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_cb_qsmmu_component_bind\0".as_ptr()) as *const u8), (5704 as i32), ((b"QSMMU CB component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
    return (0 as i32);
}

// source line 5711
unsafe extern "C" fn cam_smmu_cb_qsmmu_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_cb_qsmmu_component_unbind\0".as_ptr()) as *const u8), (5716 as i32), ((b"Unbinding component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
}

// source line 5724
unsafe extern "C" fn cam_smmu_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = (0 as i64);
    ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (iommu_cb_set).smmu_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (iommu_cb_set).smmu_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (iommu_cb_set).smmu_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (iommu_cb_set).smmu_work)) as *mut work_struct))).func = Some(cam_smmu_page_fault_work);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (iommu_cb_set).payload_list_lock)) as *mut mutex), ((b"&iommu_cb_set.payload_list_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock));
        (*((((&raw mut (iommu_cb_set).s_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (iommu_cb_set).payload_list)) as *mut list_head));
    cam_smmu_create_debug_fs();
    (iommu_cb_set).force_cache_allocs = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"force_cache_allocs\0".as_ptr()) as *const u8));
    (iommu_cb_set).need_shared_buffer_padding = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"need_shared_buffer_padding\0".as_ptr()) as *const u8));
    (iommu_cb_set).is_expanded_memory = of_property_read_bool((((*(dev)).of_node) as *const device_node), ((b"expanded_memory\0".as_ptr()) as *const u8));
    cam_common_register_mini_dump_cb(Some(cam_smmu_mini_dump_cb), ((b"cam_smmu\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    rc = cam_smmu_fetch_csf_version((((&raw mut (iommu_cb_set).csf_version)) as *mut cam_csf_version));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_component_bind\0".as_ptr()) as *const u8), (5751 as i32), ((b"Failed to fetch CSF version: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_component_bind\0".as_ptr()) as *const u8), (5755 as i32), ((b"Main component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
    ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
    { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
    cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
    return (0 as i32);
}

// source line 5762
unsafe extern "C" fn cam_smmu_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    cam_smmu_reset_iommu_table((((1 as i32)) as u32));
    if ((!(dev).is_null()) && (!((*(dev)).dma_parms).is_null())) {
        devm_kfree(dev, (((*(dev)).dma_parms) as *const core::ffi::c_void));
        (*(dev)).dma_parms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_dma_parameters);
    }
    cam_smmu_release_cb(pdev);
    ((iommu_cb_set).debug_cfg).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
}

// source line 5783
unsafe extern "C" fn cam_smmu_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(dev)).dma_parms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_dma_parameters);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_probe\0".as_ptr()) as *const u8), (5789 as i32), ((b"Adding SMMU component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu\0".as_ptr()) as *const u8))) != 0 {
        rc = cam_alloc_smmu_context_banks(dev);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_probe\0".as_ptr()) as *const u8), (5793 as i32), ((b"Failed in allocating context banks\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_component_ops))) as *const component_ops));
    } else {
        if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu-cb\0".as_ptr()) as *const u8))) != 0 {
            rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_cb_component_ops))) as *const component_ops));
        } else {
            if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,qsmmu-cam-cb\0".as_ptr()) as *const u8))) != 0 {
                rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_cb_qsmmu_component_ops))) as *const component_ops));
            } else {
                if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu-fw-dev\0".as_ptr()) as *const u8))) != 0 {
                    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_fw_dev_component_ops))) as *const component_ops));
                } else {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_probe\0".as_ptr()) as *const u8), (5808 as i32), ((b"Unrecognized child device: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    rc = ((19 as i32)).wrapping_neg();
                }
            }
        }
    }
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_probe\0".as_ptr()) as *const u8), (5813 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 5818
unsafe extern "C" fn cam_smmu_remove(mut pdev: *mut platform_device) {
    let mut dev: *mut device = (((&raw mut (*(pdev)).dev)) as *mut device);
    { if core::hint::unlikely((((((debug_mdl) & ((64 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (6 as i32), (4 as i32), ((b"cam_smmu_remove\0".as_ptr()) as *const u8), (5822 as i32), ((b"Removing SMMU component: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
    if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu\0".as_ptr()) as *const u8))) != 0 {
        component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_component_ops))) as *const component_ops));
    } else {
        if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu-cb\0".as_ptr()) as *const u8))) != 0 {
            component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_cb_component_ops))) as *const component_ops));
        } else {
            if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,qsmmu-cam-cb\0".as_ptr()) as *const u8))) != 0 {
                component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_cb_qsmmu_component_ops))) as *const component_ops));
            } else {
                if (of_device_is_compatible((((*(dev)).of_node) as *const device_node), ((b"qcom,msm-cam-smmu-fw-dev\0".as_ptr()) as *const u8))) != 0 {
                    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_smmu_fw_dev_component_ops))) as *const component_ops));
                } else {
                    { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_remove\0".as_ptr()) as *const u8), (5834 as i32), ((b"Unrecognized child device: %s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
                    return;
                }
            }
        }
    }
}

// source line 5851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_smmu_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 5856
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_exit_module() {
    platform_driver_unregister((((&raw mut (cam_smmu_driver))) as *mut platform_driver));
}

