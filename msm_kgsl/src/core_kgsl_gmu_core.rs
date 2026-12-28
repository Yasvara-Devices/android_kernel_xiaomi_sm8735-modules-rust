// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_gmu_core
// Source: qcom/opensource/graphics-kernel/kgsl_gmu_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t5_trace_adreno_ext_hw_fence_signal"]
    fn trace_adreno_ext_hw_fence_signal(context: u64, seq_no: u64, flags: u32, gmu_ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t5_trace_adreno_preempt_done"]
    fn trace_adreno_preempt_done(cur_rb_id: u32, next_rb_id: u32, level: u32, gmu_ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t5_trace_adreno_preempt_trigger"]
    fn trace_adreno_preempt_trigger(cur_rb_id: u32, next_rb_id: u32, cntl: u32, gmu_ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t5_trace_adreno_syncobj_retired"]
    fn trace_adreno_syncobj_retired(id: u32, timestamp: u32, ticks: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t5_trace_kgsl_msg"]
    fn trace_kgsl_msg(msg: *const u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static gmu_match_table: [of_device_id; 5] = unsafe { { let mut __init: [of_device_id; 5] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 103u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 117u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 103u8;
__init[0].compatible[10] = 109u8;
__init[0].compatible[11] = 117u8;
__init[0].data = (((((&raw mut (a6xx_gmu_driver))) as *mut platform_driver)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 103u8;
__init[1].compatible[6] = 112u8;
__init[1].compatible[7] = 117u8;
__init[1].compatible[8] = 45u8;
__init[1].compatible[9] = 114u8;
__init[1].compatible[10] = 103u8;
__init[1].compatible[11] = 109u8;
__init[1].compatible[12] = 117u8;
__init[1].data = (((((&raw mut (a6xx_rgmu_driver))) as *mut platform_driver)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 103u8;
__init[2].compatible[6] = 101u8;
__init[2].compatible[7] = 110u8;
__init[2].compatible[8] = 55u8;
__init[2].compatible[9] = 45u8;
__init[2].compatible[10] = 103u8;
__init[2].compatible[11] = 109u8;
__init[2].compatible[12] = 117u8;
__init[2].data = (((((&raw mut (gen7_gmu_driver))) as *mut platform_driver)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 103u8;
__init[3].compatible[6] = 101u8;
__init[3].compatible[7] = 110u8;
__init[3].compatible[8] = 56u8;
__init[3].compatible[9] = 45u8;
__init[3].compatible[10] = 103u8;
__init[3].compatible[11] = 109u8;
__init[3].compatible[12] = 117u8;
__init[3].data = (((((&raw mut (gen8_gmu_driver))) as *mut platform_driver)) as *const core::ffi::c_void);
__init } };
}
use __globals::gmu_match_table;

// source line 26
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
pub unsafe extern "C" fn gmu_core_register() {
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut node: *mut device_node = of_find_matching_node_and_match((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (gmu_match_table))) as *const of_device_id), (((&raw mut (r#match))) as *mut *const of_device_id));
    if (!(!(node).is_null())) {
        return;
    }
    __platform_driver_register((((*(r#match)).data) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"msm_kgsl\0".as_ptr()) as *const u8));
    of_node_put(node);
}

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_unregister() {
    let mut r#match: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut node: *mut device_node = of_find_matching_node_and_match((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), (((&raw const (gmu_match_table))) as *const of_device_id), (((&raw mut (r#match))) as *mut *const of_device_id));
    if (!(!(node).is_null())) {
        return;
    }
    platform_driver_unregister((((*(r#match)).data) as *mut platform_driver));
    of_node_put(node);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_isenabled(mut device: *mut kgsl_device) -> bool {
    return ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) })) != 0;
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_gpmu_isenabled(mut device: *mut kgsl_device) -> bool {
    return ((((*(device)).gmu_core).dev_ops) != ((core::ptr::null_mut::<core::ffi::c_void>() as *const gmu_dev_ops)));
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_scales_bandwidth(mut device: *mut kgsl_device) -> bool {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).scales_bandwidth).is_some())) {
        return (((*(ops)).scales_bandwidth).unwrap_unchecked())(device);
    }
    return ((0 as i32)) != 0;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_acd_set(mut device: *mut kgsl_device, mut val: bool) -> i32 {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).acd_set).is_some())) {
        return (((*(ops)).acd_set).unwrap_unchecked())(device, val);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_regread(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: *mut u32) {
    let mut val: u32 = kgsl_regmap_read((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords);
    (*(value)) = val;
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_regwrite(mut device: *mut kgsl_device, mut offsetwords: u32, mut value: u32) {
    kgsl_regmap_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), value, offsetwords);
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_blkwrite(mut device: *mut kgsl_device, mut offsetwords: u32, mut buffer: *const core::ffi::c_void, mut size: u64) {
    kgsl_regmap_bulk_write((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords, buffer, ((((size) >> (((2 as i32)) as u32))) as i32));
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_regrmw(mut device: *mut kgsl_device, mut offsetwords: u32, mut mask: u32, mut bits: u32) {
    kgsl_regmap_rmw((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offsetwords, mask, bits);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_oob_set(mut device: *mut kgsl_device, mut req: u32) -> i32 {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).oob_set).is_some())) {
        return (((*(ops)).oob_set).unwrap_unchecked())(device, req);
    }
    return (0 as i32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_oob_clear(mut device: *mut kgsl_device, mut req: u32) {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).oob_clear).is_some())) {
        (((*(ops)).oob_clear).unwrap_unchecked())(device, req);
    }
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_cooperative_reset(mut device: *mut kgsl_device) {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).cooperative_reset).is_some())) {
        (((*(ops)).cooperative_reset).unwrap_unchecked())(device);
    }
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_ifpc_isenabled(mut device: *mut kgsl_device) -> i32 {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).ifpc_isenabled).is_some())) {
        return (((((*(ops)).ifpc_isenabled).unwrap_unchecked())(device)) as i32);
    }
    return (0 as i32);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_ifpc_store(mut device: *mut kgsl_device, mut val: u32) -> i32 {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).ifpc_store).is_some())) {
        return (((*(ops)).ifpc_store).unwrap_unchecked())(device, val);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_wait_for_active_transition(mut device: *mut kgsl_device) -> i32 {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).wait_for_active_transition).is_some())) {
        return (((*(ops)).wait_for_active_transition).unwrap_unchecked())(device);
    }
    return (0 as i32);
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_fault_snapshot(mut device: *mut kgsl_device, mut gf_policy: u32) {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).send_nmi).is_some())) {
        (((*(ops)).send_nmi).unwrap_unchecked())(device, ((0 as i32)) != 0, gf_policy);
    }
    kgsl_device_snapshot(device, (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context), ((1 as i32)) != 0);
}

// source line 180
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_timed_poll_check(mut device: *mut kgsl_device, mut offset: u32, mut expected_ret: u32, mut timeout_ms: u32, mut mask: u32) -> i32 {
    let mut val: u32 = (0 as u32);
    return { let mut __ret: i32 = 0 as i32;
let mut __tmp: i32 = 0 as i32;
let mut region: *mut kgsl_regmap_region = kgsl_regmap_get_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), offset);
if ((((!(region).is_null()) && (!((*(region)).ops).is_null()))) && (((*((*(region)).ops)).preaccess).is_some())) {
    (((*((*(region)).ops)).preaccess).unwrap_unchecked())(region);
}
__tmp = { let mut __timeout_us: u64 = ((((timeout_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64);
let mut __sleep_us: u64 = (((100 as i32)) as u64);
let mut __timeout: i64 = ktime_add_us(ktime_get(), __timeout_us);
let mut ___ret: i32 = 0 as i32;
{
    if ((__sleep_us) != ((0 as u64))) {
        {
        }
    }
}
{
    '__kf_loop_201: loop {
        let mut __expired: bool = (((__timeout_us) != 0) && (((ktime_compare(ktime_get(), __timeout)) > ((0 as i32)))));
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        __ret = kgsl_regmap_poll_read(region, offset, (((&raw mut (val))) as *mut u32));
        if (((__ret) != 0) || (((((val) & (mask))) == (expected_ret)))) {
            ___ret = (0 as i32);
            break '__kf_loop_201;
        }
        if __expired {
            ___ret = ((110 as i32)).wrapping_neg();
            break '__kf_loop_201;
        }
        if (__sleep_us) != 0 {
            usleep_range(((((__sleep_us) >> (((2 as i32)) as u32))).wrapping_add((((1 as i32)) as u64))), __sleep_us);
        }
        cpu_relax();
    }
}
___ret };
{ let __kf_elvis = __ret; if (__kf_elvis) != 0 { __kf_elvis } else { __tmp } } };
}

// source line 190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_map_memdesc(mut domain: *mut iommu_domain, mut memdesc: *mut kgsl_memdesc, mut gmuaddr: u64, mut attrs: i32) -> i32 {
    let mut mapped: i64 = 0 as i64;
    if (!(!((*(memdesc)).pages).is_null())) {
        mapped = kgsl_mmu_map_sg(domain, gmuaddr, (*((*(memdesc)).sgt)).sgl, (*((*(memdesc)).sgt)).nents, attrs);
    } else {
        let mut sgt: sg_table = { let mut __init: sg_table = core::mem::zeroed();
__init.sgl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
__init };
        let mut ret: i32 = sg_alloc_table_from_pages((((&raw mut (sgt))) as *mut sg_table), (*(memdesc)).pages, (*(memdesc)).page_count, (0 as u32), (*(memdesc)).size, (3264 as u32));
        if (ret) != 0 {
            return ret;
        }
        mapped = kgsl_mmu_map_sg(domain, gmuaddr, (sgt).sgl, (sgt).nents, attrs);
        sg_free_table((((&raw mut (sgt))) as *mut sg_table));
    }
    if (!((mapped) != 0)) {
        mapped = ((((12 as i32)).wrapping_neg()) as i64);
    }
    return (((if ((mapped) < ((0 as i64))) { mapped } else { (0 as i64) })) as i32);
}

// source line 218
unsafe extern "C" fn gmu_core_iommu_fault_handler(mut domain: *mut iommu_domain, mut dev: *mut device, mut addr: u64, mut flags: i32, mut token: *mut core::ffi::c_void) -> i32 {
    let mut fault_type: *mut u8 = ((b"unknown\0".as_ptr()) as *mut u8);
    if (((flags) & ((4 as i32)))) != 0 {
        fault_type = ((b"translation\0".as_ptr()) as *mut u8);
    } else {
        if (((flags) & ((8 as i32)))) != 0 {
            fault_type = ((b"permission\0".as_ptr()) as *mut u8);
        } else {
            if (((flags) & ((16 as i32)))) != 0 {
                fault_type = ((b"external\0".as_ptr()) as *mut u8);
            } else {
                if (((flags) & ((32 as i32)))) != 0 {
                    fault_type = ((b"transaction stalled\0".as_ptr()) as *mut u8);
                }
            }
        }
    }
    { {
}
_dev_err(((dev) as *const device), ((b"GMU fault addr = %lX, context=kernel (%s %s fault)\n\0".as_ptr()) as *const u8), addr, (if (((flags) & ((1 as i32)))) != 0 { ((b"write\0".as_ptr()) as *mut u8) } else { ((b"read\0".as_ptr()) as *mut u8) }), fault_type);
 };
    return (0 as i32);
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_iommu_init(mut device: *mut kgsl_device) -> i32 {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device);
    let mut ret: i32 = 0 as i32;
    ((*(device)).gmu_core).domain = iommu_paging_domain_alloc(gmu_pdev_dev);
    if IS_ERR_OR_NULL(((((*(device)).gmu_core).domain) as *const core::ffi::c_void)) {
        ret = (((if (((__kforge_is_err(((((*(device)).gmu_core).domain) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err(((((*(device)).gmu_core).domain) as *const core::ffi::c_void)) } else { ((((19 as i32)).wrapping_neg()) as i64) })) as i32);
        ((*(device)).gmu_core).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
        { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Unable to allocate GMU IOMMU domain: %d\n\0".as_ptr()) as *const u8), ret);
 };
        return ret;
    }
    qcom_iommu_set_fault_model(((*(device)).gmu_core).domain, (((4 as u64)) as i32));
    ret = iommu_attach_device(((*(device)).gmu_core).domain, gmu_pdev_dev);
    if (!((ret) != 0)) {
        iommu_set_fault_handler(((*(device)).gmu_core).domain, Some(gmu_core_iommu_fault_handler), ((device) as *mut core::ffi::c_void));
        return (0 as i32);
    }
    { {
}
_dev_err(((gmu_pdev_dev) as *const device), ((b"Unable to attach GMU IOMMU domain: %d\n\0".as_ptr()) as *const u8), ret);
 };
    iommu_domain_free(((*(device)).gmu_core).domain);
    ((*(device)).gmu_core).domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iommu_domain);
    return ret;
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_dev_force_first_boot(mut device: *mut kgsl_device) {
    let mut ops: *const gmu_dev_ops = ((*(device)).gmu_core).dev_ops;
    if ((!(ops).is_null()) && (((*(ops)).force_first_boot).is_some())) {
        (((*(ops)).force_first_boot).unwrap_unchecked())(device);
        return;
    }
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_set_vrb_register(mut vrb: *mut kgsl_memdesc, mut index: u32, mut val: u32) -> i32 {
    let mut vrb_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if ({ let mut __ret_warn_on: i32 = (((!((!(IS_ERR_OR_NULL(((vrb) as *const core::ffi::c_void))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_gmu_core_11();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((index) as u64)) >= ((((*(vrb)).size) >> (((2 as i32)) as u32))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_gmu_core_12();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        { {
}
_printk(((b"\x013kgsl: Unable to set VRB register for index %u\n\0".as_ptr()) as *const u8), index) };
        return ((22 as i32)).wrapping_neg();
    }
    vrb_buf = (((*(vrb)).hostptr) as *mut u32);
    (*(vrb_buf).wrapping_offset((index) as isize)) = val;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    return (0 as i32);
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_get_vrb_register(mut vrb: *mut kgsl_memdesc, mut index: u32, mut val: *mut u32) -> i32 {
    let mut vrb_buf: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if IS_ERR_OR_NULL(((vrb) as *const core::ffi::c_void)) {
        return ((19 as i32)).wrapping_neg();
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((index) as u64)) >= ((((*(vrb)).size) >> (((2 as i32)) as u32))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_gmu_core_13();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        { {
}
_printk(((b"\x013kgsl: Unable to get VRB register for index %u\n\0".as_ptr()) as *const u8), index) };
        return ((22 as i32)).wrapping_neg();
    }
    vrb_buf = (((*(vrb)).hostptr) as *mut u32);
    (*(val)) = (*(vrb_buf).wrapping_offset((index) as isize));
    return (0 as i32);
}

// source line 321
unsafe extern "C" fn stream_trace_data(mut pkt: *mut gmu_trace_packet) {
    match ((core::ptr::read_unaligned(((&raw mut (*(pkt)).trace_id)) as *const u32)) as i128) {
        1 => '__kf_sw_1: {
            {
                let mut data: *mut trace_preempt_trigger = (((((&raw mut (*(pkt)).payload)) as *mut u32)) as *mut trace_preempt_trigger);
                trace_adreno_preempt_trigger(core::ptr::read_unaligned(((&raw mut (*(data)).cur_rb)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(data)).next_rb)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(data)).ctx_switch_cntl)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).ticks)) as *const u64));
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut data: *mut trace_preempt_done = (((((&raw mut (*(pkt)).payload)) as *mut u32)) as *mut trace_preempt_done);
                trace_adreno_preempt_done(core::ptr::read_unaligned(((&raw mut (*(data)).prev_rb)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(data)).next_rb)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(data)).ctx_switch_cntl)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).ticks)) as *const u64));
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut data: *mut trace_ext_hw_fence_signal = (((((&raw mut (*(pkt)).payload)) as *mut u32)) as *mut trace_ext_hw_fence_signal);
                trace_adreno_ext_hw_fence_signal(core::ptr::read_unaligned(((&raw mut (*(data)).context)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(data)).seq_no)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(data)).flags)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).ticks)) as *const u64));
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut data: *mut trace_syncobj_retire = (((((&raw mut (*(pkt)).payload)) as *mut u32)) as *mut trace_syncobj_retire);
                trace_adreno_syncobj_retired(core::ptr::read_unaligned(((&raw mut (*(data)).gmu_ctxt_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(data)).timestamp)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).ticks)) as *const u64));
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                let mut str: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
                snprintf((((&raw mut (str))) as *mut u8), (64u64), ((b"Unsupported GMU trace id %d\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).trace_id)) as *const u32));
                trace_kgsl_msg((((((&raw mut (str))) as *mut u8)) as *const u8));
            }
        },
    }
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_process_trace_data(mut device: *mut kgsl_device, mut dev: *mut device, mut trace: *mut kgsl_gmu_trace) {
    let mut trace_hdr: *mut gmu_trace_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_trace_header);
    let mut size: u32 = 0 as u32;
    let mut buffer: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut pkt: *mut gmu_trace_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gmu_trace_packet);
    let mut seq_num: u16 = 0 as u16;
    let mut num_pkts: u16 = 0 as u16;
    let mut ridx: u32 = 0 as u32;
    let mut widx: u32 = 0 as u32;
    let mut str: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut str__1: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        trace_hdr = (((*((*(trace)).md)).hostptr) as *mut gmu_trace_header);
        buffer = (((*((*(trace)).md)).hostptr) as *mut u32);
        num_pkts = (0 as u16);
        ridx = readl((((((&raw mut (*(trace_hdr)).read_index)) as *mut u32)) as *const core::ffi::c_void));
        widx = readl((((((&raw mut (*(trace_hdr)).write_index)) as *mut u32)) as *const core::ffi::c_void));
        if ((ridx) == (widx)) {
            return;
        }
        if (*(trace)).reset_hdr {
            writel(core::ptr::read_unaligned(((&raw mut (*(trace_hdr)).write_index)) as *const u32), (((((&raw mut (*(trace_hdr)).read_index)) as *mut u32)) as *mut core::ffi::c_void));
            return;
        }
        pkt = ((((((buffer).wrapping_offset((((core::ptr::read_unaligned(((&raw mut (*(trace_hdr)).payload_offset)) as *const u32)).wrapping_add(ridx))) as isize))) as *mut u32)) as *mut gmu_trace_packet);
        if ((((((((core::ptr::read_unaligned(((&raw mut (*(pkt)).hdr)) as *const u32)) as u64)) & ((2147483648 as u64)))) >> (((31 as i32)) as u32))) != ((((1 as i32)) as u64))) {
            snprintf((((&raw mut (str))) as *mut u8), (128u64), ((b"Invalid trace packet found at read index: %d resetting trace header\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(trace_hdr)).read_index)) as *const u32));
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gmu_core_process_trace_data\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(device)).dev) as *const device), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (str))) as *mut u8));
 };
                }
            }
            trace_kgsl_msg((((((&raw mut (str))) as *mut u8)) as *const u8));
            writel(core::ptr::read_unaligned(((&raw mut (*(trace_hdr)).write_index)) as *const u32), (((((&raw mut (*(trace_hdr)).read_index)) as *mut u32)) as *mut core::ffi::c_void));
            (*(trace)).reset_hdr = ((1 as i32)) != 0;
            return;
        }
        size = ((((((((core::ptr::read_unaligned(((&raw mut (*(pkt)).hdr)) as *const u32)) as u64)) & ((268369920 as u64)))) >> (((16 as i32)) as u32))) as u32);
        if (((((((core::ptr::read_unaligned(((&raw mut (*(pkt)).hdr)) as *const u32)) as u64)) & ((1073741824 as u64)))) >> (((30 as i32)) as u32))) != 0 {
            break '__lbl_done;
        }
        seq_num = ((((((core::ptr::read_unaligned(((&raw mut (*(pkt)).hdr)) as *const u32)) as u64)) & ((65535 as u64)))) as u16);
        num_pkts = ((((((seq_num) as i32)).wrapping_sub((((*(trace)).seq_num) as i32)))) as u16);
        if ((((num_pkts) as i32)) > ((1 as i32))) {
            snprintf((((&raw mut (str__1))) as *mut u8), (128u64), ((b"%d GMU trace packets dropped from sequence number: %d\n\0".as_ptr()) as *const u8), ((((num_pkts) as i32)).wrapping_sub((1 as i32))), (((*(trace)).seq_num) as i32));
            trace_kgsl_msg((((((&raw mut (str__1))) as *mut u8)) as *const u8));
        }
        (*(trace)).seq_num = seq_num;
        stream_trace_data(pkt);
    } // label: done
    ridx = { let __a: u32 = ((ridx).wrapping_add(size)); let __b: u32 = core::ptr::read_unaligned(((&raw mut (*(trace_hdr)).payload_size)) as *const u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    writel(ridx, (((((&raw mut (*(trace_hdr)).read_index)) as *mut u32)) as *mut core::ffi::c_void));
}

// source line 437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_is_trace_empty(mut hdr: *mut gmu_trace_header) -> bool {
    return ((if ((readl((((((&raw mut (*(hdr)).read_index)) as *mut u32)) as *const core::ffi::c_void))) == (readl((((((&raw mut (*(hdr)).write_index)) as *mut u32)) as *const core::ffi::c_void)))) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_trace_header_init(mut trace: *mut kgsl_gmu_trace) {
    let mut hdr: *mut gmu_trace_header = (((*((*(trace)).md)).hostptr) as *mut gmu_trace_header);
    core::ptr::write_unaligned(((&raw mut (*(hdr)).threshold)) as *mut u32, (((80 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).timeout)) as *mut u32, (((5 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).metadata)) as *mut u32, (((1073741825 as u64)) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).cookie)) as *mut u64, (((*((*(trace)).md)).gmuaddr) as u64));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).size)) as *mut u32, (((*((*(trace)).md)).size) as u32));
    core::ptr::write_unaligned(((&raw mut (*(hdr)).log_type)) as *mut u32, (((1 as i32)) as u32));
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_reset_trace_header(mut trace: *mut kgsl_gmu_trace) {
    let mut hdr: *mut gmu_trace_header = (((*((*(trace)).md)).hostptr) as *mut gmu_trace_header);
    if (!((*(trace)).reset_hdr)) {
        return;
    }
    memset(((hdr) as *mut core::ffi::c_void), (0 as i32), (48u64));
    (*(trace)).seq_num = (0 as u16);
    gmu_core_trace_header_init(trace);
    (*(trace)).reset_hdr = ((0 as i32)) != 0;
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_soccp_vote_init(mut dev: *mut device) -> *mut rproc {
    let mut soccp_handle: u32 = 0 as u32;
    let mut soccp_rproc: *mut rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    if (of_property_read_u32((((*(dev)).of_node) as *const device_node), ((b"qcom,soccp-controller\0".as_ptr()) as *const u8), (((&raw mut (soccp_handle))) as *mut u32))) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    }
    soccp_rproc = rproc_get_by_phandle(soccp_handle);
    if (!(IS_ERR_OR_NULL(((soccp_rproc) as *const core::ffi::c_void)))) {
        return soccp_rproc;
    }
    { {
}
_dev_err(((dev) as *const device), ((b"Failed to get rproc for phandle:%u ret:%ld Disabling hw fences\n\0".as_ptr()) as *const u8), soccp_handle, (if !(soccp_rproc).is_null() { __kforge_ptr_err(((soccp_rproc) as *const core::ffi::c_void)) } else { ((((2 as i32)).wrapping_neg()) as i64) }));
 };
    return (((if !(soccp_rproc).is_null() { ((soccp_rproc) as *mut core::ffi::c_void) } else { __kforge_err_ptr((((((2 as i32)).wrapping_neg()) as i64)) as i64) })) as *mut rproc);
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gmu_core_soccp_vote(mut dev: *mut device, mut gmu_flags: *mut u64, mut soccp_rproc: *mut rproc, mut pwr_on: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!(!(soccp_rproc).is_null())) {
        return (0 as i32);
    }
    if (!(((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && (((((gmu_flags) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((8 as i32)) as u64), ((gmu_flags) as *const u64))) as i32) } else { ((generic_test_bit((((8 as i32)) as u64), ((gmu_flags) as *const u64))) as i32) })) ^ (((pwr_on) as i32)))) != 0)) {
        return (0 as i32);
    }
    ret = rproc_set_state(soccp_rproc, pwr_on);
    if (!((ret) != 0)) {
        change_bit((((8 as i32)) as i64), ((gmu_flags) as *mut u64));
        return (0 as i32);
    }
    { {
}
_dev_err(((dev) as *const device), ((b"soccp power %s failed: %d. Disabling hw fences\n\0".as_ptr()) as *const u8), (if (((pwr_on) as i32)) != 0 { ((b"on\0".as_ptr()) as *mut u8) } else { ((b"off\0".as_ptr()) as *mut u8) }), ret);
 };
    return ret;
}

