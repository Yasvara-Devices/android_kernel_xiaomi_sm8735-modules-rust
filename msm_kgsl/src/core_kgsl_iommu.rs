// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_iommu
// Source: qcom/opensource/graphics-kernel/kgsl_iommu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t74_trace_kgsl_mmu_pagefault"]
    fn trace_kgsl_mmu_pagefault(device: *mut kgsl_device, page: u64, pt: u32, name: *const u8, op: *const u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static secure_pt_ops: kgsl_mmu_pt_ops = unsafe { { let mut __init: kgsl_mmu_pt_ops = core::mem::zeroed();
__init.mmu_map = Some(kgsl_iommu_secure_map);
__init.mmu_unmap = Some(kgsl_iommu_secure_unmap);
__init.mmu_destroy_pagetable = Some(kgsl_iommu_destroy_pagetable);
__init.get_context_bank = Some(kgsl_iommu_get_context_bank);
__init.get_asid = Some(kgsl_iommu_get_asid);
__init.get_gpuaddr = Some(kgsl_iommu_get_gpuaddr);
__init.put_gpuaddr = Some(kgsl_iommu_put_gpuaddr);
__init.addr_in_range = Some(kgsl_iommu_addr_in_range);
__init } };
    pub static default_pt_ops: kgsl_mmu_pt_ops = unsafe { { let mut __init: kgsl_mmu_pt_ops = core::mem::zeroed();
__init.mmu_map = Some(kgsl_iommu_default_map);
__init.mmu_unmap = Some(kgsl_iommu_default_unmap);
__init.mmu_destroy_pagetable = Some(kgsl_iommu_destroy_default_pagetable);
__init.get_ttbr0 = Some(kgsl_iommu_get_ttbr0);
__init.get_context_bank = Some(kgsl_iommu_get_context_bank);
__init.get_asid = Some(kgsl_iommu_get_asid);
__init.get_gpuaddr = Some(kgsl_iommu_get_gpuaddr);
__init.put_gpuaddr = Some(kgsl_iommu_put_gpuaddr);
__init.addr_in_range = Some(kgsl_iommu_addr_in_range);
__init } };
    pub static iopgtbl_pt_ops: kgsl_mmu_pt_ops = unsafe { { let mut __init: kgsl_mmu_pt_ops = core::mem::zeroed();
__init.mmu_map = Some(kgsl_iopgtbl_map);
__init.mmu_map_child = Some(kgsl_iopgtbl_map_child);
__init.mmu_map_zero_page_to_range = Some(kgsl_iopgtbl_map_zero_page_to_range);
__init.mmu_unmap = Some(kgsl_iopgtbl_unmap);
__init.mmu_unmap_range = Some(kgsl_iopgtbl_unmap_range);
__init.mmu_destroy_pagetable = Some(kgsl_iommu_destroy_pagetable);
__init.get_ttbr0 = Some(kgsl_iommu_get_ttbr0);
__init.get_context_bank = Some(kgsl_iommu_get_context_bank);
__init.get_asid = Some(kgsl_iommu_get_asid);
__init.get_gpuaddr = Some(kgsl_iommu_get_gpuaddr);
__init.put_gpuaddr = Some(kgsl_iommu_put_gpuaddr);
__init.set_svm_region = Some(kgsl_iommu_set_svm_region);
__init.find_svm_region = Some(kgsl_iommu_find_svm_region);
__init.svm_range = Some(kgsl_iommu_svm_range);
__init.addr_in_range = Some(kgsl_iommu_addr_in_range);
__init } };
    pub static mut kgsl_vbo_zero_page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    pub static mut addr_entry_cache: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    pub static kgsl_iopgtbl_tlb_ops: iommu_flush_ops = unsafe { { let mut __init: iommu_flush_ops = core::mem::zeroed();
__init.tlb_flush_all = Some(_tlb_flush_all);
__init.tlb_flush_walk = Some(_tlb_flush_walk);
__init.tlb_add_page = Some(_tlb_add_page);
__init } };
    pub static mut kgsl_guard_page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    pub static mut kgsl_secure_guard_page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    pub static mut kgsl_iommu_clocks: [*const u8; 13] = unsafe { { let mut __init: [*const u8; 13] = core::mem::zeroed();
__init[0] = ((b"gcc_gpu_memnoc_gfx\0".as_ptr()) as *const u8);
__init[1] = ((b"gcc_gpu_snoc_dvm_gfx\0".as_ptr()) as *const u8);
__init[2] = ((b"gpu_cc_ahb\0".as_ptr()) as *const u8);
__init[3] = ((b"gpu_cc_cx_gmu\0".as_ptr()) as *const u8);
__init[4] = ((b"gpu_cc_hlos1_vote_gpu_smmu\0".as_ptr()) as *const u8);
__init[5] = ((b"gpu_cc_hub_aon\0".as_ptr()) as *const u8);
__init[6] = ((b"gpu_cc_hub_cx_int\0".as_ptr()) as *const u8);
__init[7] = ((b"gcc_bimc_gpu_axi\0".as_ptr()) as *const u8);
__init[8] = ((b"gcc_gpu_ahb\0".as_ptr()) as *const u8);
__init[9] = ((b"gcc_gpu_axi_clk\0".as_ptr()) as *const u8);
__init[10] = ((b"gcc_smmu_cfg_clk\0".as_ptr()) as *const u8);
__init[11] = ((b"gcc_gfx_tcu_clk\0".as_ptr()) as *const u8);
__init[12] = ((b"gpu_cc_memnoc_gfx_clk\0".as_ptr()) as *const u8);
__init } };
    pub static kgsl_iommu_ops: kgsl_mmu_ops = unsafe { { let mut __init: kgsl_mmu_ops = core::mem::zeroed();
__init.mmu_close = Some(kgsl_iommu_close);
__init.mmu_start = Some(kgsl_iommu_start);
__init.mmu_ctx_terminated_on_fault = Some(kgsl_iommu_ctx_terminated_on_fault);
__init.mmu_clear_fsr = Some(kgsl_iommu_clear_fsr);
__init.mmu_get_current_ttbr0 = Some(kgsl_iommu_get_current_ttbr0);
__init.mmu_enable_clk = Some(kgsl_iommu_enable_clk);
__init.mmu_disable_clk = Some(kgsl_iommu_disable_clk);
__init.mmu_set_pf_policy = Some(kgsl_iommu_set_pf_policy);
__init.mmu_pagefault_resume = Some(kgsl_iommu_pagefault_resume);
__init.mmu_getpagetable = Some(kgsl_iommu_getpagetable);
__init.mmu_map_global = Some(kgsl_iommu_map_global);
__init.mmu_send_tlb_hint = Some(kgsl_iommu_send_tlb_hint);
__init.mmu_sysfs_init = Some(kgsl_iommu_sysfs_init);
__init } };
    pub static mut pf_types: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"READ\0".as_ptr()) as *const u8);
__init[1] = ((b"WRITE\0".as_ptr()) as *const u8);
__init[2] = ((b"TRANS\0".as_ptr()) as *const u8);
__init[3] = ((b"PERM\0".as_ptr()) as *const u8);
__init[4] = ((b"EXT\0".as_ptr()) as *const u8);
__init[5] = ((b"STALL\0".as_ptr()) as *const u8);
__init } };
    pub static mut dev_attr_pagefaults: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"pagefaults\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(pagefaults_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_pagefault_procs: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"pagefault_procs\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(pagefault_procs_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut iommu_sysfs_attr_list: [*const attribute; 3] = unsafe { { let mut __init: [*const attribute; 3] = core::mem::zeroed();
__init[0] = (((((&raw mut (dev_attr_pagefaults).attr)) as *mut attribute)) as *const attribute);
__init[1] = (((((&raw mut (dev_attr_pagefault_procs).attr)) as *mut attribute)) as *const attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
}
use __globals::secure_pt_ops;
use __globals::default_pt_ops;
use __globals::iopgtbl_pt_ops;
use __globals::kgsl_vbo_zero_page;
use __globals::addr_entry_cache;
use __globals::kgsl_iopgtbl_tlb_ops;
use __globals::kgsl_guard_page;
use __globals::kgsl_secure_guard_page;
use __globals::kgsl_iommu_clocks;
use __globals::kgsl_iommu_ops;
use __globals::pf_types;
use __globals::dev_attr_pagefaults;
use __globals::dev_attr_pagefault_procs;
use __globals::iommu_sysfs_attr_list;

// source line 66
unsafe extern "C" fn _tlb_flush_all(mut cookie: *mut core::ffi::c_void) {
}

// source line 70
unsafe extern "C" fn _tlb_flush_walk(mut iova: u64, mut size: u64, mut granule: u64, mut cookie: *mut core::ffi::c_void) {
}

// source line 75
unsafe extern "C" fn _tlb_add_page(mut gather: *mut iommu_iotlb_gather, mut iova: u64, mut granule: u64, mut cookie: *mut core::ffi::c_void) {
}

// source line 86
unsafe extern "C" fn to_iommu_pt(mut pagetable: *mut kgsl_pagetable) -> *mut kgsl_iommu_pt {
    return { {
}
(((((((pagetable) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_pt) };
}

// source line 91
unsafe extern "C" fn get_llcc_flags(mut mmu: *mut kgsl_mmu) -> u32 {
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as u32);
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as u32);
    }
    return (0 as u32);
}

// source line 104
unsafe extern "C" fn _iommu_get_protection_flags(mut mmu: *mut kgsl_mmu, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut flags: i32 = (11 as i32);
    { let __old = flags; let __nv = (__old | (((get_llcc_flags(mmu)) as i32))); flags = __nv; __nv };
    if ((((*(memdesc)).flags) & ((16777216 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old & ((!((2 as i32))))); flags = __nv; __nv };
    }
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((64 as u64)))) != ((0 as u64))) {
        { let __old = flags; let __nv = (__old | ((32 as i32))); flags = __nv; __nv };
    }
    if ((((*(memdesc)).flags) & ((2147483648 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old | ((4 as i32))); flags = __nv; __nv };
    }
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((128 as u64)))) != ((0 as u64))) {
        { let __old = flags; let __nv = (__old & ((!((8 as i32))))); flags = __nv; __nv };
    }
    return flags;
}

// source line 127
unsafe extern "C" fn get_sg_from_child(mut sgt: *mut sg_table, mut child: *mut kgsl_memdesc, mut offset: u64, mut length: u64) -> i32 {
    let mut npages: i32 = ((((length) >> (((12 as i32)) as u32))) as i32);
    let mut pgoffset: i32 = ((((offset) >> (((12 as i32)) as u32))) as i32);
    let mut target_sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut iter: sg_page_iter = core::mem::zeroed::<sg_page_iter>();
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = 0 as i32;
    if !((*(child)).pages).is_null() {
        return sg_alloc_table_from_pages(sgt, ((*(child)).pages).wrapping_offset((pgoffset) as isize), ((npages) as u32), (0 as u32), length, (3264 as u32));
    }
    ret = sg_alloc_table(sgt, ((npages) as u32), (3264 as u32));
    if (ret) != 0 {
        return ret;
    }
    target_sg = (*(sgt)).sgl;
    {
        __sg_page_iter_start((((&raw mut (iter))) as *mut sg_page_iter), (*((*(child)).sgt)).sgl, (*((*(child)).sgt)).orig_nents, ((pgoffset) as u64));
        '__kf_loop_1: while __sg_page_iter_next((((&raw mut (iter))) as *mut sg_page_iter)) {
            sg_set_page(target_sg, sg_page_iter_page((((&raw mut (iter))) as *mut sg_page_iter)), (((4096 as u64)) as u32), (0 as u32));
            target_sg = sg_next(target_sg);
            if (({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }) == (npages)) {
                break '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 158
unsafe extern "C" fn to_iommu_domain(mut context: *mut kgsl_iommu_context) -> *mut iommu_domain {
    return (*(context)).domain;
}

// source line 163
unsafe extern "C" fn to_kgsl_iommu(mut pt: *mut kgsl_pagetable) -> *mut kgsl_iommu {
    return (((&raw mut (*((*(pt)).mmu)).iommu)) as *mut kgsl_iommu);
}

// source line 175
unsafe extern "C" fn iommu_get_guard_page(mut memdesc: *mut kgsl_memdesc) -> *mut page {
    if kgsl_memdesc_is_secured(((memdesc) as *const kgsl_memdesc)) {
        if (!(!(kgsl_secure_guard_page).is_null())) {
            kgsl_secure_guard_page = kgsl_alloc_secure_page();
        }
        return kgsl_secure_guard_page;
    }
    if (!(!(kgsl_guard_page).is_null())) {
        kgsl_guard_page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
    {
    }
} else {
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
}
_res } };
    }
    return kgsl_guard_page;
}

// source line 191
unsafe extern "C" fn iommu_pgsize(mut pgsize_bitmap: u64, mut iova: u64, mut paddr: u64, mut size: u64, mut count: *mut u64) -> u64 {
    let mut pgsize_idx: u32 = 0 as u32;
    let mut pgsize_idx_next: u32 = 0 as u32;
    let mut pgsizes: u64 = 0 as u64;
    let mut offset: u64 = 0 as u64;
    let mut pgsize: u64 = 0 as u64;
    let mut pgsize_next: u64 = 0 as u64;
    let mut addr_merge: u64 = 0 as u64;
    '__lbl_out_set_count: {
        addr_merge = ((paddr) | (iova));
        pgsizes = ((pgsize_bitmap) & ((((((((0u64)) as i32)) as u64)).wrapping_add((((18446744073709551615 as u64)) & ((((18446744073709551615 as u64)) >> (((((63 as u64)).wrapping_sub(((__fls(size)) as u64)))) as u32))))))));
        if core::hint::likely((addr_merge) != 0) {
            { let __old = pgsizes; let __nv = (__old & ((((((((0u64)) as i32)) as u64)).wrapping_add((((18446744073709551615 as u64)) & ((((18446744073709551615 as u64)) >> (((((63 as u64)).wrapping_sub(((__ffs(addr_merge)) as u64)))) as u32)))))))); pgsizes = __nv; __nv };
        }
        if (!((pgsizes) != 0)) {
            return (0 as u64);
        }
        pgsize_idx = __fls(pgsizes);
        pgsize = (((1 as u64)) << ((pgsize_idx) as u32));
        if (!(!(count).is_null())) {
            return pgsize;
        }
        pgsizes = ((pgsize_bitmap) & ((!((((((((0u64)) as i32)) as u64)).wrapping_add((((18446744073709551615 as u64)) & ((((18446744073709551615 as u64)) >> (((((63 as u64)).wrapping_sub(((pgsize_idx) as u64)))) as u32))))))))));
        if (!((pgsizes) != 0)) {
            break '__lbl_out_set_count;
        }
        pgsize_idx_next = __ffs(pgsizes);
        pgsize_next = (((1 as u64)) << ((pgsize_idx_next) as u32));
        if (((((iova) ^ (paddr))) & (((pgsize_next).wrapping_sub((((1 as i32)) as u64)))))) != 0 {
            break '__lbl_out_set_count;
        }
        offset = ((pgsize_next).wrapping_sub(((addr_merge) & (((pgsize_next).wrapping_sub((((1 as i32)) as u64)))))));
        if ((((offset).wrapping_add(pgsize_next))) <= (size)) {
            size = offset;
        }
    } // label: out_set_count
    (*(count)) = ((size) >> ((pgsize_idx) as u32));
    return pgsize;
    0 as u64
}

// source line 246
unsafe extern "C" fn _iopgtbl_unmap_pages(mut pt: *mut kgsl_iommu_pt, mut gpuaddr: u64, mut size: u64) -> i32 {
    let mut ops: *mut io_pgtable_ops = (*(pt)).pgtbl_ops;
    let mut unmapped: u64 = (0 as u64);
    '__kf_loop_1: while ((unmapped) < (size)) {
        let mut ret: u64 = 0 as u64;
        let mut size_to_unmap: u64 = 0 as u64;
        let mut remaining: u64 = 0 as u64;
        let mut pgcount: u64 = 0 as u64;
        remaining = ((size).wrapping_sub(unmapped));
        size_to_unmap = iommu_pgsize((((*(pt)).info).cfg).pgsize_bitmap, gpuaddr, gpuaddr, remaining, (((&raw mut (pgcount))) as *mut u64));
        if ((size_to_unmap) == ((0 as u64))) {
            break '__kf_loop_1;
        }
        ret = qcom_arm_lpae_unmap_pages(ops, gpuaddr, size_to_unmap, pgcount, (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_iotlb_gather));
        if ((ret) == ((0 as u64))) {
            break '__kf_loop_1;
        }
        { let __old = gpuaddr; let __nv = __old.wrapping_add(ret); gpuaddr = __nv; __nv };
        { let __old = unmapped; let __nv = __old.wrapping_add(ret); unmapped = __nv; __nv };
    }
    return (if ((unmapped) == (size)) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 277
unsafe extern "C" fn kgsl_iommu_flush_tlb(mut mmu: *mut kgsl_mmu) {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    iommu_flush_iotlb_all(to_iommu_domain((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context)));
    if !(((*(iommu)).lpac_context).domain).is_null() {
        iommu_flush_iotlb_all(to_iommu_domain((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context)));
    }
    if !(((*(device)).gmu_core).domain).is_null() {
        iommu_flush_iotlb_all(((*(device)).gmu_core).domain);
    }
}

// source line 293
unsafe extern "C" fn _iopgtbl_unmap(mut pt: *mut kgsl_iommu_pt, mut gpuaddr: u64, mut size: u64) -> i32 {
    let mut ops: *mut io_pgtable_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut io_pgtable_ops);
    let mut ret: i32 = 0 as i32;
    let mut unmapped: u64 = 0 as u64;
    '__lbl_flush: {
        ops = (*(pt)).pgtbl_ops;
        ret = (0 as i32);
        {
            ret = _iopgtbl_unmap_pages(pt, gpuaddr, size);
            if (ret) != 0 {
                return ret;
            }
            break '__lbl_flush;
        }
        unmapped = (((*(ops)).unmap_pages).unwrap_unchecked())(ops, gpuaddr, (4096 as u64), ((size) >> (((12 as i32)) as u32)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_iotlb_gather));
        if ((unmapped) != (size)) {
            return ((22 as i32)).wrapping_neg();
        }
    } // label: flush
    kgsl_iommu_flush_tlb(((*(pt)).base).mmu);
    return (0 as i32);
    0 as i32
}

// source line 316
unsafe extern "C" fn _iopgtbl_map_sg(mut pt: *mut kgsl_iommu_pt, mut gpuaddr: u64, mut sgt: *mut sg_table, mut prot: i32) -> u64 {
    let mut ops: *mut io_pgtable_ops = (*(pt)).pgtbl_ops;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut mapped: u64 = (0 as u64);
    let mut addr: u64 = gpuaddr;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    {
        ret = qcom_arm_lpae_map_sg(ops, addr, (*(sgt)).sgl, (*(sgt)).nents, prot, (3264 as u32), (((&raw mut (mapped))) as *mut u64));
        if (ret) != 0 {
            _iopgtbl_unmap(pt, gpuaddr, mapped);
            return (0 as u64);
        }
        return mapped;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*(sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((i) as u32)) < ((*(sgt)).nents))) { break '__kf_loop_1; }
            let mut size: u64 = (((*(sg)).length) as u64);
            let mut map_size: u64 = (0 as u64);
            let mut phys: u64 = sg_phys(sg);
            ret = (((*(ops)).map_pages).unwrap_unchecked())(ops, addr, phys, (4096 as u64), ((size) >> (((12 as i32)) as u32)), prot, (3264 as u32), (((&raw mut (map_size))) as *mut u64));
            if (ret) != 0 {
                _iopgtbl_unmap(pt, gpuaddr, mapped);
                return (0 as u64);
            }
            { let __old = addr; let __nv = __old.wrapping_add(size); addr = __nv; __nv };
            { let __old = mapped; let __nv = __old.wrapping_add(map_size); mapped = __nv; __nv };
        }
    }
    return mapped;
}

// source line 358
unsafe extern "C" fn kgsl_iommu_send_tlb_hint(mut mmu: *mut kgsl_mmu, mut hint: bool) {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    qcom_skip_tlb_management((((&raw mut (*(((*(iommu)).user_context).pdev)).dev)) as *mut device), hint);
    if !(((*(iommu)).lpac_context).domain).is_null() {
        qcom_skip_tlb_management((((&raw mut (*(((*(iommu)).lpac_context).pdev)).dev)) as *mut device), hint);
    }
    if !(((*(device)).gmu_core).domain).is_null() {
        qcom_skip_tlb_management((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device), hint);
    }
    if (!(hint)) {
        kgsl_iommu_flush_tlb(mmu);
    }
}

// source line 383
unsafe extern "C" fn kgsl_iopgtbl_map_child(mut pt: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut child: *mut kgsl_memdesc, mut child_offset: u64, mut length: u64) -> i32 {
    let mut iommu_pt: *mut kgsl_iommu_pt = to_iommu_pt(pt);
    let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
    let mut flags: u32 = 0 as u32;
    let mut mapped: u64 = 0 as u64;
    let mut ret: i32 = get_sg_from_child((((&raw mut (sgt))) as *mut sg_table), child, child_offset, length);
    if (ret) != 0 {
        return ret;
    }
    flags = ((_iommu_get_protection_flags((*(pt)).mmu, child)) as u32);
    mapped = _iopgtbl_map_sg(iommu_pt, (((*(memdesc)).gpuaddr).wrapping_add(offset)), (((&raw mut (sgt))) as *mut sg_table), ((flags) as i32));
    sg_free_table((((&raw mut (sgt))) as *mut sg_table));
    return (if (mapped) != 0 { (0 as i32) } else { ((12 as i32)).wrapping_neg() });
}

// source line 408
unsafe extern "C" fn kgsl_iopgtbl_unmap_range(mut pt: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut length: u64) -> i32 {
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((offset) >= ((*(memdesc)).size))) || (((((offset).wrapping_add(length))) > ((*(memdesc)).size))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_159();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((34 as i32)).wrapping_neg();
    }
    return _iopgtbl_unmap(to_iommu_pt(pt), (((*(memdesc)).gpuaddr).wrapping_add(offset)), length);
}

// source line 419
unsafe extern "C" fn _iopgtbl_map_page_to_range(mut pt: *mut kgsl_iommu_pt, mut page: *mut page, mut gpuaddr: u64, mut range: u64, mut prot: i32) -> u64 {
    let mut ops: *mut io_pgtable_ops = (*(pt)).pgtbl_ops;
    let mut mapped: u64 = (0 as u64);
    let mut addr: u64 = gpuaddr;
    let mut ret: i32 = 0 as i32;
    '__kf_loop_1: while (range) != 0 {
        let mut map_size: u64 = (0 as u64);
        ret = (((*(ops)).map_pages).unwrap_unchecked())(ops, addr, ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32)), (4096 as u64), (((1 as i32)) as u64), prot, (3264 as u32), (((&raw mut (map_size))) as *mut u64));
        if (ret) != 0 {
            _iopgtbl_unmap(pt, gpuaddr, mapped);
            return (0 as u64);
        }
        { let __old = mapped; let __nv = __old.wrapping_add(map_size); mapped = __nv; __nv };
        { let __old = addr; let __nv = __old.wrapping_add((4096 as u64)); addr = __nv; __nv };
        { let __old = range; let __nv = __old.wrapping_sub((4096 as u64)); range = __nv; __nv };
    }
    return mapped;
}

// source line 445
unsafe extern "C" fn kgsl_iopgtbl_map_zero_page_to_range(mut pt: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut length: u64) -> i32 {
    let mut flags: u32 = (((((11 as i32)) as u32)) | (get_llcc_flags((*(pt)).mmu)));
    let mut iommu_pt: *mut kgsl_iommu_pt = to_iommu_pt(pt);
    let mut page: *mut page = kgsl_vbo_zero_page;
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(page).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_160();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((offset) >= ((*(memdesc)).size))) || (((((offset).wrapping_add(length))) > ((*(memdesc)).size))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_161();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((34 as i32)).wrapping_neg();
    }
    if (!((_iopgtbl_map_page_to_range(iommu_pt, page, (((*(memdesc)).gpuaddr).wrapping_add(offset)), length, ((flags) as i32))) != 0)) {
        return ((12 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 473
unsafe extern "C" fn kgsl_iopgtbl_map(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut pt: *mut kgsl_iommu_pt = to_iommu_pt(pagetable);
    let mut mapped: u64 = 0 as u64;
    let mut padding: u64 = 0 as u64;
    let mut prot: i32 = _iommu_get_protection_flags((*(pagetable)).mmu, memdesc);
    if (!(!((*(memdesc)).sgt).is_null())) {
        let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
        let mut ret: i32 = sg_alloc_table_from_pages((((&raw mut (sgt))) as *mut sg_table), (*(memdesc)).pages, (*(memdesc)).page_count, (0 as u32), (*(memdesc)).size, (3264 as u32));
        if (ret) != 0 {
            return ret;
        }
        mapped = _iopgtbl_map_sg(pt, (*(memdesc)).gpuaddr, (((&raw mut (sgt))) as *mut sg_table), prot);
        sg_free_table((((&raw mut (sgt))) as *mut sg_table));
    } else {
        mapped = _iopgtbl_map_sg(pt, (*(memdesc)).gpuaddr, (*(memdesc)).sgt, prot);
    }
    if ((mapped) == ((0 as u64))) {
        return ((12 as i32)).wrapping_neg();
    }
    padding = ((kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc))).wrapping_sub(mapped));
    if (padding) != 0 {
        let mut page: *mut page = iommu_get_guard_page(memdesc);
        let mut ret: u64 = 0 as u64;
        if !(page).is_null() {
            ret = _iopgtbl_map_page_to_range(pt, page, (((*(memdesc)).gpuaddr).wrapping_add(mapped)), padding, ((prot) & ((!((2 as i32))))));
        }
        if (((!(!(page).is_null()))) || ((!((ret) != 0)))) {
            _iopgtbl_unmap(pt, (*(memdesc)).gpuaddr, mapped);
            return ((12 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 521
unsafe extern "C" fn kgsl_iopgtbl_unmap(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    return _iopgtbl_unmap(to_iommu_pt(pagetable), (*(memdesc)).gpuaddr, kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc)));
}

// source line 528
unsafe extern "C" fn _iommu_unmap(mut domain: *mut iommu_domain, mut addr: u64, mut size: u64) -> i32 {
    let mut unmapped: u64 = (0 as u64);
    if (!(!(domain).is_null())) {
        return (0 as i32);
    }
    if (((addr) & ((281474976710656 as u64)))) != 0 {
        { let __old = addr; let __nv = (__old | ((18446462598732840960 as u64))); addr = __nv; __nv };
    }
    unmapped = iommu_unmap(domain, addr, size);
    return (if ((unmapped) == (size)) { (0 as i32) } else { ((12 as i32)).wrapping_neg() });
}

// source line 545
unsafe extern "C" fn _iommu_map_page_to_range(mut domain: *mut iommu_domain, mut page: *mut page, mut gpuaddr: u64, mut range: u64, mut prot: i32) -> u64 {
    let mut mapped: u64 = (0 as u64);
    let mut addr: u64 = gpuaddr;
    if (!(!(page).is_null())) {
        return (0 as u64);
    }
    if (((gpuaddr) & ((281474976710656 as u64)))) != 0 {
        { let __old = gpuaddr; let __nv = (__old | ((18446462598732840960 as u64))); gpuaddr = __nv; __nv };
    }
    '__kf_loop_1: while (range) != 0 {
        let mut ret: i32 = iommu_map(domain, addr, ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32)), (4096 as u64), prot, (3264 as u32));
        if (ret) != 0 {
            iommu_unmap(domain, gpuaddr, mapped);
            return (0 as u64);
        }
        { let __old = addr; let __nv = __old.wrapping_add((4096 as u64)); addr = __nv; __nv };
        { let __old = mapped; let __nv = __old.wrapping_add((4096 as u64)); mapped = __nv; __nv };
        { let __old = range; let __nv = __old.wrapping_sub((4096 as u64)); range = __nv; __nv };
    }
    return mapped;
}

// source line 580
unsafe extern "C" fn _iommu_map_sg(mut domain: *mut iommu_domain, mut gpuaddr: u64, mut sgt: *mut sg_table, mut prot: i32) -> i64 {
    if (((gpuaddr) & ((281474976710656 as u64)))) != 0 {
        { let __old = gpuaddr; let __nv = (__old | ((18446462598732840960 as u64))); gpuaddr = __nv; __nv };
    }
    return kgsl_mmu_map_sg(domain, gpuaddr, (*(sgt)).sgl, (*(sgt)).orig_nents, prot);
}

// source line 591
unsafe extern "C" fn _kgsl_iommu_map(mut mmu: *mut kgsl_mmu, mut domain: *mut iommu_domain, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut prot: i32 = _iommu_get_protection_flags(mmu, memdesc);
    let mut mapped: i64 = 0 as i64;
    let mut padding: u64 = 0 as u64;
    let mut ret: i32 = (0 as i32);
    if (!(!((*(memdesc)).pages).is_null())) {
        mapped = _iommu_map_sg(domain, (*(memdesc)).gpuaddr, (*(memdesc)).sgt, prot);
    } else {
        let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
        ret = sg_alloc_table_from_pages((((&raw mut (sgt))) as *mut sg_table), (*(memdesc)).pages, (*(memdesc)).page_count, (0 as u32), (*(memdesc)).size, (3264 as u32));
        if (ret) != 0 {
            return ret;
        }
        mapped = _iommu_map_sg(domain, (*(memdesc)).gpuaddr, (((&raw mut (sgt))) as *mut sg_table), prot);
        sg_free_table((((&raw mut (sgt))) as *mut sg_table));
    }
    if ((mapped) <= ((0 as i64))) {
        return (((if (mapped) != 0 { mapped } else { ((((12 as i32)).wrapping_neg()) as i64) })) as i32);
    }
    padding = ((kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc))).wrapping_sub(((mapped) as u64)));
    if (padding) != 0 {
        let mut page: *mut page = iommu_get_guard_page(memdesc);
        let mut guard_mapped: u64 = 0 as u64;
        if !(page).is_null() {
            guard_mapped = _iommu_map_page_to_range(domain, page, (((*(memdesc)).gpuaddr).wrapping_add(((mapped) as u64))), padding, ((prot) & ((!((2 as i32))))));
        }
        if (((!(!(page).is_null()))) || ((!((guard_mapped) != 0)))) {
            _iommu_unmap(domain, (*(memdesc)).gpuaddr, ((mapped) as u64));
            ret = ((12 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 642
unsafe extern "C" fn kgsl_iommu_secure_map(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*((*(pagetable)).mmu)).iommu)) as *mut kgsl_iommu);
    let mut domain: *mut iommu_domain = to_iommu_domain((((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context));
    return _kgsl_iommu_map((*(pagetable)).mmu, domain, memdesc);
}

// source line 655
unsafe extern "C" fn is_lower_address(mut mmu: *mut kgsl_mmu, mut addr: u64) -> bool {
    return ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((addr) < ((562400197607424 as u64)))));
}

// source line 661
unsafe extern "C" fn _kgsl_iommu_unmap(mut domain: *mut iommu_domain, mut memdesc: *mut kgsl_memdesc) -> i32 {
    if (((((*(memdesc)).size) == ((0 as u64)))) || ((((*(memdesc)).gpuaddr) == ((0 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    return _iommu_unmap(domain, (*(memdesc)).gpuaddr, kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc)));
}

// source line 672
unsafe extern "C" fn kgsl_iommu_default_map(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut mmu: *mut kgsl_mmu = (*(pagetable)).mmu;
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut lpac: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    let mut ret: i32 = 0 as i32;
    if is_lower_address(mmu, (*(memdesc)).gpuaddr) {
        return kgsl_iopgtbl_map(pagetable, memdesc);
    }
    domain = to_iommu_domain((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    ret = _kgsl_iommu_map(mmu, domain, memdesc);
    lpac = to_iommu_domain((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    if (((!((ret) != 0))) && (!(lpac).is_null())) {
        ret = _kgsl_iommu_map(mmu, lpac, memdesc);
        if (ret) != 0 {
            _kgsl_iommu_unmap(domain, memdesc);
        }
    }
    return ret;
}

// source line 703
unsafe extern "C" fn kgsl_iommu_secure_unmap(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*((*(pagetable)).mmu)).iommu)) as *mut kgsl_iommu);
    if (((((*(memdesc)).size) == ((0 as u64)))) || ((((*(memdesc)).gpuaddr) == ((0 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    return _kgsl_iommu_unmap(to_iommu_domain((((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context)), memdesc);
}

// source line 715
unsafe extern "C" fn kgsl_iommu_default_unmap(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut mmu: *mut kgsl_mmu = (*(pagetable)).mmu;
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut ret: i32 = 0 as i32;
    if (((((*(memdesc)).size) == ((0 as u64)))) || ((((*(memdesc)).gpuaddr) == ((0 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if is_lower_address(mmu, (*(memdesc)).gpuaddr) {
        return kgsl_iopgtbl_unmap(pagetable, memdesc);
    }
    ret = _kgsl_iommu_unmap(to_iommu_domain((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context)), memdesc);
    { let __old = ret; let __nv = (__old | (_kgsl_iommu_unmap(to_iommu_domain((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context)), memdesc))); ret = __nv; __nv };
    return ret;
}

// source line 736
unsafe extern "C" fn kgsl_iommu_addr_is_global(mut mmu: *mut kgsl_mmu, mut addr: u64) -> bool {
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((addr) >= ((562400197607424 as u64)));
    }
    return ((((addr) >= ((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (3963613184 as u64) } else { (((4160749568 as u32)) as u64) })))) && (((addr) < ((((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (3963613184 as u64) } else { (((4160749568 as u32)) as u64) })).wrapping_add((((62914560 as i32)) as u64)))))));
}

// source line 746
unsafe extern "C" fn kgsl_iommu_reg(mut ctx: *mut kgsl_iommu_context, mut offset: u32) -> *mut core::ffi::c_void {
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*((*(ctx)).kgsldev)).mmu).iommu)) as *mut kgsl_iommu);
    if (!(((*(iommu)).cb0_offset) != 0)) {
        let mut reg: u32 = readl_relaxed(((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((36 as i32)) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
        (*(iommu)).pagesize = (((if ({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((reg) as u64)) & ((2147483648 as u64)))) >> (((31 as i32)) as u32)) } }) != 0 { (65536 as i32) } else { (4096 as i32) })) as u32);
        (*(iommu)).cb0_offset = (((*(iommu)).pagesize).wrapping_mul((((((1 as i32)) << (((({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((reg) as u64)) & ((1879048192 as u64)))) >> (((28 as i32)) as u32)) } }).wrapping_add((((1 as i32)) as u64)))) as u32))) as u32)));
    }
    return ((((((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((*(iommu)).cb0_offset) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((*(ctx)).cb_num) as u32)).wrapping_mul((*(iommu)).pagesize))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void);
}

// source line 770
unsafe extern "C" fn KGSL_IOMMU_GET_CTX_REG_Q(mut ctx: *mut kgsl_iommu_context, mut offset: u32) -> u64 {
    let mut addr: *mut core::ffi::c_void = kgsl_iommu_reg(ctx, offset);
    return readq_relaxed(((addr) as *const core::ffi::c_void));
}

// source line 777
unsafe extern "C" fn KGSL_IOMMU_SET_CTX_REG(mut ctx: *mut kgsl_iommu_context, mut offset: u32, mut val: u32) {
    let mut addr: *mut core::ffi::c_void = kgsl_iommu_reg(ctx, offset);
    writel_relaxed(val, ((addr) as *mut core::ffi::c_void));
}

// source line 785
unsafe extern "C" fn KGSL_IOMMU_GET_CTX_REG(mut ctx: *mut kgsl_iommu_context, mut offset: u32) -> u32 {
    let mut addr: *mut core::ffi::c_void = kgsl_iommu_reg(ctx, offset);
    return readl_relaxed(((addr) as *const core::ffi::c_void));
}

// source line 795
unsafe extern "C" fn kgsl_iommu_map_secure_global(mut mmu: *mut kgsl_mmu, mut memdesc: *mut kgsl_memdesc) {
    if IS_ERR_OR_NULL((((*(mmu)).securepagetable) as *const core::ffi::c_void)) {
        return;
    }
    if (!(((*(memdesc)).gpuaddr) != 0)) {
        let mut ret: i32 = kgsl_iommu_get_gpuaddr((*(mmu)).securepagetable, memdesc);
        if ({ let mut __ret_warn_on: i32 = (((!((!((ret) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_162();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
            return;
        }
    }
    kgsl_iommu_secure_map((*(mmu)).securepagetable, memdesc);
}

// source line 814
unsafe extern "C" fn global_get_offset(mut device: *mut kgsl_device, mut size: u64, mut r#priv: *mut atomic_t) -> u64 {
    let mut start: i32 = (0 as i32);
    let mut bit: i32 = 0 as i32;
    if (!(!((*(device)).global_map).is_null())) {
        (*(device)).global_map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((240 as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((240 as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u64);
        if (!(!((*(device)).global_map).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as u64);
        }
    }
    if ((((((atomic_read(((r#priv) as *const atomic_t))) as u64)) & ((256 as u64)))) != ((0 as u64))) {
        let mut offset: u32 = (((((((15360 as i32)) as u64)).wrapping_sub(((size) >> (((12 as i32)) as u32))))) as u32);
        start = (({ let __a: u32 = get_random_u32(); let __b: u32 = offset; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    }
    '__kf_loop_1: while ((start) >= ((0 as i32))) {
        bit = ((bitmap_find_next_zero_area((*(device)).global_map, (((15360 as i32)) as u64), ((start) as u64), ((((size) >> (((12 as i32)) as u32))) as u32), (0 as u64))) as i32);
        if ((bit) < ((15360 as i32))) {
            break '__kf_loop_1;
        }
        { let __old = start; let __nv = (__old).wrapping_sub(1); start = __nv; __old };
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((start) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_163();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((((12 as i32)).wrapping_neg()) as u64);
    }
    bitmap_set((*(device)).global_map, ((bit) as u32), ((((size) >> (((12 as i32)) as u32))) as u32));
    return ((((bit) << (((12 as i32)) as u32))) as u64);
}

// source line 855
unsafe extern "C" fn kgsl_iommu_map_global(mut mmu: *mut kgsl_mmu, mut memdesc: *mut kgsl_memdesc, mut padding: u32) {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if ((((*(memdesc)).flags) & ((8 as u64)))) != 0 {
        kgsl_iommu_map_secure_global(mmu, memdesc);
        return;
    }
    if (!(((*(memdesc)).gpuaddr) != 0)) {
        let mut offset: u64 = global_get_offset(device, (((*(memdesc)).size).wrapping_add(((padding) as u64))), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
        if core::hint::unlikely(((((((offset) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))) {
            return;
        }
        (*(memdesc)).gpuaddr = (((*((*(mmu)).defaultpagetable)).global_base).wrapping_add(offset));
    }
    kgsl_iommu_default_map((*(mmu)).defaultpagetable, memdesc);
}

// source line 882
unsafe extern "C" fn print_entry(mut dev: *mut device, mut entry: *mut kgsl_mem_entry, mut pid: i32) {
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (!(!(entry).is_null())) {
        { {
}
_dev_crit(((dev) as *const device), ((b"**EMPTY**\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    kgsl_get_memory_usage((((&raw mut (name))) as *mut u8), (32u64), ((*(entry)).memdesc).flags);
    { {
}
_dev_err(((dev) as *const device), ((b"[%016llX - %016llX] %s %s (pid = %d) (%s)\n\0".as_ptr()) as *const u8), ((*(entry)).memdesc).gpuaddr, ((((((*(entry)).memdesc).gpuaddr).wrapping_add(((*(entry)).memdesc).size))).wrapping_sub((((1 as i32)) as u64))), (if ((((((atomic_read((((((&raw mut ((*(entry)).memdesc).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((1 as u64)))) != ((0 as u64))) { ((b"(+guard)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if ((*(entry)).pending_free) != 0 { ((b"(pending free)\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), pid, (((&raw mut (name))) as *mut u8));
 };
}

// source line 903
unsafe extern "C" fn kgsl_iommu_check_if_freed(mut dev: *mut device, mut context: *mut kgsl_iommu_context, mut addr: u64, mut ptname: u32) {
    let mut gpuaddr: u64 = addr;
    let mut size: u64 = (0 as u64);
    let mut flags: u64 = (0 as u64);
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut pid: i32 = 0 as i32;
    if (!((kgsl_memfree_find_entry(((ptname) as i32), (((&raw mut (gpuaddr))) as *mut u64), (((&raw mut (size))) as *mut u64), (((&raw mut (flags))) as *mut u64), (((&raw mut (pid))) as *mut i32))) != 0)) {
        return;
    }
    kgsl_get_memory_usage((((&raw mut (name))) as *mut u8), (32u64), flags);
    { {
}
_dev_err(((dev) as *const device), ((b"---- premature free ----\n\0".as_ptr()) as *const u8));
 };
    { {
}
_dev_err(((dev) as *const device), ((b"[%8.8llX-%8.8llX] (%s) was already freed by pid %d\n\0".as_ptr()) as *const u8), gpuaddr, ((gpuaddr).wrapping_add(size)), (((&raw mut (name))) as *mut u8), pid);
 };
}

// source line 922
unsafe extern "C" fn kgsl_iommu_get_process(mut ptbase: u64) -> *mut kgsl_process_private {
    let mut p: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut iommu_pt: *mut kgsl_iommu_pt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pt);
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        p = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(p)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; p = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(p)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            iommu_pt = to_iommu_pt((*(p)).pagetable);
            if (((*(iommu_pt)).ttbr0) == (((ptbase) & ((281474976710655 as u64))))) {
                if (!((kgsl_process_private_get(p)) != 0)) {
                    p = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
                }
                _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
                return p;
            }
        }
    }
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
}

// source line 945
unsafe extern "C" fn kgsl_iommu_add_fault_info(mut context: *mut kgsl_context, mut addr: u64, mut flags: i32) {
    let mut report: *mut kgsl_pagefault_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagefault_report);
    let mut fault_flag: u32 = (0 as u32);
    if (((!(!(context).is_null()))) || ((!(((((*(context)).flags) & ((((1073741824 as i32)) as u32)))) != 0)))) {
        return;
    }
    report = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_pagefault_report);
    if (!(!(report).is_null())) {
        return;
    }
    if (((flags) & ((4 as i32)))) != 0 {
        fault_flag = (((4 as i32)) as u32);
    } else {
        if (((flags) & ((8 as i32)))) != 0 {
            fault_flag = (((8 as i32)) as u32);
        } else {
            if (((flags) & ((16 as i32)))) != 0 {
                fault_flag = (((16 as i32)) as u32);
            } else {
                if (((flags) & ((32 as i32)))) != 0 {
                    fault_flag = (((32 as i32)) as u32);
                }
            }
        }
    }
    { let __old = fault_flag; let __nv = (__old | ((((if (((flags) & ((1 as i32)))) != 0 { (2 as i32) } else { (1 as i32) })) as u32))); fault_flag = __nv; __nv };
    (*(report)).fault_addr = addr;
    (*(report)).fault_type = fault_flag;
    if (kgsl_add_fault(context, (((1 as i32)) as u32), ((report) as *mut core::ffi::c_void))) != 0 {
        kfree(((report) as *const core::ffi::c_void));
    }
}

// source line 976
unsafe extern "C" fn _increment_pf_counts(mut iommu: *mut kgsl_iommu, mut proc_priv: *mut kgsl_process_private, mut flags: i32) {
    let mut r#type: u32 = 0 as u32;
    let mut cur_idx: i32 = 0 as i32;
    let mut new_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut proc: *mut kgsl_iommu_pf_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pf_proc);
    '__lbl_unlock: {
        '__lbl_write_new_idx: {
            cur_idx = ((1 as i32)).wrapping_neg();
            new_idx = ((1 as i32)).wrapping_neg();
            _raw_write_lock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
            { let __lp = ((((((&raw mut (*(iommu)).pf_type_counts)) as *mut u32)).wrapping_offset(((!((!((((flags) & ((1 as i32)))) != 0))))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            r#type = (((({ let __v = (((flags) & ((!((1 as i32)))))) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32);
            if ((((r#type) as u64)) < ((6 as u64))) {
                { let __lp = ((((((&raw mut (*(iommu)).pf_type_counts)) as *mut u32)).wrapping_offset((r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            if (!(!(proc_priv).is_null())) {
                break '__lbl_unlock;
            }
            { let __lp = ((&raw mut (*(proc_priv)).pf_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((((((&raw mut (*(proc_priv)).pf_type_counts)) as *mut u32)).wrapping_offset(((!((!((((flags) & ((1 as i32)))) != 0))))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if ((((r#type) as u64)) < ((6 as u64))) {
                { let __lp = ((((((&raw mut (*(proc_priv)).pf_type_counts)) as *mut u32)).wrapping_offset((r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            {
                i = (((9 as u64)) as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                    if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
                    proc = (((((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((i) as isize))) as *mut kgsl_iommu_pf_proc);
                    if (!((strcmp((((((&raw mut (*(proc)).comm)) as *mut u8)) as *const u8), (((((&raw mut (*(proc_priv)).comm)) as *mut u8)) as *const u8))) != 0)) {
                        (*(proc_priv)).pf_count = { let __lp = ((&raw mut (*(proc)).pf_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        (*((((&raw mut (*(proc_priv)).pf_type_counts)) as *mut u32)).wrapping_offset(((!((!((((flags) & ((1 as i32)))) != 0))))) as isize)) = { let __lp = ((((((&raw mut (*(proc)).pf_type_counts)) as *mut u32)).wrapping_offset(((!((!((((flags) & ((1 as i32)))) != 0))))) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        if ((((r#type) as u64)) < ((6 as u64))) {
                            (*((((&raw mut (*(proc_priv)).pf_type_counts)) as *mut u32)).wrapping_offset((r#type) as isize)) = { let __lp = ((((((&raw mut (*(proc)).pf_type_counts)) as *mut u32)).wrapping_offset((r#type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                        }
                        cur_idx = i;
                        break '__kf_loop_1;
                    }
                    if (((*(proc)).pf_count) < ((*(proc_priv)).pf_count)) {
                        new_idx = i;
                    }
                }
            }
            if ((cur_idx) < ((0 as i32))) {
                if ((new_idx) >= ((0 as i32))) {
                    break '__lbl_write_new_idx;
                }
                break '__lbl_unlock;
            }
            {
                new_idx = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = new_idx; let __nv = (__old).wrapping_add(1); new_idx = __nv; __old }; }
                    if !(((new_idx) < (cur_idx))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).pf_count) < ((*(proc_priv)).pf_count)) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((new_idx) == (cur_idx)) {
                break '__lbl_unlock;
            }
            ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((cur_idx) as isize))).pf_count = ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).pf_count;
            memcpy((((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((cur_idx) as isize))).pf_type_counts)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).pf_type_counts)) as *mut u32)) as *const core::ffi::c_void), (24u64));
            sized_strscpy((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((cur_idx) as isize))).comm)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).comm)) as *mut u8)) as *const u8), (16 as u64));
        } // label: write_new_idx
        ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).pf_count = (*(proc_priv)).pf_count;
        memcpy((((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).pf_type_counts)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(proc_priv)).pf_type_counts)) as *mut u32)) as *const core::ffi::c_void), (24u64));
        sized_strscpy((((&raw mut ((*((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((new_idx) as isize))).comm)) as *mut u8), (((((&raw mut (*(proc_priv)).comm)) as *mut u8)) as *const u8), (16 as u64));
    } // label: unlock
    _raw_write_unlock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
}

// source line 1062
unsafe extern "C" fn kgsl_iommu_print_fault(mut mmu: *mut kgsl_mmu, mut ctxt: *mut kgsl_iommu_context, mut addr: u64, mut ptbase: u64, mut contextid: u32, mut flags: i32, mut private: *mut kgsl_process_private, mut context: *mut kgsl_context) {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut prev: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut next: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut fault_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut comm: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ptname: u32 = (0 as u32);
    let mut drawctxt: *mut adreno_context = (if !(context).is_null() { { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context) });
    let mut id: i32 = 0 as i32;
    if !(private).is_null() {
        comm = (((((&raw mut (*(private)).comm)) as *mut u8)) as *const u8);
        ptname = ((pid_nr((*(private)).pid)) as u32);
    }
    trace_kgsl_mmu_pagefault(device, addr, ptname, comm, (((if (((flags) & ((1 as i32)))) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"read\0".as_ptr()) as *mut u8) })) as *const u8));
    if (((flags) & ((4 as i32)))) != 0 {
        fault_type = ((b"translation\0".as_ptr()) as *const u8);
    } else {
        if (((flags) & ((8 as i32)))) != 0 {
            fault_type = ((b"permission\0".as_ptr()) as *const u8);
        } else {
            if (((flags) & ((16 as i32)))) != 0 {
                fault_type = ((b"external\0".as_ptr()) as *const u8);
            } else {
                if (((flags) & ((32 as i32)))) != 0 {
                    fault_type = ((b"transaction stalled\0".as_ptr()) as *const u8);
                } else {
                    fault_type = ((b"unknown\0".as_ptr()) as *const u8);
                }
            }
        }
    }
    _increment_pf_counts((((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu), private, flags);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if (!((kgsl_mmu_log_fault_addr(mmu, ptbase, addr)) != 0)) {
            return;
        }
    }
    if (!((___ratelimit((((&raw mut (*(ctxt)).ratelimit)) as *mut ratelimit_state), ((b"kgsl_iommu_print_fault\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"GPU PAGE FAULT: addr = %lX group id= %d name=%s drawctxt=%d context pid = %d ctx_type=%s\n\0".as_ptr()) as *const u8), addr, ptname, comm, contextid, (if !(context).is_null() { (*(context)).tid } else { (0 as i32) }), (if !(drawctxt).is_null() { kgsl_context_type((((*(drawctxt)).r#type) as i32)) } else { ((b"ANY\0".as_ptr()) as *const u8) }));
 };
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"context=%s TTBR0=0x%llx (%s %s fault)\n\0".as_ptr()) as *const u8), (*(ctxt)).name, ptbase, (if (((flags) & ((1 as i32)))) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"read\0".as_ptr()) as *mut u8) }), fault_type);
 };
    if ((*(gpudev)).iommu_fault_block).is_some() {
        let mut fsynr1: u32 = KGSL_IOMMU_GET_CTX_REG(ctxt, (((108 as i32)) as u32));
        { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"FAULTING BLOCK: %s\n\0".as_ptr()) as *const u8), (((*(gpudev)).iommu_fault_block).unwrap_unchecked())(device, fsynr1));
 };
    }
    if (((flags) & ((8 as i32)))) != 0 {
        return;
    }
    kgsl_iommu_check_if_freed((*(device)).dev, ctxt, addr, ptname);
    if kgsl_iommu_addr_is_global(mmu, addr) {
        { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"Fault in global memory\n\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!(!(private).is_null())) {
        return;
    }
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"---- nearby memory ----\n\0".as_ptr()) as *const u8));
 };
    spin_lock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(private)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)))) { break '__kf_loop_1; }
            let mut cur: u64 = ((*(entry)).memdesc).gpuaddr;
            if ((cur) < (addr)) {
                if (((!(!(prev).is_null()))) || (((((*(prev)).memdesc).gpuaddr) < (cur)))) {
                    prev = entry;
                }
            }
            if ((cur) > (addr)) {
                if (((!(!(next).is_null()))) || (((((*(next)).memdesc).gpuaddr) > (cur)))) {
                    next = entry;
                }
            }
        }
    }
    print_entry((*(device)).dev, prev, pid_nr((*(private)).pid));
    { {
}
_dev_crit((((*(device)).dev) as *const device), ((b"<- fault @ %16.16lx\n\0".as_ptr()) as *const u8), addr);
 };
    print_entry((*(device)).dev, next, pid_nr((*(private)).pid));
    spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
}

// source line 1173
unsafe extern "C" fn kgsl_iommu_check_stall_on_fault(mut ctx: *mut kgsl_iommu_context, mut mmu: *mut kgsl_mmu, mut flags: i32) -> bool {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if (!((((flags) & ((32 as i32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((0 as i32)) != 0;
    }
    if (*(ctx)).stalled_on_fault {
        return ((0 as i32)) != 0;
    }
    if (!((mutex_trylock((((&raw mut (*(device)).mutex)) as *mut mutex))) != 0)) {
        return ((1 as i32)) != 0;
    }
    if gmu_core_isenabled(device) {
        kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
    } else {
        kgsl_pwrctrl_change_state(device, (32 as i32));
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((1 as i32)) != 0;
}

// source line 1210
unsafe extern "C" fn kgsl_iommu_fault_handler(mut mmu: *mut kgsl_mmu, mut ctx: *mut kgsl_iommu_context, mut addr: u64, mut flags: i32) -> i32 {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut ptbase: u64 = 0 as u64;
    let mut contextidr: u32 = 0 as u32;
    let mut stall: bool = false;
    let mut terminate: bool = false;
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    ptbase = KGSL_IOMMU_GET_CTX_REG_Q(ctx, (((32 as i32)) as u32));
    contextidr = KGSL_IOMMU_GET_CTX_REG(ctx, (((52 as i32)) as u32));
    private = kgsl_iommu_get_process(ptbase);
    context = kgsl_context_get(device, contextidr);
    stall = kgsl_iommu_check_stall_on_fault(ctx, mmu, flags);
    terminate = ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0));
    kgsl_iommu_print_fault(mmu, ctx, addr, ptbase, contextidr, flags, private, context);
    kgsl_iommu_add_fault_info(context, addr, flags);
    if (((((stall) as i32)) != 0) || ((((terminate) as i32)) != 0)) {
        let mut sctlr: u32 = KGSL_IOMMU_GET_CTX_REG(ctx, (0 as u32));
        { let __old = sctlr; let __nv = (__old & ((((!((64 as i32)))) as u32))); sctlr = __nv; __nv };
        KGSL_IOMMU_SET_CTX_REG(ctx, (0 as u32), sctlr);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        if stall {
            let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
            (*(ctx)).stalled_on_fault = ((1 as i32)) != 0;
            adreno_scheduler_fault(adreno_dev, (((8 as u64)) as u32));
        }
    }
    kgsl_context_put(context);
    kgsl_process_private_put(private);
    if (((!((((((stall) as i32)) != 0) || ((((terminate) as i32)) != 0))))) && ((((kgsl_iommu_addr_is_global(mmu, addr)) as i32)) != 0)) {
        return ((38 as i32)).wrapping_neg();
    }
    return (if (((((stall) as i32)) != 0) || ((((terminate) as i32)) != 0)) { ((16 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 1273
unsafe extern "C" fn kgsl_iommu_default_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut addr: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut mmu: *mut kgsl_mmu = ((token) as *mut kgsl_mmu);
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    return kgsl_iommu_fault_handler(mmu, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), addr, flags);
}

// source line 1283
unsafe extern "C" fn kgsl_iommu_lpac_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut addr: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut mmu: *mut kgsl_mmu = ((token) as *mut kgsl_mmu);
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut ctx: *mut kgsl_iommu_context = (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context);
    let mut fsynr0: u32 = 0 as u32;
    let mut fsynr1: u32 = 0 as u32;
    fsynr0 = KGSL_IOMMU_GET_CTX_REG(ctx, (((104 as i32)) as u32));
    fsynr1 = KGSL_IOMMU_GET_CTX_REG(ctx, (((108 as i32)) as u32));
    { {
}
_dev_crit((((*({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) })).dev) as *const device), ((b"LPAC PAGE FAULT iova=0x%16lx, fsynr0=0x%x, fsynr1=0x%x\n\0".as_ptr()) as *const u8), addr, fsynr0, fsynr1);
 };
    return kgsl_iommu_fault_handler(mmu, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context), addr, flags);
}

// source line 1302
unsafe extern "C" fn kgsl_iommu_secure_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut addr: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut mmu: *mut kgsl_mmu = ((token) as *mut kgsl_mmu);
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    return kgsl_iommu_fault_handler(mmu, (((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context), addr, flags);
}

// source line 1316
unsafe extern "C" fn kgsl_iommu_disable_clk(mut mmu: *mut kgsl_mmu) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    atomic_dec((((&raw mut (*(iommu)).clk_enable_count)) as *mut atomic_t));
    { let mut __ret_warn_on: i32 = (((!((!(((atomic_read((((((&raw mut (*(iommu)).clk_enable_count)) as *mut atomic_t)) as *const atomic_t))) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_164();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    clk_bulk_disable_unprepare((*(iommu)).num_clks, (((*(iommu)).clks) as *const clk_bulk_data));
    if (!(IS_ERR_OR_NULL((((*(iommu)).cx_regulator) as *const core::ffi::c_void)))) {
        regulator_disable((*(iommu)).cx_regulator);
    }
    if pm_runtime_enabled((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device)) {
        pm_runtime_put_sync((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device));
    }
}

// source line 1341
unsafe extern "C" fn kgsl_iommu_enable_clk(mut mmu: *mut kgsl_mmu) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    if (!(IS_ERR_OR_NULL((((*(iommu)).cx_regulator) as *const core::ffi::c_void)))) {
        { let mut __ret_warn_on: i32 = (((!((!((regulator_enable((*(iommu)).cx_regulator)) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_165();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    if pm_runtime_enabled((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device)) {
        { let mut __ret_warn_on: i32 = (((!((!((pm_runtime_resume_and_get((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_166();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    }
    { let mut __ret_warn_on: i32 = (((!((!((clk_bulk_prepare_enable((*(iommu)).num_clks, (((*(iommu)).clks) as *const clk_bulk_data))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_167();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    atomic_inc((((&raw mut (*(iommu)).clk_enable_count)) as *mut atomic_t));
}

// source line 1357
unsafe extern "C" fn kgsl_iommu_get_ttbr0(mut pagetable: *mut kgsl_pagetable) -> u64 {
    let mut pt: *mut kgsl_iommu_pt = to_iommu_pt(pagetable);
    return (*(pt)).ttbr0;
}

// source line 1366
unsafe extern "C" fn kgsl_iommu_set_ttbr0(mut context: *mut kgsl_iommu_context, mut mmu: *mut kgsl_mmu, mut pgtbl_cfg: *const io_pgtable_cfg) {
    let mut adreno_smmu: *mut adreno_smmu_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_smmu_priv);
    if (!(!((*(context)).domain).is_null())) {
        return;
    }
    adreno_smmu = ((dev_get_drvdata((((((&raw mut (*((*(context)).pdev)).dev)) as *mut device)) as *const device))) as *mut adreno_smmu_priv);
    kgsl_iommu_enable_clk(mmu);
    (((*(adreno_smmu)).set_ttbr0_cfg).unwrap_unchecked())((*(adreno_smmu)).cookie, pgtbl_cfg);
    kgsl_iommu_disable_clk(mmu);
}

// source line 1383
unsafe extern "C" fn kgsl_iommu_get_context_bank(mut pt: *mut kgsl_pagetable, mut context: *mut kgsl_context) -> i32 {
    let mut iommu: *mut kgsl_iommu = to_kgsl_iommu(pt);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    if kgsl_context_is_lpac(context) {
        domain = to_iommu_domain((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    } else {
        domain = to_iommu_domain((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    }
    return qcom_iommu_get_context_bank_nr(domain);
}

// source line 1396
unsafe extern "C" fn kgsl_iommu_get_asid(mut pt: *mut kgsl_pagetable, mut context: *mut kgsl_context) -> i32 {
    let mut iommu: *mut kgsl_iommu = to_kgsl_iommu(pt);
    let mut domain: *mut iommu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    if kgsl_context_is_lpac(context) {
        domain = to_iommu_domain((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    } else {
        domain = to_iommu_domain((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    }
    return qcom_iommu_get_asid_nr(domain);
}

// source line 1409
unsafe extern "C" fn kgsl_iommu_destroy_default_pagetable(mut pagetable: *mut kgsl_pagetable) {
    let mut device: *mut kgsl_device = { {
}
((((((((*(pagetable)).mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut pt: *mut kgsl_iommu_pt = to_iommu_pt(pagetable);
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    {
        md = { {
}
((((((((*((((&raw mut (*(device)).globals)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(md)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; md = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(md)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).globals)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(md)).memdesc).flags) & ((8 as u64)))) != 0 {
                continue '__kf_loop_1;
            }
            kgsl_iommu_default_unmap(pagetable, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc));
        }
    }
    kfree(((pt) as *const core::ffi::c_void));
}

// source line 1425
unsafe extern "C" fn kgsl_iommu_destroy_pagetable(mut pagetable: *mut kgsl_pagetable) {
    let mut pt: *mut kgsl_iommu_pt = to_iommu_pt(pagetable);
    qcom_free_io_pgtable_ops((*(pt)).pgtbl_ops);
    kfree(((pt) as *const core::ffi::c_void));
}

// source line 1433
unsafe extern "C" fn _enable_gpuhtw_llc(mut mmu: *mut kgsl_mmu, mut domain: *mut iommu_domain) {
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if (((*(mmu)).subtype) == ((((1 as i32)) as u32))) {
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            iommu_set_pgtable_quirks(domain, (2147483648 as u64));
        }
    } else {
        iommu_set_pgtable_quirks(domain, (64 as u64));
    }
}

// source line 1446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_set_smmu_aperture(mut device: *mut kgsl_device, mut context: *mut kgsl_iommu_context) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    ret = qcom_scm_kgsl_set_smmu_aperture((((*(context)).cb_num) as u32));
    if ((ret) == (((16 as i32)).wrapping_neg())) {
        ret = qcom_scm_kgsl_set_smmu_aperture((((*(context)).cb_num) as u32));
    }
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to set the SMMU aperture: %d. The aperture needs to be set to use per-process pagetables\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 1465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_set_smmu_lpac_aperture(mut device: *mut kgsl_device, mut context: *mut kgsl_iommu_context) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((5 as i32)) as u64), (((((&raw mut ((*(device)).mmu).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)))) {
        return (0 as i32);
    }
    ret = qcom_scm_kgsl_set_smmu_lpac_aperture((((*(context)).cb_num) as u32));
    if ((ret) == (((16 as i32)).wrapping_neg())) {
        ret = qcom_scm_kgsl_set_smmu_lpac_aperture((((*(context)).cb_num) as u32));
    }
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to set the LPAC SMMU aperture: %d. The aperture needs to be set to use per-process pagetables\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 1487
unsafe extern "C" fn kgsl_iopgtbl_alloc(mut ctx: *mut kgsl_iommu_context, mut pt: *mut kgsl_iommu_pt) -> i32 {
    let mut adreno_smmu: *mut adreno_smmu_priv = ((dev_get_drvdata((((((&raw mut (*((*(ctx)).pdev)).dev)) as *mut device)) as *const device))) as *mut adreno_smmu_priv);
    let mut cfg: *const io_pgtable_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *const io_pgtable_cfg);
    let mut domain: *mut core::ffi::c_void = (((*(adreno_smmu)).cookie) as *mut core::ffi::c_void);
    if !((*(adreno_smmu)).cookie).is_null() {
        cfg = (((*(adreno_smmu)).get_ttbr1_cfg).unwrap_unchecked())((*(adreno_smmu)).cookie);
    }
    if (!(!(cfg).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (*(pt)).info = (*(adreno_smmu)).pgtbl_info;
    ((*(pt)).info).cfg = (*(cfg));
    { let __lp = ((&raw mut (((*(pt)).info).cfg).quirks)) as *mut u64; let __old = *__lp; let __nv = (__old & ((!((32 as u64))))); *__lp = __nv; __nv };
    (((*(pt)).info).cfg).tlb = (((&raw const (kgsl_iopgtbl_tlb_ops))) as *const iommu_flush_ops);
    (*(pt)).pgtbl_ops = qcom_alloc_io_pgtable_ops(((((2 as i32)).wrapping_neg()) as u32), (((&raw mut (*(pt)).info)) as *mut qcom_io_pgtable_info), domain);
    if (!(!((*(pt)).pgtbl_ops).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(pt)).ttbr0 = ((((*(pt)).info).cfg).arm_lpae_s1_cfg).ttbr;
    return (0 as i32);
}

// source line 1512
unsafe extern "C" fn kgsl_iommu_default_pagetable(mut mmu: *mut kgsl_mmu) -> *mut kgsl_pagetable {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut iommu_pt: *mut kgsl_iommu_pt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pt);
    let mut ret: i32 = 0 as i32;
    iommu_pt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_iommu_pt);
    if (!(!(iommu_pt).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    kgsl_mmu_pagetable_init(mmu, (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable), (0 as u32));
    ((*(iommu_pt)).base).fault_addr = (!((0 as u64)));
    ((*(iommu_pt)).base).rbtree = { let mut __init: rb_root = core::mem::zeroed();
__init.rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init };
    ((*(iommu_pt)).base).pt_ops = (((&raw const (default_pt_ops))) as *const kgsl_mmu_pt_ops);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(iommu_pt)).base).compat_va_start = (((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).uche_gmem_base).wrapping_add((*((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gmem_size));
        ((*(iommu_pt)).base).compat_va_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4026527744 as u64) } else { (3963613184 as u64) }) } else { (((3204448256 as u32)) as u64) });
        ((*(iommu_pt)).base).va_start = (274877906944 as u64);
        ((*(iommu_pt)).base).va_end = (549755813888 as u64);
    } else {
        ((*(iommu_pt)).base).va_start = (((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).uche_gmem_base).wrapping_add((*((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gmem_size));
        ((*(iommu_pt)).base).va_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (3963613184 as u64) } else { (((4160749568 as u32)) as u64) });
        ((*(iommu_pt)).base).compat_va_start = ((*(iommu_pt)).base).va_start;
        ((*(iommu_pt)).base).compat_va_end = ((*(iommu_pt)).base).va_end;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        ((*(iommu_pt)).base).global_base = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (3963613184 as u64) } else { (((4160749568 as u32)) as u64) });
        kgsl_mmu_pagetable_add(mmu, (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable));
        return (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable);
    }
    ((*(iommu_pt)).base).global_base = (562400197607424 as u64);
    ret = kgsl_iopgtbl_alloc((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), iommu_pt);
    if (ret) != 0 {
        kfree(((iommu_pt) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    kgsl_mmu_pagetable_add(mmu, (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable));
    return (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable);
}

// source line 1567
unsafe extern "C" fn kgsl_iommu_secure_pagetable(mut mmu: *mut kgsl_mmu) -> *mut kgsl_pagetable {
    let mut iommu_pt: *mut kgsl_iommu_pt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pt);
    if (!((*(mmu)).secured)) {
        return ((__kforge_err_ptr((((((1 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    iommu_pt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_iommu_pt);
    if (!(!(iommu_pt).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    kgsl_mmu_pagetable_init(mmu, (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable), (((1 as i32)) as u32));
    ((*(iommu_pt)).base).fault_addr = (!((0 as u64)));
    ((*(iommu_pt)).base).rbtree = { let mut __init: rb_root = core::mem::zeroed();
__init.rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init };
    ((*(iommu_pt)).base).pt_ops = (((&raw const (secure_pt_ops))) as *const kgsl_mmu_pt_ops);
    ((*(iommu_pt)).base).compat_va_start = (4026531840 as u64);
    ((*(iommu_pt)).base).compat_va_end = (4294967296 as u64);
    ((*(iommu_pt)).base).va_start = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4294967296 as u64) } else { (4026531840 as u64) });
    ((*(iommu_pt)).base).va_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (8321495040 as u64) } else { (4294967296 as u64) });
    kgsl_mmu_pagetable_add(mmu, (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable));
    return (((&raw mut (*(iommu_pt)).base)) as *mut kgsl_pagetable);
}

// source line 1598
unsafe extern "C" fn kgsl_iopgtbl_pagetable(mut mmu: *mut kgsl_mmu, mut name: u32) -> *mut kgsl_pagetable {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut pt: *mut kgsl_iommu_pt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pt);
    let mut ret: i32 = 0 as i32;
    pt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((352u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_iommu_pt);
    if (!(!(pt).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    kgsl_mmu_pagetable_init(mmu, (((&raw mut (*(pt)).base)) as *mut kgsl_pagetable), name);
    ((*(pt)).base).fault_addr = (!((0 as u64)));
    ((*(pt)).base).rbtree = { let mut __init: rb_root = core::mem::zeroed();
__init.rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
__init };
    ((*(pt)).base).pt_ops = (((&raw const (iopgtbl_pt_ops))) as *const kgsl_mmu_pt_ops);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        ((*(pt)).base).compat_va_start = (((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).uche_gmem_base).wrapping_add((*((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gmem_size));
        ((*(pt)).base).compat_va_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4026527744 as u64) } else { (3963613184 as u64) }) } else { (((3204448256 as u32)) as u64) });
        ((*(pt)).base).va_start = (274877906944 as u64);
        ((*(pt)).base).va_end = (549755813888 as u64);
        {
            ((*(pt)).base).svm_start = (68719476736 as u64);
            ((*(pt)).base).svm_end = (274877906944 as u64);
        }
    } else {
        ((*(pt)).base).va_start = (((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).uche_gmem_base).wrapping_add((*((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gmem_size));
        ((*(pt)).base).va_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (3963613184 as u64) } else { (((4160749568 as u32)) as u64) });
        ((*(pt)).base).compat_va_start = ((*(pt)).base).va_start;
        ((*(pt)).base).compat_va_end = ((*(pt)).base).va_end;
        ((*(pt)).base).svm_start = (((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).uche_gmem_base).wrapping_add((*((*({ {
}
((((((({ {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).gmem_size));
        ((*(pt)).base).svm_end = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (4026527744 as u64) } else { (3963613184 as u64) }) } else { (((3204448256 as u32)) as u64) });
    }
    {
        {
        }
    }
    ((*(pt)).base).va_hint = ((*(pt)).base).va_start;
    ret = kgsl_iopgtbl_alloc((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), pt);
    if (ret) != 0 {
        kfree(((pt) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_pagetable);
    }
    kgsl_mmu_pagetable_add(mmu, (((&raw mut (*(pt)).base)) as *mut kgsl_pagetable));
    return (((&raw mut (*(pt)).base)) as *mut kgsl_pagetable);
}

// source line 1658
unsafe extern "C" fn kgsl_iommu_getpagetable(mut mmu: *mut kgsl_mmu, mut name: u64) -> *mut kgsl_pagetable {
    let mut pt: *mut kgsl_pagetable = kgsl_get_pagetable(name);
    if !(pt).is_null() {
        return pt;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (*(mmu)).defaultpagetable;
    }
    pt = kgsl_iopgtbl_pagetable(mmu, ((name) as u32));
    if (!(!(pt).is_null())) {
        return (*(mmu)).defaultpagetable;
    }
    return pt;
}

// source line 1684
unsafe extern "C" fn kgsl_iommu_detach_context(mut context: *mut kgsl_iommu_context) {
    if (!(!((*(context)).domain).is_null())) {
        return;
    }
    iommu_detach_device((*(context)).domain, (((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    iommu_domain_free((*(context)).domain);
    (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    platform_device_put((*(context)).pdev);
    (*(context)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
}

// source line 1699
unsafe extern "C" fn kgsl_iommu_close(mut mmu: *mut kgsl_mmu) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    kgsl_mmu_putpagetable((*(mmu)).defaultpagetable);
    kgsl_mmu_putpagetable((*(mmu)).securepagetable);
    { let mut _wq: *mut workqueue_struct = (kgsl_driver).workqueue;
__flush_workqueue(_wq);
 };
    (*(mmu)).defaultpagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    (*(mmu)).securepagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    kgsl_iommu_set_ttbr0((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context), mmu, (core::ptr::null_mut::<core::ffi::c_void>() as *const io_pgtable_cfg));
    kgsl_iommu_set_ttbr0((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), mmu, (core::ptr::null_mut::<core::ffi::c_void>() as *const io_pgtable_cfg));
    kgsl_iommu_detach_context((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    kgsl_iommu_detach_context((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    kgsl_iommu_detach_context((((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context));
    kgsl_free_secure_page(kgsl_secure_guard_page);
    kgsl_secure_guard_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    if ((kgsl_guard_page) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut page))) {
        __free_pages(kgsl_guard_page, (0 as u32));
        kgsl_guard_page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    }
    if pm_runtime_enabled((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device)) {
        pm_runtime_disable((((&raw mut (*((*(iommu)).pdev)).dev)) as *mut device));
    }
    kmem_cache_destroy(addr_entry_cache);
    addr_entry_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
}

// source line 1741
unsafe extern "C" fn _iommu_context_set_prr(mut mmu: *mut kgsl_mmu, mut ctx: *mut kgsl_iommu_context) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut page: *mut page = kgsl_vbo_zero_page;
    let mut val: u32 = 0 as u32;
    if (((*(ctx)).cb_num) < ((0 as i32))) {
        return;
    }
    if (!(!((*(ctx)).domain).is_null())) {
        return;
    }
    if (!(!(page).is_null())) {
        return;
    }
    writel_relaxed(((((((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32))) & ((((4294967295 as u32)) as u64)))) as u32), ((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((24584 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    writel_relaxed(((((((((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32))) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32), ((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((24588 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
    val = KGSL_IOMMU_GET_CTX_REG(ctx, (((4 as i32)) as u32));
    { let __old = val; let __nv = (__old | ((((32 as u64)) as u32))); val = __nv; __nv };
    KGSL_IOMMU_SET_CTX_REG(ctx, (((4 as i32)) as u32), val);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1772
unsafe extern "C" fn kgsl_iommu_configure_gpu_sctlr(mut mmu: *mut kgsl_mmu, mut pf_policy: u64, mut ctx: *mut kgsl_iommu_context) {
    let mut sctlr_val: u32 = KGSL_IOMMU_GET_CTX_REG(ctx, (0 as u32));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (pf_policy))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (pf_policy))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (pf_policy))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            { let __old = sctlr_val; let __nv = (__old & ((((!((128 as i32)))) as u32))); sctlr_val = __nv; __nv };
            { let __old = sctlr_val; let __nv = (__old & ((((!((256 as i32)))) as u32))); sctlr_val = __nv; __nv };
        } else {
            { let __old = sctlr_val; let __nv = (__old | ((((128 as i32)) as u32))); sctlr_val = __nv; __nv };
            { let __old = sctlr_val; let __nv = (__old & ((((!((256 as i32)))) as u32))); sctlr_val = __nv; __nv };
        }
    } else {
        { let __old = sctlr_val; let __nv = (__old & ((((!((128 as i32)))) as u32))); sctlr_val = __nv; __nv };
        { let __old = sctlr_val; let __nv = (__old | ((((256 as i32)) as u32))); sctlr_val = __nv; __nv };
    }
    KGSL_IOMMU_SET_CTX_REG(ctx, (0 as u32), sctlr_val);
}

// source line 1810
unsafe extern "C" fn _ctx_terminated_on_fault(mut mmu: *mut kgsl_mmu, mut ctx: *mut kgsl_iommu_context) -> bool {
    let mut fsr: u32 = 0 as u32;
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return ((0 as i32)) != 0;
    }
    kgsl_iommu_enable_clk(mmu);
    fsr = KGSL_IOMMU_GET_CTX_REG(ctx, (((88 as i32)) as u32));
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    kgsl_iommu_disable_clk(mmu);
    if (((((fsr) as u64)) & ((!((1536 as u64)))))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1842
unsafe extern "C" fn kgsl_iommu_ctx_terminated_on_fault(mut mmu: *mut kgsl_mmu) -> bool {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    if _ctx_terminated_on_fault(mmu, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1852
unsafe extern "C" fn kgsl_iommu_start(mut mmu: *mut kgsl_mmu) -> i32 {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    kgsl_iommu_enable_clk(mmu);
    if (((*(mmu)).subtype) != ((((1 as i32)) as u32))) {
        writel_relaxed((((2 as i32)) as u32), ((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((26624 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        writel_relaxed((((1 as i32)) as u32), ((((((*(iommu)).regbase) as *mut u8).wrapping_offset(((25760 as i32)) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    }
    kgsl_iommu_configure_gpu_sctlr(mmu, (*(mmu)).pfpolicy, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    _iommu_context_set_prr(mmu, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    if (*(mmu)).secured {
        _iommu_context_set_prr(mmu, (((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context));
    }
    if !(((*(iommu)).lpac_context).domain).is_null() {
        _iommu_context_set_prr(mmu, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
        kgsl_iommu_configure_gpu_sctlr(mmu, (*(mmu)).pfpolicy, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    }
    kgsl_iommu_disable_clk(mmu);
    return (0 as i32);
}

// source line 1885
unsafe extern "C" fn kgsl_iommu_context_clear_fsr(mut mmu: *mut kgsl_mmu, mut ctx: *mut kgsl_iommu_context) {
    let mut sctlr_val: u32 = 0 as u32;
    if ((((((*(ctx)).stalled_on_fault) as i32)) != 0) || ((((_ctx_terminated_on_fault(mmu, ctx)) as i32)) != 0)) {
        let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
        kgsl_iommu_enable_clk(mmu);
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"kgsl_iommu_context_clear_fsr\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Clearing pagefault bits in FSR\n\0".as_ptr()) as *const u8));
 };
            }
        }
        KGSL_IOMMU_SET_CTX_REG(ctx, (((88 as i32)) as u32), (4294967295 as u32));
        sctlr_val = KGSL_IOMMU_GET_CTX_REG(ctx, (0 as u32));
        { let __old = sctlr_val; let __nv = (__old | ((((64 as i32)) as u32))); sctlr_val = __nv; __nv };
        KGSL_IOMMU_SET_CTX_REG(ctx, (0 as u32), sctlr_val);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
        kgsl_iommu_disable_clk(mmu);
        if (*(ctx)).stalled_on_fault {
            (*(ctx)).stalled_on_fault = ((0 as i32)) != 0;
        }
    }
}

// source line 1916
unsafe extern "C" fn kgsl_iommu_clear_fsr(mut mmu: *mut kgsl_mmu) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    kgsl_iommu_context_clear_fsr(mmu, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    if !(((*(iommu)).lpac_context).domain).is_null() {
        kgsl_iommu_context_clear_fsr(mmu, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    }
}

// source line 1926
unsafe extern "C" fn kgsl_iommu_context_pagefault_resume(mut iommu: *mut kgsl_iommu, mut ctx: *mut kgsl_iommu_context, mut terminate: bool) {
    let mut sctlr_val: u32 = 0 as u32;
    '__lbl_clear_fsr: {
        sctlr_val = (0 as u32);
        if (!((*(ctx)).stalled_on_fault)) {
            return;
        }
        if (!(terminate)) {
            break '__lbl_clear_fsr;
        }
        sctlr_val = KGSL_IOMMU_GET_CTX_REG(ctx, (0 as u32));
        { let __old = sctlr_val; let __nv = (__old & ((((!((128 as i32)))) as u32))); sctlr_val = __nv; __nv };
        { let __old = sctlr_val; let __nv = (__old & ((((!((256 as i32)))) as u32))); sctlr_val = __nv; __nv };
        KGSL_IOMMU_SET_CTX_REG(ctx, (0 as u32), sctlr_val);
        {
            {
            }
            core::arch::asm!("dsb st", options(nostack));
        }
    } // label: clear_fsr
    KGSL_IOMMU_SET_CTX_REG(ctx, (((88 as i32)) as u32), (4294967295 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    KGSL_IOMMU_SET_CTX_REG(ctx, (((8 as i32)) as u32), (((1 as i32)) as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 1980
unsafe extern "C" fn kgsl_iommu_pagefault_resume(mut mmu: *mut kgsl_mmu, mut terminate: bool) {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    kgsl_iommu_context_pagefault_resume(iommu, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), terminate);
    if !(((*(iommu)).lpac_context).domain).is_null() {
        kgsl_iommu_context_pagefault_resume(iommu, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context), terminate);
    }
}

// source line 1991
unsafe extern "C" fn kgsl_iommu_get_current_ttbr0(mut mmu: *mut kgsl_mmu, mut context: *mut kgsl_context) -> u64 {
    let mut val: u64 = 0 as u64;
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    let mut ctx: *mut kgsl_iommu_context = (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context);
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    if kgsl_context_is_lpac(context) {
        ctx = (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context);
    }
    if (((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0) || (((((*(device)).snapshot_atomic) as i32)) != 0)) {
        return (0 as u64);
    }
    if (((*(ctx)).cb_num) < ((0 as i32))) {
        return (0 as u64);
    }
    kgsl_iommu_enable_clk(mmu);
    val = KGSL_IOMMU_GET_CTX_REG_Q(ctx, (((32 as i32)) as u32));
    kgsl_iommu_disable_clk(mmu);
    return val;
}

// source line 2026
unsafe extern "C" fn kgsl_iommu_set_pf_policy_ctxt(mut mmu: *mut kgsl_mmu, mut pf_policy: u64, mut ctx: *mut kgsl_iommu_context) -> i32 {
    let mut cur: i32 = 0 as i32;
    let mut new: i32 = 0 as i32;
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    cur = (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(mmu)).pfpolicy)) as *mut u64)) as *const u64))) as i32) });
    new = (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (pf_policy))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (pf_policy))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (pf_policy))) as *mut u64)) as *const u64))) as i32) });
    if ((cur) == (new)) {
        return (0 as i32);
    }
    kgsl_iommu_enable_clk(mmu);
    kgsl_iommu_configure_gpu_sctlr(mmu, pf_policy, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    if !(((*(iommu)).lpac_context).domain).is_null() {
        kgsl_iommu_configure_gpu_sctlr(mmu, pf_policy, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    }
    kgsl_iommu_disable_clk(mmu);
    return (0 as i32);
}

// source line 2048
unsafe extern "C" fn kgsl_iommu_set_pf_policy(mut mmu: *mut kgsl_mmu, mut pf_policy: u64) -> i32 {
    let mut iommu: *mut kgsl_iommu = (((&raw mut (*(mmu)).iommu)) as *mut kgsl_iommu);
    kgsl_iommu_set_pf_policy_ctxt(mmu, pf_policy, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    if !(((*(iommu)).lpac_context).domain).is_null() {
        kgsl_iommu_set_pf_policy_ctxt(mmu, pf_policy, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    }
    return (0 as i32);
}

// source line 2061
unsafe extern "C" fn _find_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64) -> *mut kgsl_iommu_addr_entry {
    let mut node: *mut rb_node = ((*(pagetable)).rbtree).rb_node;
    '__kf_loop_1: while ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut entry: *mut kgsl_iommu_addr_entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
        if ((gpuaddr) < ((*(entry)).base)) {
            node = (*(node)).rb_left;
        } else {
            if ((gpuaddr) > ((*(entry)).base)) {
                node = (*(node)).rb_right;
            } else {
                return entry;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry);
}

// source line 2081
unsafe extern "C" fn _remove_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64) -> i32 {
    let mut entry: *mut kgsl_iommu_addr_entry = _find_gpuaddr(pagetable, gpuaddr);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!(entry).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"GPU address %llx doesn't exist\n\0".as_ptr()) as *const u8), gpuaddr);
    __kabi_asm_msm_kgsl_kgsl_iommu_168();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((12 as i32)).wrapping_neg();
    }
    if (((*(pagetable)).va_hint) == ((((*(entry)).base).wrapping_add((*(entry)).size)))) {
        let mut prev: *mut kgsl_iommu_addr_entry = { let mut ____ptr: *mut rb_node = rb_prev((((((&raw mut (*(entry)).node)) as *mut rb_node)) as *const rb_node));
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry) }) };
        (*(pagetable)).va_hint = (*(pagetable)).va_start;
        if !(prev).is_null() {
            (*(pagetable)).va_hint = { let mut __UNIQUE_ID_x__905: u64 = (((*(prev)).base).wrapping_add((*(prev)).size));
let mut __UNIQUE_ID_y__906: u64 = (*(pagetable)).va_start;
(if ((__UNIQUE_ID_x__905) > (__UNIQUE_ID_y__906)) { __UNIQUE_ID_x__905 } else { __UNIQUE_ID_y__906 }) };
        }
    }
    rb_erase((((&raw mut (*(entry)).node)) as *mut rb_node), (((&raw mut (*(pagetable)).rbtree)) as *mut rb_root));
    kmem_cache_free(addr_entry_cache, ((entry) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2111
unsafe extern "C" fn _insert_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64, mut new: *mut kgsl_iommu_addr_entry) -> i32 {
    let mut node: *mut *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut rb_node);
    let mut parent: *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
    node = (((&raw mut ((*(pagetable)).rbtree).rb_node)) as *mut *mut rb_node);
    '__kf_loop_1: while (((*(node))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut this: *mut kgsl_iommu_addr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry);
        parent = (*(node));
        this = { {
}
(((((((parent) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
        if (((*(new)).base) < ((*(this)).base)) {
            node = (((&raw mut (*(parent)).rb_left)) as *mut *mut rb_node);
        } else {
            if (((*(new)).base) > ((*(this)).base)) {
                node = (((&raw mut (*(parent)).rb_right)) as *mut *mut rb_node);
            } else {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
let mut rtn: i32 = ((true) as i32);
if core::hint::unlikely((((rtn) != 0) && ((___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"_insert_gpuaddr\0".as_ptr()) as *const u8))) != 0))) {
    { let mut __ret_warn_on: i32 = (((!((!((rtn) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"duplicate gpuaddr: 0x%llx\n\0".as_ptr()) as *const u8), gpuaddr);
    __kabi_asm_msm_kgsl_kgsl_iommu_169();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
rtn };
                return ((17 as i32)).wrapping_neg();
            }
        }
    }
    rb_link_node((((&raw mut (*(new)).node)) as *mut rb_node), parent, node);
    rb_insert_color((((&raw mut (*(new)).node)) as *mut rb_node), (((&raw mut (*(pagetable)).rbtree)) as *mut rb_root));
    return (0 as i32);
}

// source line 2141
unsafe extern "C" fn _get_unmapped_area_hint(mut pagetable: *mut kgsl_pagetable, mut bottom: u64, mut top: u64, mut size: u64, mut align: u64) -> u64 {
    let mut hint: u64 = 0 as u64;
    if (((!(((*(pagetable)).va_hint) != 0))) || ((!((((((((top) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32)) != 0)))) {
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    hint = (((((*(pagetable)).va_hint).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
    if ((((hint).wrapping_add(size))) > (top)) {
        return ((((12 as i32)).wrapping_neg()) as u64);
    }
    (*(pagetable)).va_hint = ((hint).wrapping_add(size));
    return hint;
}

// source line 2170
unsafe extern "C" fn _get_unmapped_area(mut pagetable: *mut kgsl_pagetable, mut bottom: u64, mut top: u64, mut size: u64, mut align: u64) -> u64 {
    let mut node: *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
    let mut start: u64 = _get_unmapped_area_hint(pagetable, bottom, top, size, align);
    if core::hint::likely((!(((((((start) as *mut core::ffi::c_void)) as u64)) >= (((((4095 as i32)).wrapping_neg()) as u64)))))) {
        return start;
    }
    node = rb_first((((((&raw mut (*(pagetable)).rbtree)) as *mut rb_root)) as *const rb_root));
    bottom = ((((bottom).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
    start = bottom;
    '__kf_loop_1: while ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut gap: u64 = 0 as u64;
        let mut entry: *mut kgsl_iommu_addr_entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
        if (((*(entry)).base) < (bottom)) {
            if (((((*(entry)).base).wrapping_add((*(entry)).size))) > (bottom)) {
                start = (((((((*(entry)).base).wrapping_add((*(entry)).size))).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
            }
            node = rb_next(((node) as *const rb_node));
            continue '__kf_loop_1;
        }
        if (((*(entry)).base) >= (top)) {
            break '__kf_loop_1;
        }
        if ((start) < ((*(entry)).base)) {
            gap = (((*(entry)).base).wrapping_sub(start));
            if ((gap) >= (size)) {
                return start;
            }
        }
        if (((((*(entry)).base).wrapping_add((*(entry)).size))) >= (top)) {
            return ((((12 as i32)).wrapping_neg()) as u64);
        }
        start = (((((((*(entry)).base).wrapping_add((*(entry)).size))).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
        node = rb_next(((node) as *const rb_node));
    }
    if ((((start).wrapping_add(size))) <= (top)) {
        return start;
    }
    return ((((12 as i32)).wrapping_neg()) as u64);
}

// source line 2230
unsafe extern "C" fn _get_unmapped_area_topdown(mut pagetable: *mut kgsl_pagetable, mut bottom: u64, mut top: u64, mut size: u64, mut align: u64) -> u64 {
    let mut node: *mut rb_node = rb_last((((((&raw mut (*(pagetable)).rbtree)) as *mut rb_root)) as *const rb_root));
    let mut end: u64 = top;
    let mut mask: u64 = (!(((align).wrapping_sub((((1 as i32)) as u64)))));
    let mut entry: *mut kgsl_iommu_addr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry);
    bottom = ((((bottom).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
    if ((size) > (((top).wrapping_sub(bottom)))) {
        return ((((12 as i32)).wrapping_neg()) as u64);
    }
    {
        node = rb_last((((((&raw mut (*(pagetable)).rbtree)) as *mut rb_root)) as *const rb_root));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rb_node = rb_prev(((node) as *const rb_node)); node = __v; __v }; }
            if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node)))) { break '__kf_loop_1; }
            entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
            if (((*(entry)).base) < (top)) {
                break '__kf_loop_1;
            }
        }
    }
    '__kf_loop_2: while ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
        let mut offset: u64 = 0 as u64;
        entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
        if (((((*(entry)).base).wrapping_add((*(entry)).size))) < (bottom)) {
            break '__kf_loop_2;
        }
        offset = (((((((*(entry)).base).wrapping_add((*(entry)).size))).wrapping_add(((align).wrapping_sub((((1 as i32)) as u64)))))) & ((!(((align).wrapping_sub((((1 as i32)) as u64)))))));
        if ((((end) > (size))) && (((offset) < (end)))) {
            let mut chunk: u64 = ((((end).wrapping_sub(size))) & (mask));
            if ((chunk) >= (offset)) {
                return chunk;
            }
        }
        if (((*(entry)).base) < (bottom)) {
            return ((((12 as i32)).wrapping_neg()) as u64);
        }
        end = (*(entry)).base;
        node = rb_prev(((node) as *const rb_node));
    }
    if ((((end) > (size))) && (((((((end).wrapping_sub(size))) & (mask))) >= (bottom)))) {
        return ((((end).wrapping_sub(size))) & (mask));
    }
    return ((((12 as i32)).wrapping_neg()) as u64);
}

// source line 2300
unsafe extern "C" fn kgsl_iommu_find_svm_region(mut pagetable: *mut kgsl_pagetable, mut start: u64, mut end: u64, mut size: u64, mut alignment: u64) -> u64 {
    let mut addr: u64 = 0 as u64;
    if ({ let mut __ret_warn_on: i32 = (((!((!(((end) <= (start))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Bad search range: 0x%llx-0x%llx\0".as_ptr()) as *const u8), start, end);
    __kabi_asm_msm_kgsl_kgsl_iommu_170();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((((22 as i32)).wrapping_neg()) as u64);
    }
    spin_lock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
    addr = _get_unmapped_area_topdown(pagetable, start, end, size, alignment);
    spin_unlock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
    return addr;
}

// source line 2317
unsafe extern "C" fn iommu_addr_in_svm_ranges(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64) -> bool {
    let mut end: u64 = ((gpuaddr).wrapping_add(size));
    if ((end) <= (gpuaddr)) {
        return ((0 as i32)) != 0;
    }
    if ((((((gpuaddr) >= ((*(pagetable)).compat_va_start))) && (((gpuaddr) < ((*(pagetable)).compat_va_end))))) && (((((end) > ((*(pagetable)).compat_va_start))) && (((end) <= ((*(pagetable)).compat_va_end)))))) {
        return ((1 as i32)) != 0;
    }
    if ((((((gpuaddr) >= ((*(pagetable)).svm_start))) && (((gpuaddr) < ((*(pagetable)).svm_end))))) && (((((end) > ((*(pagetable)).svm_start))) && (((end) <= ((*(pagetable)).svm_end)))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2339
unsafe extern "C" fn kgsl_iommu_set_svm_region(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut gpuaddr: u64, mut size: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut node: *mut rb_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node);
    let mut new: *mut kgsl_iommu_addr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    let mut entry: *mut kgsl_iommu_addr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_addr_entry);
    '__lbl_out: {
        ret = ((12 as i32)).wrapping_neg();
        if (!(iommu_addr_in_svm_ranges(pagetable, gpuaddr, size))) {
            return ((12 as i32)).wrapping_neg();
        }
        new = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(addr_entry_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(addr_entry_cache, (3264 as u32));
}
_res } }) as *mut kgsl_iommu_addr_entry);
        if (!(!(new).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(new)).base = gpuaddr;
        (*(new)).size = size;
        mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
        if ((*(memdesc)).gpuaddr) != 0 {
            mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            kmem_cache_free(addr_entry_cache, ((new) as *mut core::ffi::c_void));
            return ((16 as i32)).wrapping_neg();
        }
        spin_lock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
        node = ((*(pagetable)).rbtree).rb_node;
        '__kf_loop_1: while ((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rb_node))) {
            entry = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_iommu_addr_entry) };
            start = (*(entry)).base;
            end = (((*(entry)).base).wrapping_add((*(entry)).size));
            if ((((gpuaddr).wrapping_add(size))) <= (start)) {
                node = (*(node)).rb_left;
            } else {
                if ((end) <= (gpuaddr)) {
                    node = (*(node)).rb_right;
                } else {
                    break '__lbl_out;
                }
            }
        }
        ret = _insert_gpuaddr(pagetable, gpuaddr, size, new);
    } // label: out
    spin_unlock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
    if (ret) != 0 {
        mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
        kmem_cache_free(addr_entry_cache, ((new) as *mut core::ffi::c_void));
        return ret;
    }
    (*(memdesc)).gpuaddr = gpuaddr;
    (*(memdesc)).pagetable = pagetable;
    mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 2404
unsafe extern "C" fn get_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc, mut start: u64, mut end: u64, mut size: u64, mut align: u64) -> i32 {
    let mut addr: u64 = 0 as u64;
    let mut ret: i32 = 0 as i32;
    let mut new: *mut kgsl_iommu_addr_entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(addr_entry_cache, (3264 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(addr_entry_cache, (3264 as u32));
}
_res } }) as *mut kgsl_iommu_addr_entry);
    if (!(!(new).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    spin_lock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
    addr = _get_unmapped_area(pagetable, start, end, size, align);
    if ((addr) == (((((12 as i32)).wrapping_neg()) as u64))) {
        spin_unlock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
        kmem_cache_free(addr_entry_cache, ((new) as *mut core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(new)).base = addr;
    (*(new)).size = size;
    ret = _insert_gpuaddr(pagetable, addr, size, new);
    spin_unlock((((&raw mut (*(pagetable)).lock)) as *mut spinlock));
    if ((ret) == ((0 as i32))) {
        (*(memdesc)).gpuaddr = addr;
        (*(memdesc)).pagetable = pagetable;
    } else {
        kmem_cache_free(addr_entry_cache, ((new) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 2438
unsafe extern "C" fn kgsl_iommu_get_gpuaddr(mut pagetable: *mut kgsl_pagetable, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut start: u64 = 0 as u64;
    let mut end: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut align: u64 = 0 as u64;
    if ({ let mut __ret_warn_on: i32 = (((!((!(kgsl_memdesc_use_cpu_map(((memdesc) as *const kgsl_memdesc))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_171();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(memdesc)).flags) & ((8 as u64)))) != 0) && ((((*(pagetable)).name) != ((((1 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    size = kgsl_memdesc_footprint(((memdesc) as *const kgsl_memdesc));
    align = kgsl_get_align(memdesc);
    if ((((*(memdesc)).flags) & ((4294967296 as u64)))) != 0 {
        start = (*(pagetable)).compat_va_start;
        end = (*(pagetable)).compat_va_end;
    } else {
        start = (*(pagetable)).va_start;
        end = (*(pagetable)).va_end;
    }
    ret = get_gpuaddr(pagetable, memdesc, start, end, size, align);
    if ((ret) == (((12 as i32)).wrapping_neg())) {
        { let mut _wq: *mut workqueue_struct = (kgsl_driver).lockless_workqueue;
__flush_workqueue(_wq);
 };
        ret = get_gpuaddr(pagetable, memdesc, start, end, size, align);
    }
    return ret;
}

// source line 2473
unsafe extern "C" fn kgsl_iommu_put_gpuaddr(mut memdesc: *mut kgsl_memdesc) {
    if (((*(memdesc)).pagetable) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable))) {
        return;
    }
    spin_lock((((&raw mut (*((*(memdesc)).pagetable)).lock)) as *mut spinlock));
    _remove_gpuaddr((*(memdesc)).pagetable, (*(memdesc)).gpuaddr);
    spin_unlock((((&raw mut (*((*(memdesc)).pagetable)).lock)) as *mut spinlock));
}

// source line 2485
unsafe extern "C" fn kgsl_iommu_svm_range(mut pagetable: *mut kgsl_pagetable, mut lo: *mut u64, mut hi: *mut u64, mut memflags: u64) -> i32 {
    let mut gpu_compat: bool = ((((memflags) & ((4294967296 as u64)))) != ((0 as u64)));
    if ((lo) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        (*(lo)) = (if (((gpu_compat) as i32)) != 0 { (*(pagetable)).compat_va_start } else { (*(pagetable)).svm_start });
    }
    if ((hi) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        (*(hi)) = (if (((gpu_compat) as i32)) != 0 { (*(pagetable)).compat_va_end } else { (*(pagetable)).svm_end });
    }
    return (0 as i32);
}

// source line 2498
unsafe extern "C" fn kgsl_iommu_addr_in_range(mut pagetable: *mut kgsl_pagetable, mut gpuaddr: u64, mut size: u64) -> bool {
    let mut end: u64 = ((gpuaddr).wrapping_add(size));
    if ((((gpuaddr) == ((0 as u64)))) || (((end) < (gpuaddr)))) {
        return ((0 as i32)) != 0;
    }
    if ((((gpuaddr) >= ((*(pagetable)).va_start))) && (((end) <= ((*(pagetable)).va_end)))) {
        return ((1 as i32)) != 0;
    }
    if ((((gpuaddr) >= ((*(pagetable)).compat_va_start))) && (((end) <= ((*(pagetable)).compat_va_end)))) {
        return ((1 as i32)) != 0;
    }
    if ((((gpuaddr) >= ((*(pagetable)).svm_start))) && (((end) <= ((*(pagetable)).svm_end)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2520
unsafe extern "C" fn kgsl_iommu_setup_context(mut mmu: *mut kgsl_mmu, mut parent: *mut device_node, mut context: *mut kgsl_iommu_context, mut name: *const u8, mut handler: Option<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>) -> i32 {
    let mut node: *mut device_node = of_find_node_by_name(parent, name);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    let mut ret: i32 = 0 as i32;
    if (!(!(node).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    pdev = of_find_device_by_node(node);
    ret = of_dma_configure((((&raw mut (*(pdev)).dev)) as *mut device), node, ((1 as i32)) != 0);
    of_node_put(node);
    if (ret) != 0 {
        return ret;
    }
    (*(context)).cb_num = ((1 as i32)).wrapping_neg();
    (*(context)).name = name;
    (*(context)).kgsldev = device;
    (*(context)).pdev = pdev;
    ratelimit_default_init((((&raw mut (*(context)).ratelimit)) as *mut ratelimit_state));
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), (((((&raw mut (*(context)).adreno_smmu)) as *mut adreno_smmu_priv)) as *mut core::ffi::c_void));
    (*(context)).domain = iommu_paging_domain_alloc((((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    if IS_ERR_OR_NULL((((*(context)).domain) as *const core::ffi::c_void)) {
        ret = (((if (((__kforge_is_err((((*(context)).domain) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err((((*(context)).domain) as *const core::ffi::c_void)) } else { ((((19 as i32)).wrapping_neg()) as i64) })) as i32);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return ret;
    }
    qcom_iommu_set_fault_model((*(context)).domain, (((1 as u64)) as i32));
    _enable_gpuhtw_llc(mmu, (*(context)).domain);
    ret = iommu_attach_device((*(context)).domain, (((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    if (ret) != 0 {
        iommu_domain_free((*(context)).domain);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return ret;
    }
    iommu_set_fault_handler((*(context)).domain, handler, ((mmu) as *mut core::ffi::c_void));
    (*(context)).cb_num = qcom_iommu_get_context_bank_nr((*(context)).domain);
    if (((*(context)).cb_num) >= ((0 as i32))) {
        return (0 as i32);
    }
    { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't get the context bank for %s: %d\n\0".as_ptr()) as *const u8), (*(context)).name, (*(context)).cb_num);
 };
    iommu_detach_device((*(context)).domain, (((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    iommu_domain_free((*(context)).domain);
    (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    return (*(context)).cb_num;
}

// source line 2589
unsafe extern "C" fn iommu_probe_user_context(mut device: *mut kgsl_device, mut node: *mut device_node) -> i32 {
    let mut iommu: *mut kgsl_iommu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut mmu: *mut kgsl_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mmu);
    let mut pt: *mut kgsl_iommu_pt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu_pt);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
        ret = kgsl_iommu_setup_context(mmu, node, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), ((b"gfx3d_user\0".as_ptr()) as *const u8), Some(kgsl_iommu_default_fault_handler));
        if (ret) != 0 {
            return ret;
        }
        if (!(!(device_link_add((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (((&raw mut (*(((*(iommu)).user_context).pdev)).dev)) as *mut device), (((2 as u64)) as u32))).is_null())) {
            { {
}
_dev_err((((((&raw mut (*(((*(iommu)).user_context).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to create device link to gpu device\n\0".as_ptr()) as *const u8));
 };
        }
        ret = kgsl_iommu_setup_context(mmu, node, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context), ((b"gfx3d_lpac\0".as_ptr()) as *const u8), Some(kgsl_iommu_lpac_fault_handler));
        if ((((ret) < ((0 as i32)))) && (((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0)) {
            break '__lbl_err;
        }
        (*(mmu)).defaultpagetable = kgsl_iommu_default_pagetable(mmu);
        if __kforge_is_err((((*(mmu)).defaultpagetable) as *const core::ffi::c_void)) {
            ret = ((__kforge_ptr_err((((*(mmu)).defaultpagetable) as *const core::ffi::c_void))) as i32);
            break '__lbl_err;
        }
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        pt = to_iommu_pt((*(mmu)).defaultpagetable);
        kgsl_iommu_set_ttbr0((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context), mmu, (((((&raw mut ((*(pt)).info).cfg)) as *mut io_pgtable_cfg)) as *const io_pgtable_cfg));
        ret = kgsl_set_smmu_aperture(device, (((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
        if (ret) != 0 {
            break '__lbl_err;
        }
        kgsl_iommu_set_ttbr0((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context), mmu, (((((&raw mut ((*(pt)).info).cfg)) as *mut io_pgtable_cfg)) as *const io_pgtable_cfg));
        ret = kgsl_set_smmu_lpac_aperture(device, (((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
        if ((ret) < ((0 as i32))) {
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    kgsl_mmu_putpagetable((*(mmu)).defaultpagetable);
    (*(mmu)).defaultpagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    kgsl_iommu_detach_context((((&raw mut (*(iommu)).lpac_context)) as *mut kgsl_iommu_context));
    kgsl_iommu_detach_context((((&raw mut (*(iommu)).user_context)) as *mut kgsl_iommu_context));
    return ret;
    0 as i32
}

// source line 2665
unsafe extern "C" fn iommu_probe_secure_context(mut device: *mut kgsl_device, mut parent: *mut device_node) -> i32 {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ret: i32 = 0 as i32;
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    let mut context: *mut kgsl_iommu_context = (((&raw mut (*(iommu)).secure_context)) as *mut kgsl_iommu_context);
    let mut secure_vmid: i32 = (10 as i32);
    if (!((*(mmu)).secured)) {
        return ((1 as i32)).wrapping_neg();
    }
    node = of_find_node_by_name(parent, ((b"gfx3d_secure\0".as_ptr()) as *const u8));
    if (!(!(node).is_null())) {
        return ((2 as i32)).wrapping_neg();
    }
    pdev = of_find_device_by_node(node);
    ret = of_dma_configure((((&raw mut (*(pdev)).dev)) as *mut device), node, ((1 as i32)) != 0);
    of_node_put(node);
    if (ret) != 0 {
        return ret;
    }
    (*(context)).cb_num = ((1 as i32)).wrapping_neg();
    (*(context)).name = ((b"gfx3d_secure\0".as_ptr()) as *const u8);
    (*(context)).kgsldev = device;
    (*(context)).pdev = pdev;
    ratelimit_default_init((((&raw mut (*(context)).ratelimit)) as *mut ratelimit_state));
    (*(context)).domain = iommu_paging_domain_alloc((((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    if IS_ERR_OR_NULL((((*(context)).domain) as *const core::ffi::c_void)) {
        ret = (((if (((__kforge_is_err((((*(context)).domain) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err((((*(context)).domain) as *const core::ffi::c_void)) } else { ((((19 as i32)).wrapping_neg()) as i64) })) as i32);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return ret;
    }
    ret = qcom_iommu_set_secure_vmid((*(context)).domain, secure_vmid);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Unable to set the secure VMID: %d\n\0".as_ptr()) as *const u8), ret);
 };
        iommu_domain_free((*(context)).domain);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return ret;
    }
    _enable_gpuhtw_llc(mmu, (*(context)).domain);
    ret = iommu_attach_device((*(context)).domain, (((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
    if (ret) != 0 {
        iommu_domain_free((*(context)).domain);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return ret;
    }
    iommu_set_fault_handler((*(context)).domain, Some(kgsl_iommu_secure_fault_handler), ((mmu) as *mut core::ffi::c_void));
    (*(context)).cb_num = qcom_iommu_get_context_bank_nr((*(context)).domain);
    if (((*(context)).cb_num) < ((0 as i32))) {
        iommu_detach_device((*(context)).domain, (((&raw mut (*((*(context)).pdev)).dev)) as *mut device));
        iommu_domain_free((*(context)).domain);
        (*(context)).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        return (*(context)).cb_num;
    }
    (*(mmu)).securepagetable = kgsl_iommu_secure_pagetable(mmu);
    if __kforge_is_err((((*(mmu)).securepagetable) as *const core::ffi::c_void)) {
        (*(mmu)).secured = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 2762
unsafe extern "C" fn kgsl_iommu_check_config(mut mmu: *mut kgsl_mmu, mut parent: *mut device_node) {
    let mut node: *mut device_node = of_find_node_by_name(parent, ((b"gfx3d_user\0".as_ptr()) as *const u8));
    let mut phandle: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    if (!(!(node).is_null())) {
        return;
    }
    phandle = of_parse_phandle(((node) as *const device_node), ((b"iommus\0".as_ptr()) as *const u8), (0 as i32));
    if !(phandle).is_null() {
        if (of_device_is_compatible(((phandle) as *const device_node), ((b"qcom,qsmmu-v500\0".as_ptr()) as *const u8))) != 0 {
            (*(mmu)).subtype = (((1 as i32)) as u32);
        }
        if (of_device_is_compatible(((phandle) as *const device_node), ((b"qcom,adreno-smmu\0".as_ptr()) as *const u8))) != 0 {
            set_bit((((6 as i32)) as i64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *mut u64));
        }
        of_node_put(phandle);
    }
    of_node_put(node);
}

// source line 2785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_iommu_bind(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut val: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut iommu: *mut kgsl_iommu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_iommu);
    let mut mmu: *mut kgsl_mmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mmu);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    let mut c: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut cx_regulator: *mut regulator = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulator);
    let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
        mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
        node = ((*(pdev)).dev).of_node;
        if (!(!(addr_entry_cache).is_null())) {
            addr_entry_cache = __kmem_cache_create_args(((b"kgsl_iommu_addr_entry\0".as_ptr()) as *const u8), (((40u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
            if (!(!(addr_entry_cache).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
        }
        ret = of_property_read_u32_array(((node) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32), (((2 as i32)) as u64));
        if (ret) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"%pOF: Unable to read KGSL IOMMU register range\n\0".as_ptr()) as *const u8), node);
 };
            break '__lbl_err;
        }
        (*(iommu)).regbase = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (((*((((&raw mut (val))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64), (((*((((&raw mut (val))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64));
        if (!(!((*(iommu)).regbase).is_null())) {
            { {
}
_dev_err((((((&raw mut (*((*(device)).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't map IOMMU registers\n\0".as_ptr()) as *const u8));
 };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(iommu)).pdev = pdev;
        (*(iommu)).num_clks = (0 as i32);
        (*(iommu)).clks = ((devm_kcalloc((((&raw mut (*(pdev)).dev)) as *mut device), (13 as u64), (16u64), (3264 as u32))) as *mut clk_bulk_data);
        if (!(!((*(iommu)).clks).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((13 as u64)))) { break '__kf_loop_1; }
                c = devm_clk_get((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*((((&raw mut (kgsl_iommu_clocks))) as *const *const u8)).wrapping_offset((i) as isize)));
                if __kforge_is_err(((c) as *const core::ffi::c_void)) {
                    continue '__kf_loop_1;
                }
                ((*((*(iommu)).clks).wrapping_offset(((*(iommu)).num_clks) as isize))).id = (*((((&raw mut (kgsl_iommu_clocks))) as *const *const u8)).wrapping_offset((i) as isize));
                ((*((*(iommu)).clks).wrapping_offset(({ let __lp = ((&raw mut (*(iommu)).num_clks)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize))).clk = c;
            }
        }
        if of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"power-domains\0".as_ptr()) as *const u8)) {
            pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
        } else {
            cx_regulator = devm_regulator_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"vddcx\0".as_ptr()) as *const u8));
            if (!(__kforge_is_err(((cx_regulator) as *const core::ffi::c_void)))) {
                (*(iommu)).cx_regulator = cx_regulator;
            }
        }
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *mut u64));
        (*(mmu)).r#type = (0 as u32);
        (*(mmu)).mmu_ops = (((&raw const (kgsl_iommu_ops))) as *const kgsl_mmu_ops);
        kgsl_iommu_check_config(mmu, node);
        ret = iommu_probe_user_context(device, node);
        if (ret) != 0 {
            break '__lbl_err;
        }
        iommu_probe_secure_context(device, node);
        {
            md = { {
}
((((((((*((((&raw mut (*(device)).globals)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(md)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; md = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(md)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).globals)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (((((*(md)).memdesc).flags) & ((8 as u64)))) != 0 {
                    if IS_ERR_OR_NULL((((*(mmu)).securepagetable) as *const core::ffi::c_void)) {
                        continue '__kf_loop_2;
                    }
                    kgsl_iommu_secure_map((*(mmu)).securepagetable, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc));
                } else {
                    kgsl_iommu_default_map((*(mmu)).defaultpagetable, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc));
                }
            }
        }
        (*(device)).qtimer_desc = kgsl_allocate_global_fixed(device, ((b"qcom,gpu-timer\0".as_ptr()) as *const u8), ((b"gpu-qtimer\0".as_ptr()) as *const u8));
        if (((((*(mmu)).subtype) == ((((1 as i32)) as u32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(mmu)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            kgsl_vbo_zero_page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
    {
    }
} else {
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
}
_res } };
        }
        if (!(!(kgsl_vbo_zero_page).is_null())) {
            clear_bit((((7 as i32)) as i64), (((((&raw mut (*(mmu)).features)) as *mut u64)) as *mut u64));
        }
        {
            (*((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
        }
        return (0 as i32);
    } // label: err
    if pm_runtime_enabled((((&raw mut (*(pdev)).dev)) as *mut device)) {
        pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    }
    kmem_cache_destroy(addr_entry_cache);
    addr_entry_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    return ret;
    0 as i32
}

// source line 2932
unsafe extern "C" fn pagefaults_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut i: i32 = 0 as i32;
    let mut num_chars: u64 = (0 as u64);
    { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b"%10s\0".as_ptr()) as *const u8), ((b"Total\0".as_ptr()) as *mut u8))) as u64)); num_chars = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b"|%10s\0".as_ptr()) as *const u8), (*((((&raw mut (pf_types))) as *mut *const u8)).wrapping_offset((i) as isize)))) as u64)); num_chars = __nv; __nv };
        }
    }
    (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    _raw_read_lock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
    { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b"%10u\0".as_ptr()) as *const u8), (((*((((&raw mut (*(iommu)).pf_type_counts)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((&raw mut (*(iommu)).pf_type_counts)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)))))) as u64)); num_chars = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_2; }
            { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b" %10u\0".as_ptr()) as *const u8), (*((((&raw mut (*(iommu)).pf_type_counts)) as *mut u32)).wrapping_offset((i) as isize)))) as u64)); num_chars = __nv; __nv };
            if ((num_chars) >= ((4094 as u64))) {
                break '__kf_loop_2;
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
    (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    return ((num_chars) as i64);
}

// source line 2975
unsafe extern "C" fn pagefault_procs_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut iommu: *mut kgsl_iommu = (((&raw mut ((*(device)).mmu).iommu)) as *mut kgsl_iommu);
    let mut num_chars: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b"%16s|%10s\0".as_ptr()) as *const u8), ((b"Process\0".as_ptr()) as *mut u8), ((b"Total\0".as_ptr()) as *mut u8))) as u64)); num_chars = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((2 as i32)) as u64))), ((b"|%10s\0".as_ptr()) as *const u8), (*((((&raw mut (pf_types))) as *mut *const u8)).wrapping_offset((i) as isize)))) as u64)); num_chars = __nv; __nv };
        }
    }
    (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
    _raw_read_lock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((10 as u64)))) { break '__kf_loop_2; }
            let mut proc: *mut kgsl_iommu_pf_proc = (((((((&raw mut (*(iommu)).pf_procs)) as *mut kgsl_iommu_pf_proc)).wrapping_offset((i) as isize))) as *mut kgsl_iommu_pf_proc);
            let mut j: i32 = 0 as i32;
            if (!(((*(proc)).pf_count) != 0)) {
                break '__kf_loop_2;
            }
            { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((1 as i32)) as u64))), ((b"%16s %10u\0".as_ptr()) as *const u8), (((&raw mut (*(proc)).comm)) as *mut u8), (*(proc)).pf_count)) as u64)); num_chars = __nv; __nv };
            {
                j = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u64)) < ((6 as u64)))) { break '__kf_loop_3; }
                    { let __old = num_chars; let __nv = __old.wrapping_add(((scnprintf((buf).wrapping_offset((num_chars) as isize), (((((4096 as u64)).wrapping_sub(num_chars))).wrapping_sub((((1 as i32)) as u64))), ((b" %10u\0".as_ptr()) as *const u8), (*((((&raw mut (*(proc)).pf_type_counts)) as *mut u32)).wrapping_offset((j) as isize)))) as u64)); num_chars = __nv; __nv };
                }
            }
            if ((num_chars) < ((4095 as u64))) {
                (*(buf).wrapping_offset(({ let __old = num_chars; let __nv = (__old).wrapping_add(1); num_chars = __nv; __old }) as isize)) = (((10 as i32)) as u8);
            }
            if ((num_chars) >= ((4095 as u64))) {
                break '__kf_loop_2;
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(iommu)).pf_stats_lock)) as *mut rwlock));
    return ((num_chars) as i64);
}

// source line 3033
unsafe extern "C" fn kgsl_iommu_sysfs_init(mut mmu: *mut kgsl_mmu) {
    let mut device: *mut kgsl_device = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_files((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((((&raw mut (iommu_sysfs_attr_list))) as *mut *const attribute)) as *const *const attribute))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_iommu_172();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

