// ===========================================================================
// LAYER 1: Module Core Logic — msm_smmu
// Source: qcom/opensource/display-drivers/msm/msm_smmu.c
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
    pub static mut smmu_list_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut sde_smmu_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (sde_smmu_list))) as *mut list_head);
__init.prev = (((&raw mut (sde_smmu_list))) as *mut list_head);
__init } };
    pub static funcs: msm_mmu_funcs = unsafe { { let mut __init: msm_mmu_funcs = core::mem::zeroed();
__init.attach = Some(msm_smmu_attach);
__init.detach = Some(msm_smmu_detach);
__init.map = Some(msm_smmu_map);
__init.unmap = Some(msm_smmu_unmap);
__init.map_dma_buf = Some(msm_smmu_map_dma_buf);
__init.unmap_dma_buf = Some(msm_smmu_unmap_dma_buf);
__init.destroy = Some(msm_smmu_destroy);
__init.is_domain_secure = Some(msm_smmu_is_domain_secure);
__init.enable_smmu_translations = Some(msm_enable_smmu_translations);
__init.one_to_one_map = Some(msm_smmu_one_to_one_map);
__init.one_to_one_unmap = Some(msm_smmu_one_to_one_unmap);
__init.get_dev = Some(msm_smmu_get_dev);
__init } };
    pub static mut msm_smmu_domains: [msm_smmu_domain; 4] = unsafe { { let mut __init: [msm_smmu_domain; 4] = core::mem::zeroed();
__init[0].label = ((b"mdp_ns\0".as_ptr()) as *const u8);
__init[0].secure = ((0 as i32)) != 0;
__init[2].label = ((b"mdp_s\0".as_ptr()) as *const u8);
__init[2].secure = ((1 as i32)) != 0;
__init[1].label = ((b"rot_ns\0".as_ptr()) as *const u8);
__init[1].secure = ((0 as i32)) != 0;
__init[3].label = ((b"rot_s\0".as_ptr()) as *const u8);
__init[3].secure = ((1 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static msm_smmu_dt_match: [of_device_id; 5] = unsafe { { let mut __init: [of_device_id; 5] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 109u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 117u8;
__init[0].compatible[9] = 95u8;
__init[0].compatible[10] = 115u8;
__init[0].compatible[11] = 100u8;
__init[0].compatible[12] = 101u8;
__init[0].compatible[13] = 95u8;
__init[0].compatible[14] = 117u8;
__init[0].compatible[15] = 110u8;
__init[0].compatible[16] = 115u8;
__init[0].compatible[17] = 101u8;
__init[0].compatible[18] = 99u8;
__init[0].data = (((((((((&raw mut (msm_smmu_domains))) as *mut msm_smmu_domain)).wrapping_offset(((0 as i32)) as isize))) as *mut msm_smmu_domain)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 115u8;
__init[1].compatible[6] = 109u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 117u8;
__init[1].compatible[9] = 95u8;
__init[1].compatible[10] = 115u8;
__init[1].compatible[11] = 100u8;
__init[1].compatible[12] = 101u8;
__init[1].compatible[13] = 95u8;
__init[1].compatible[14] = 115u8;
__init[1].compatible[15] = 101u8;
__init[1].compatible[16] = 99u8;
__init[1].data = (((((((((&raw mut (msm_smmu_domains))) as *mut msm_smmu_domain)).wrapping_offset(((2 as i32)) as isize))) as *mut msm_smmu_domain)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 115u8;
__init[2].compatible[6] = 109u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 117u8;
__init[2].compatible[9] = 95u8;
__init[2].compatible[10] = 115u8;
__init[2].compatible[11] = 100u8;
__init[2].compatible[12] = 101u8;
__init[2].compatible[13] = 95u8;
__init[2].compatible[14] = 110u8;
__init[2].compatible[15] = 114u8;
__init[2].compatible[16] = 116u8;
__init[2].compatible[17] = 95u8;
__init[2].compatible[18] = 117u8;
__init[2].compatible[19] = 110u8;
__init[2].compatible[20] = 115u8;
__init[2].compatible[21] = 101u8;
__init[2].compatible[22] = 99u8;
__init[2].data = (((((((((&raw mut (msm_smmu_domains))) as *mut msm_smmu_domain)).wrapping_offset(((1 as i32)) as isize))) as *mut msm_smmu_domain)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 115u8;
__init[3].compatible[6] = 109u8;
__init[3].compatible[7] = 109u8;
__init[3].compatible[8] = 117u8;
__init[3].compatible[9] = 95u8;
__init[3].compatible[10] = 115u8;
__init[3].compatible[11] = 100u8;
__init[3].compatible[12] = 101u8;
__init[3].compatible[13] = 95u8;
__init[3].compatible[14] = 110u8;
__init[3].compatible[15] = 114u8;
__init[3].compatible[16] = 116u8;
__init[3].compatible[17] = 95u8;
__init[3].compatible[18] = 115u8;
__init[3].compatible[19] = 101u8;
__init[3].compatible[20] = 99u8;
__init[3].data = (((((((((&raw mut (msm_smmu_domains))) as *mut msm_smmu_domain)).wrapping_offset(((3 as i32)) as isize))) as *mut msm_smmu_domain)) as *const core::ffi::c_void);
__init } };
    pub static msm_smmu_comp_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(msm_smmu_bind);
__init.unbind = Some(msm_smmu_unbind);
__init } };
    pub static mut msm_smmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(msm_smmu_probe);
__init.remove = Some(msm_smmu_remove);
__init.driver.name = ((b"msmdrm_smmu\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (msm_smmu_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::smmu_list_lock;
use __globals::sde_smmu_list;
use __globals::funcs;
use __globals::msm_smmu_domains;
use __globals::msm_smmu_dt_match;
use __globals::msm_smmu_comp_ops;
use __globals::msm_smmu_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_msm_drm__of__msm_smmu_dt_match\n.set __mod_device_table__kmod_msm_drm__of__msm_smmu_dt_match, msm_smmu_dt_match\n.type __mod_device_table__kmod_msm_drm__of__msm_smmu_dt_match, %object\n.size __mod_device_table__kmod_msm_drm__of__msm_smmu_dt_match, 1000");

// source line 66
unsafe extern "C" fn msm_smmu_attach(mut mmu: *mut msm_mmu, mut names: *const *const u8, mut cnt: i32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut rc: i32 = (0 as i32);
    if (!(!(client).is_null())) {
        { {
}
_printk(((b"\x013undefined smmu client\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(client)).domain_attached {
        return (0 as i32);
    }
    if !((*(client)).dma_ops).is_null() {
        set_dma_ops((*(client)).dev, (*(client)).dma_ops);
        (*(client)).dma_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops);
        {  };
    }
    rc = qcom_iommu_sid_switch((*(client)).dev, (0 as u32));
    if (rc) != 0 {
        { {
}
_dev_err((((*(client)).dev) as *const device), ((b"[%s:%d] iommu sid switch failed (%d)\n\0".as_ptr()) as *const u8), ((b"msm_smmu_attach\0".as_ptr()) as *const u8), (90 as i32), rc);
 };
        return rc;
    }
    (*(client)).domain_attached = ((1 as i32)) != 0;
    {  };
    return (0 as i32);
}

// source line 101
unsafe extern "C" fn msm_smmu_detach(mut mmu: *mut msm_mmu, mut names: *const *const u8, mut cnt: i32) {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut rc: i32 = 0 as i32;
    if (!(!(client).is_null())) {
        { {
}
_printk(((b"\x013undefined smmu client\n\0".as_ptr()) as *const u8)) };
        return;
    }
    if (!((*(client)).domain_attached)) {
        return;
    }
    pm_runtime_get_sync((*(mmu)).dev);
    msm_dma_unmap_all_for_dev((*(client)).dev);
    rc = qcom_iommu_sid_switch((*(client)).dev, (((1 as i32)) as u32));
    if (rc) != 0 {
        __drm_err(((b"iommu sid switch failed (%d)\n\0".as_ptr()) as *const u8), rc);
    }
    (*(client)).dma_ops = get_dma_ops((*(client)).dev);
    if !((*(client)).dma_ops).is_null() {
        set_dma_ops((*(client)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *const dma_map_ops));
        {  };
    }
    pm_runtime_put_sync((*(mmu)).dev);
    (*(client)).domain_attached = ((0 as i32)) != 0;
    {  };
}

// source line 135
unsafe extern "C" fn msm_enable_smmu_translations(mut mmu: *mut msm_mmu) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut ret: i32 = (0 as i32);
    if (((!(!(client).is_null()))) || ((!(!((*(client)).domain).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = qcom_iommu_enable_s1_translation((*(client)).domain);
    if (ret) != 0 {
        __drm_err(((b"enable iommu s1 translations failed:%d\n\0".as_ptr()) as *const u8), ret);
    }
    return ret;
}

// source line 169
unsafe extern "C" fn msm_smmu_one_to_one_unmap(mut mmu: *mut msm_mmu, mut dest_address: u32, mut size: u32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut ret: i32 = (0 as i32);
    if (((!(!(client).is_null()))) || ((!(!((*(client)).domain).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = ((iommu_unmap((*(client)).domain, ((dest_address) as u64), ((size) as u64))) as i32);
    if ((((ret) as u32)) != (size)) {
        { {
}
_printk(((b"\x013smmu unmap failed\n\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 186
unsafe extern "C" fn msm_smmu_one_to_one_map(mut mmu: *mut msm_mmu, mut iova: u32, mut dest_address: u32, mut size: u32, mut prot: i32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut ret: i32 = (0 as i32);
    if (((!(!(client).is_null()))) || ((!(!((*(client)).domain).is_null())))) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = iommu_map((*(client)).domain, ((iova) as u64), ((dest_address) as u64), ((size) as u64), prot, (2080 as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013smmu map failed\n\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 210
unsafe extern "C" fn msm_smmu_map(mut mmu: *mut msm_mmu, mut iova: u64, mut sgt: *mut sg_table, mut len: u32, mut prot: i32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut ret: u64 = (0 as u64);
    if ((!(sgt).is_null()) && (!((*(sgt)).sgl).is_null())) {
        ret = ((iommu_map_sg((*(client)).domain, iova, (*(sgt)).sgl, (*(sgt)).orig_nents, prot, (2080 as u32))) as u64);
        { let mut __ret_warn_on: i32 = (((!((!(((((ret) as i32)) < ((0 as i32)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c1_msm_smmu_26();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%pad/0x%x/0x%x/\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(sgt)).sgl)).dma_address)) as *mut u64), (*((*(sgt)).sgl)).dma_length, prot);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_smmu_map\0".as_ptr()) as *const u8), (230 as i32), ((-1i128) as i32), (*((*(sgt)).sgl)).dma_address, (*((*(sgt)).sgl)).dma_length, prot, (3235823343 as u32));
    }
    return (if ((ret) == (((len) as u64))) { (0 as i32) } else { ((22 as i32)).wrapping_neg() });
}

// source line 235
unsafe extern "C" fn msm_smmu_unmap(mut mmu: *mut msm_mmu, mut iova: u64, mut sgt: *mut sg_table, mut len: u32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    pm_runtime_get_sync((*(mmu)).dev);
    iommu_unmap((*(client)).domain, iova, ((len) as u64));
    pm_runtime_put_sync((*(mmu)).dev);
    return (0 as i32);
}

// source line 248
unsafe extern "C" fn msm_smmu_destroy(mut mmu: *mut msm_mmu) {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut pdev: *mut platform_device = { {
}
((((((((*(smmu)).client_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut domain: *mut iommu_domain = iommu_get_domain_for_dev((*(smmu)).client_dev);
    if !(domain).is_null() {
        iommu_set_fault_handler(domain, (Option::<unsafe extern "C" fn(*mut iommu_domain, *mut device, u64, i32, *mut core::ffi::c_void) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if !((*(smmu)).client_dev).is_null() {
        platform_device_unregister(pdev);
    }
    kfree(((smmu) as *const core::ffi::c_void));
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_smmu_get_dev(mut mmu: *mut msm_mmu) -> *mut device {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    return (*(smmu)).client_dev;
}

// source line 269
unsafe extern "C" fn msm_smmu_map_dma_buf(mut mmu: *mut msm_mmu, mut sgt: *mut sg_table, mut dir: i32, mut flags: u32) -> i32 {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    let mut attrs: u64 = (0 as u64);
    let mut ret: i32 = 0 as i32;
    if (((!(!(sgt).is_null()))) || ((!(!(client).is_null())))) {
        __drm_err(((b"sg table is invalid\n\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (!((((flags) & ((((1073741824 as i32)) as u32)))) != 0)) {
        ret = ((dma_map_sg_attrs((*(client)).dev, (*(sgt)).sgl, (((*(sgt)).nents) as i32), ((dir) as u32), attrs)) as i32);
        if (!((ret) != 0)) {
            __drm_err(((b"dma map sg failed\n\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
    }
    if ((!(sgt).is_null()) && (!((*(sgt)).sgl).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%pad/0x%x/0x%x/0x%lx\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(sgt)).sgl)).dma_address)) as *mut u64), (*((*(sgt)).sgl)).dma_length, dir, attrs);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_smmu_map_dma_buf\0".as_ptr()) as *const u8), (300 as i32), ((-1i128) as i32), (*((*(sgt)).sgl)).dma_address, (*((*(sgt)).sgl)).dma_length, dir, attrs, (((*(client)).secure) as i32), flags, (3235823343 as u32));
    }
    return (0 as i32);
}

// source line 307
unsafe extern "C" fn msm_smmu_unmap_dma_buf(mut mmu: *mut msm_mmu, mut sgt: *mut sg_table, mut dir: i32, mut flags: u32) {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    if (((!(!(sgt).is_null()))) || ((!(!(client).is_null())))) {
        __drm_err(((b"sg table is invalid\n\0".as_ptr()) as *const u8));
        return;
    }
    if !((*(sgt)).sgl).is_null() {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%pad/0x%x/0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*((*(sgt)).sgl)).dma_address)) as *mut u64), (*((*(sgt)).sgl)).dma_length, dir);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_smmu_unmap_dma_buf\0".as_ptr()) as *const u8), (323 as i32), ((-1i128) as i32), (*((*(sgt)).sgl)).dma_address, (*((*(sgt)).sgl)).dma_length, dir, (((*(client)).secure) as i32), flags, (3235823343 as u32));
    }
    if (!((((flags) & ((((1073741824 as i32)) as u32)))) != 0)) {
        dma_unmap_sg_attrs((*(client)).dev, (*(sgt)).sgl, (((*(sgt)).nents) as i32), ((dir) as u32), (0 as u64));
    }
}

// source line 330
unsafe extern "C" fn msm_smmu_is_domain_secure(mut mmu: *mut msm_mmu) -> bool {
    let mut smmu: *mut msm_smmu = { {
}
(((((((mmu) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu) };
    let mut client: *mut msm_smmu_client = (*(smmu)).client;
    return (*(client)).secure;
}

// source line 389
unsafe extern "C" fn msm_smmu_get_smmu(mut dev: *mut device, mut compat: *const u8) -> *mut msm_smmu_client {
    let mut curr: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(compat).is_null())) {
        { {
}
_printk(((b"\x013invalid param\n\0".as_ptr()) as *const u8)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_smmu_client);
    }
    mutex_lock((((&raw mut (smmu_list_lock))) as *mut mutex));
    {
        curr = { {
}
((((((((*((((&raw mut (sde_smmu_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_smmu_client = { {
}
(((((((((*(curr)).smmu_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu_client) }; curr = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).smmu_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_smmu_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((strcasecmp(compat, (*(curr)).compat)) == ((0 as i32)))) && ((((*(curr)).host_dev) == (dev)))) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found msm_smmu_client for %s\n\0".as_ptr()) as *const u8), compat);
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (smmu_list_lock))) as *mut mutex));
    if (!(found)) {
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_smmu_client);
    }
    return curr;
}

// source line 416
unsafe extern "C" fn msm_smmu_device_add(mut dev: *mut device, mut domain: u32, mut smmu: *mut msm_smmu) -> *mut device {
    let mut i: i32 = 0 as i32;
    let mut compat: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw const (msm_smmu_dt_match))) as *const of_device_id)).wrapping_offset((i) as isize))).data) == ((((((((((&raw mut (msm_smmu_domains))) as *mut msm_smmu_domain)).wrapping_offset((domain) as isize))) as *mut msm_smmu_domain)) as *const core::ffi::c_void))) {
                compat = (((&raw const ((*((((&raw const (msm_smmu_dt_match))) as *const of_device_id)).wrapping_offset((i) as isize))).compatible)) as *const u8);
                break '__kf_loop_1;
            }
        }
    }
    if (!(!(compat).is_null())) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unable to find matching domain for %d\n\0".as_ptr()) as *const u8), domain);
        return ((__kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64)) as *mut device);
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"found domain %d compat: %s\n\0".as_ptr()) as *const u8), domain, compat);
    (*(smmu)).client = msm_smmu_get_smmu(dev, compat);
    if IS_ERR_OR_NULL((((*(smmu)).client) as *const core::ffi::c_void)) {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"unable to find domain %d compat: %s\n\0".as_ptr()) as *const u8), domain, compat);
        return ((__kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64)) as *mut device);
    }
    return (*((*(smmu)).client)).dev;
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_smmu_new(mut dev: *mut device, mut domain: u32) -> *mut msm_mmu {
    let mut smmu: *mut msm_smmu = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu);
    let mut client_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    smmu = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_smmu);
    if (!(!(smmu).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut msm_mmu);
    }
    client_dev = msm_smmu_device_add(dev, domain, smmu);
    if IS_ERR_OR_NULL(((client_dev) as *const core::ffi::c_void)) {
        kfree(((smmu) as *const core::ffi::c_void));
        return (({ let __kf_elvis = ((client_dev) as *mut core::ffi::c_void); if !(__kf_elvis).is_null() { __kf_elvis } else { __kforge_err_ptr((((((19 as i32)).wrapping_neg()) as i64)) as i64) } }) as *mut msm_mmu);
    }
    (*(smmu)).client_dev = client_dev;
    msm_mmu_init((((&raw mut (*(smmu)).base)) as *mut msm_mmu), dev, (((&raw const (funcs))) as *const msm_mmu_funcs));
    return (((&raw mut (*(smmu)).base)) as *mut msm_mmu);
}

// source line 468
unsafe extern "C" fn msm_smmu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut iova: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut client: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (!(!(token).is_null())) {
        __drm_err(((b"Error: token is NULL\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    client = ((token) as *mut msm_smmu_client);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_smmu_fault_handler\0".as_ptr()) as *const u8), (483 as i32), ((-1i128) as i32), iova, flags, (3235823343 as u32));
    __drm_err(((b"trigger dump, iova=0x%08lx, flags=0x%x\n\0".as_ptr()) as *const u8), iova, flags);
    __drm_err(((b"SMMU device:%s\0".as_ptr()) as *const u8), (if !((*(client)).dev).is_null() { ((*((*(client)).dev)).kobj).name } else { ((b"\0".as_ptr()) as *const u8) }));
    return rc;
}

// source line 501
unsafe extern "C" fn msm_smmu_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut client: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    if (((!(!(dev).is_null()))) || ((!(!(master).is_null())))) {
        __drm_err(((b"invalid param(s), dev %pK, master %pK\n\0".as_ptr()) as *const u8), dev, master);
        return ((22 as i32)).wrapping_neg();
    }
    pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    client = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_smmu_client);
    if (!(!(client).is_null())) {
        __drm_err(((b"invalid client\n\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(client)).host_dev = master;
    return (0 as i32);
}

// source line 530
unsafe extern "C" fn msm_smmu_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
}

// source line 549
unsafe extern "C" fn msm_smmu_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut client: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    let mut domain: *const msm_smmu_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_smmu_domain);
    let mut ret: i32 = 0 as i32;
    r#match = of_match_device((((&raw const (msm_smmu_dt_match))) as *const of_device_id), (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
    if (((!(!(r#match).is_null()))) || ((!(!((*(r#match)).data).is_null())))) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] probe failed as match data is invalid\n\0".as_ptr()) as *const u8), ((b"msm_smmu_probe\0".as_ptr()) as *const u8), (558 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    domain = (((*(r#match)).data) as *const msm_smmu_domain);
    if (!(!(domain).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] no matching device found\n\0".as_ptr()) as *const u8), ((b"msm_smmu_probe\0".as_ptr()) as *const u8), (564 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[drm] probing device %s\n\0".as_ptr()) as *const u8), (((&raw const (*(r#match)).compatible)) as *const u8)) };
    client = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (64u64), (3264 as u32))) as *mut msm_smmu_client);
    if (!(!(client).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(client)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(client)).domain = iommu_get_domain_for_dev((*(client)).dev);
    if (!(!((*(client)).domain).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"[%s:%d] iommu get domain for dev failed\n\0".as_ptr()) as *const u8), ((b"msm_smmu_probe\0".as_ptr()) as *const u8), (577 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(client)).compat = (((&raw const (*(r#match)).compatible)) as *const u8);
    (*(client)).secure = (*(domain)).secure;
    (*(client)).domain_attached = ((1 as i32)) != 0;
    if (!(!((*((*(client)).dev)).dma_parms).is_null())) {
        (*((*(client)).dev)).dma_parms = ((devm_kzalloc((*(client)).dev, (16u64), (3264 as u32))) as *mut device_dma_parameters);
    }
    dma_set_max_seg_size((*(client)).dev, (((4294967295 as u64)) as u32));
    dma_set_seg_boundary((*(client)).dev, (18446744073709551615 as u64));
    if ((!((*(client)).domain).is_null()) && ((((*((*(client)).domain)).cookie_type) == ((0 as u32))))) {
        iommu_set_fault_handler((*(client)).domain, Some(msm_smmu_fault_handler), ((client) as *mut core::ffi::c_void));
    }
    { {
}
_printk(((b"\x016[drm] Created domain %s, secure=%d\n\0".as_ptr()) as *const u8), (*(domain)).label, (((*(domain)).secure) as i32)) };
    platform_set_drvdata(pdev, ((client) as *mut core::ffi::c_void));
    mutex_lock((((&raw mut (smmu_list_lock))) as *mut mutex));
    list_add((((&raw mut (*(client)).smmu_list)) as *mut list_head), (((&raw mut (sde_smmu_list))) as *mut list_head));
    mutex_unlock((((&raw mut (smmu_list_lock))) as *mut mutex));
    ret = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (msm_smmu_comp_ops))) as *const component_ops));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013component add failed\n\0".as_ptr()) as *const u8)) };
        mutex_lock((((&raw mut (smmu_list_lock))) as *mut mutex));
        list_del((((&raw mut (*(client)).smmu_list)) as *mut list_head));
        mutex_unlock((((&raw mut (smmu_list_lock))) as *mut mutex));
        return ret;
    }
    return (0 as i32);
}

// source line 615
unsafe extern "C" fn msm_smmu_remove(mut pdev: *mut platform_device) {
    let mut client: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    let mut curr: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    let mut next: *mut msm_smmu_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_smmu_client);
    client = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut msm_smmu_client);
    (*(client)).domain_attached = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (smmu_list_lock))) as *mut mutex));
    {
        { { let __v: *mut msm_smmu_client = { {
}
((((((((*((((&raw mut (sde_smmu_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu_client) }; curr = __v; __v }; { let __v: *mut msm_smmu_client = { {
}
(((((((((*(curr)).smmu_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu_client) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_smmu_client = next; curr = __v; __v }; { let __v: *mut msm_smmu_client = { {
}
(((((((((*(next)).smmu_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_smmu_client) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(curr)).smmu_list)) as *mut list_head)) as *const list_head), (((((&raw mut (sde_smmu_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((curr) == (client)) {
                list_del((((&raw mut (*(client)).smmu_list)) as *mut list_head));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (smmu_list_lock))) as *mut mutex));
}

// source line 644
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn msm_smmu_driver_init() -> i32 {
    let mut ret: i32 = __platform_driver_register((((&raw mut (msm_smmu_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_drm\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013mdss_smmu_register_driver() failed!\n\0".as_ptr()) as *const u8)) };
    }
    return ret;
}

// source line 655
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
pub unsafe extern "C" fn msm_smmu_driver_cleanup() {
    platform_driver_unregister((((&raw mut (msm_smmu_driver))) as *mut platform_driver));
}

