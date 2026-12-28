// ===========================================================================
// LAYER 1: Module Core Logic — adreno_gen8_hwsched
// Source: qcom/opensource/graphics-kernel/adreno_gen8_hwsched.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t56_trace_kgsl_active_count"]
    fn trace_kgsl_active_count(device: *mut kgsl_device, ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t56_trace_kgsl_buslevel"]
    fn trace_kgsl_buslevel(device: *mut kgsl_device, pwrlevel: u32, bus: u32, avg_bw: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static gen8_hwsched_power_ops: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(gen8_hwsched_first_open);
__init.last_close = Some(gen8_hwsched_power_off);
__init.active_count_get = Some(gen8_hwsched_active_count_get);
__init.touch_wakeup = Some(gen8_hwsched_touch_wakeup);
__init.pm_suspend = Some(gen8_hwsched_pm_suspend);
__init.pm_resume = Some(gen8_hwsched_pm_resume);
__init.gpu_clock_set = Some(gen8_hwsched_clock_set);
__init.gpu_bus_set = Some(gen8_hwsched_bus_set);
__init } };
    #[unsafe(no_mangle)]
    pub static gen8_hwsched_ops: adreno_hwsched_ops = unsafe { { let mut __init: adreno_hwsched_ops = core::mem::zeroed();
__init.submit_drawobj = Some(gen8_hwsched_submit_drawobj);
__init.preempt_count = Some(gen8_hwsched_preempt_count_get);
__init.create_hw_fence = Some(gen8_hwsched_create_hw_fence);
__init.get_rb_hostptr = Some(gen8_hwsched_get_rb_hostptr);
__init } };
}
pub use __globals::gen8_hwsched_power_ops;
pub use __globals::gen8_hwsched_ops;

// source line 19
unsafe extern "C" fn _wakeup_hw_fence_waiters(mut adreno_dev: *mut adreno_device, mut fault: u32) {
    let mut hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    let mut lock: bool = (!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if lock {
        spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    }
    clear_bit((0 as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    set_bit((((2 as i32)) as i64), (((((&raw mut ((*(hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    if (!(lock)) {
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
    } else {
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    }
    __wake_up((((&raw mut ((*(hfi)).hw_fence).unack_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    timer_delete_sync((((&raw mut (*(hfi)).hw_fence_timer)) as *mut timer_list));
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_fault(mut adreno_dev: *mut adreno_device, mut fault: u32) {
    _wakeup_hw_fence_waiters(adreno_dev, fault);
    adreno_scheduler_fault(adreno_dev, fault);
}

// source line 65
unsafe extern "C" fn gen8_hwsched_snapshot_preemption_records(mut device: *mut kgsl_device, mut snapshot: *mut kgsl_snapshot, mut md: *mut kgsl_memdesc) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    let mut offset: u64 = (0 as u64);
    let mut ctxt_record_size: u64 = (*(md)).size;
    let mut rb0_ctxt_record_size: u64 = (((((*(gen8_core)).ctxt_record_size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    let mut i: i32 = 0 as i32;
    if (((*(md)).size) == (((rb0_ctxt_record_size).wrapping_mul((((4 as i32)) as u64))))) {
        { let mut __base: u32 = (((4 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ctxt_record_size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ctxt_record_size = { let __a: u64 = ctxt_record_size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    } else {
        { let __old = rb0_ctxt_record_size; let __nv = __old.wrapping_sub((((((*((*(adreno_dev)).gpucore)).gmem_size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))); rb0_ctxt_record_size = __nv; __nv };
        { let __old = ctxt_record_size; let __nv = __old.wrapping_sub(rb0_ctxt_record_size); ctxt_record_size = __nv; __nv };
        { let mut __base: u32 = (((3 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = ctxt_record_size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
ctxt_record_size = { let __a: u64 = ctxt_record_size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
    }
    adreno_hwsched_snapshot_preemption_record(device, snapshot, md, offset, rb0_ctxt_record_size);
    { let __old = offset; let __nv = __old.wrapping_add(rb0_ctxt_record_size); offset = __nv; __nv };
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            adreno_hwsched_snapshot_preemption_record(device, snapshot, md, offset, ctxt_record_size);
            { let __old = offset; let __nv = __old.wrapping_add(ctxt_record_size); offset = __nv; __nv };
        }
    }
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut hw_hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    let mut skip_memkind_rb: bool = ((0 as i32)) != 0;
    let mut i: u32 = 0 as u32;
    let mut parse_payload: bool = false;
    gen8_gmu_snapshot(adreno_dev, snapshot);
    adreno_hwsched_parse_fault_cmdobj(adreno_dev, snapshot);
    parse_payload = adreno_hwsched_parse_payload_rb(adreno_dev, snapshot);
    if parse_payload {
        skip_memkind_rb = ((1 as i32)) != 0;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(hw_hfi)).mem_alloc_entries))) { break '__kf_loop_1; }
            let mut entry: *mut hfi_mem_alloc_entry = (((((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))) as *mut hfi_mem_alloc_entry);
            if ((((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((1 as i32)) as u32)))) && ((!(skip_memkind_rb)))) {
                kgsl_snapshot_add_section(device, (((770 as i32)) as u16), snapshot, Some(adreno_hwsched_snapshot_rb), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((2 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((14 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((3 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((4 as i32)) as u32))) {
                gen8_hwsched_snapshot_preemption_records(device, snapshot, (*(entry)).md);
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((24 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_snapshot_global), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((25 as i32)) as u32))) {
                kgsl_snapshot_add_section(device, (((2818 as i32)) as u16), snapshot, Some(adreno_hwsched_snapshot_aqe_buffer), (((*(entry)).md) as *mut core::ffi::c_void));
            }
            if ((core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32)) == ((((23 as i32)) as u32))) {
                let mut desc: gmu_mem_type_desc = core::mem::zeroed::<gmu_mem_type_desc>();
                (desc).memdesc = (*(entry)).md;
                (desc).r#type = (((7 as i32)) as u32);
                kgsl_snapshot_add_section(device, (((5889 as i32)) as u16), snapshot, Some(adreno_snapshot_gmu_mem), (((((&raw mut (desc))) as *mut gmu_mem_type_desc)) as *mut core::ffi::c_void));
            }
        }
    }
    adreno_hwsched_snapshot_context_queue(device, snapshot);
}

// source line 177
unsafe extern "C" fn _get_hw_fence_entries(mut adreno_dev: *mut adreno_device) {
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut shadow_num_entries: u32 = (0 as u32);
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((65536 as u64)))) != 0)) {
        return;
    }
    node = of_find_node_by_name((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node), ((b"qcom,hw-fence\0".as_ptr()) as *const u8));
    if (!(!(node).is_null())) {
        return;
    }
    if (of_property_read_u32(((node) as *const device_node), ((b"qcom,hw-fence-table-entries\0".as_ptr()) as *const u8), (((&raw mut (shadow_num_entries))) as *mut u32))) != 0 {
        { {
}
_dev_err((((((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"qcom,hw-fence-table-entries property not found\n\0".as_ptr()) as *const u8));
 };
        shadow_num_entries = (((8192 as i32)) as u32);
    }
    of_node_put(node);
    gmu_core_set_vrb_register((*(gmu)).vrb, (((3 as i32)) as u32), shadow_num_entries);
}

// source line 206
unsafe extern "C" fn gen8_hwsched_soccp_vote_init(mut adreno_dev: *mut adreno_device) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut hw_hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if !(((*(hw_hfi)).hw_fence).soccp_rproc).is_null() {
        return;
    }
    ((*(hw_hfi)).hw_fence).soccp_rproc = gmu_core_soccp_vote_init(gmu_pdev_dev);
    if (!(__kforge_is_err(((((*(hw_hfi)).hw_fence).soccp_rproc) as *const core::ffi::c_void)))) {
        return;
    }
    clear_bit((((4 as i32)) as i64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *mut u64));
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_soccp_vote(mut adreno_dev: *mut adreno_device, mut pwr_on: bool) {
    let mut gmu_pdev_dev: *mut device = (((&raw mut (*(((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).pdev)).dev)) as *mut device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut hw_hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if (!((gmu_core_soccp_vote(gmu_pdev_dev, (((&raw mut (*(gmu)).flags)) as *mut u64), ((*(hw_hfi)).hw_fence).soccp_rproc, pwr_on)) != 0)) {
        return;
    }
    spin_lock((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock));
    set_bit((((2 as i32)) as i64), (((((&raw mut ((*(hw_hfi)).hw_fence).flags)) as *mut u64)) as *mut u64));
    spin_unlock((((&raw mut ((*(hw_hfi)).hw_fence).lock)) as *mut spinlock));
    adreno_hwsched_log_destroy_pending_hw_fences(adreno_dev, gmu_pdev_dev);
    adreno_mark_for_coldboot(adreno_dev);
    adreno_hwsched_deregister_hw_fence(adreno_dev);
}

// source line 255
unsafe extern "C" fn gen8_hwsched_gmu_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut level: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __ret_do_once: bool = false;
    let mut __ret_once: bool = false;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
                gmu = to_gen8_gmu(adreno_dev);
                ret = (0 as i32);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                gen8_gmu_aop_send_acd_state(gmu, (*(adreno_dev)).acd_enabled);
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = gen8_gmu_enable_clks(adreno_dev, (((1 as i32)) as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                gen8_enable_ahb_timeout_detection(adreno_dev);
                gen8_cx_timer_init(adreno_dev);
                ret = gen8_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_gmu_itcm_shadow(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_scm_gpu_init_cx_regs(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                _get_hw_fence_entries(adreno_dev);
                gen8_gmu_register_config(adreno_dev);
                ret = gen8_gmu_version_info(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                gen8_gmu_irq_enable(adreno_dev);
                level = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_min) as i32);
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (*((*(pwr)).ddr_table).wrapping_offset((level) as isize)));
                if ((((((((*(gmu)).ver).hfi) >> (((16 as i32)) as u32))) & ((((4095 as i32)) as u32)))) >= ((((7 as i32)) as u32))) {
                    adreno_hwsched_register_hw_fence(adreno_dev);
                }
                if ((((*(gmu)).ver).core) >= ((((1342242822 as i32)) as u32))) {
                    adreno_irq_free(adreno_dev);
                }
                gen8_hwsched_soccp_vote_init(adreno_dev);
                gen8_hwsched_soccp_vote(adreno_dev, ((1 as i32)) != 0);
                adreno_clear_gpu_fault(adreno_dev);
                ret = gen8_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                gen8_get_gpu_feature_info(adreno_dev);
                ret = gen8_hwsched_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_gmu_clock_set_rate(adreno_dev, (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                if (ret) != 0 {
                    gen8_hwsched_hfi_stop(adreno_dev);
                    break '__lbl_err;
                }
                if ((((((((*(adreno_dev)).gmu_ab) as i32)) != 0) && (((gen8_hwsched_hfi_get_value(adreno_dev, (((122 as i32)) as u32))) == ((((1 as i32)) as u32)))))) && ((!(({ let mut __ret_do_once: bool = (!((!((!(((*((*(adreno_dev)).gpucore)).num_ddr_channels) != 0))))));
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Number of DDR channel is not specified in gpu core\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_hwsched_143();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) }) != 0)))) {
                    set_bit((((15 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
                } else {
                    (*(adreno_dev)).gmu_ab = ((0 as i32)) != 0;
                }
                icc_set_bw((*(pwr)).icc_path, (0 as u32), (0 as u32));
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            gen8_gmu_irq_disable(adreno_dev);
            gen8_hwsched_soccp_vote(adreno_dev, ((0 as i32)) != 0);
            if (*(device)).gmu_fault {
                gen8_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    kgsl_pwrctrl_disable_cx_gdsc(device);
    gen8_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 381
unsafe extern "C" fn gen8_hwsched_gmu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_gdsc_off: {
        '__lbl_clks_gdsc_off: {
            '__lbl_err: {
                device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
                gmu = to_gen8_gmu(adreno_dev);
                ret = (0 as i32);
                kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
                ret = kgsl_pwrctrl_enable_cx_gdsc(device);
                if (ret) != 0 {
                    return ret;
                }
                ret = gen8_gmu_enable_clks(adreno_dev, (((1 as i32)) as u32));
                if (ret) != 0 {
                    break '__lbl_gdsc_off;
                }
                gen8_enable_ahb_timeout_detection(adreno_dev);
                gen8_cx_timer_init(adreno_dev);
                ret = gen8_rscc_wakeup_sequence(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                ret = gen8_gmu_load_fw(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_clks_gdsc_off;
                }
                gen8_gmu_register_config(adreno_dev);
                gen8_gmu_irq_enable(adreno_dev);
                gen8_hwsched_soccp_vote(adreno_dev, ((1 as i32)) != 0);
                adreno_clear_gpu_fault(adreno_dev);
                ret = gen8_gmu_device_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_hwsched_hfi_start(adreno_dev);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                ret = gen8_gmu_clock_set_rate(adreno_dev, (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
                if (ret) != 0 {
                    gen8_hwsched_hfi_stop(adreno_dev);
                    break '__lbl_err;
                }
                (*(device)).gmu_fault = ((0 as i32)) != 0;
                kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
                return (0 as i32);
            } // label: err
            gen8_gmu_irq_disable(adreno_dev);
            gen8_hwsched_soccp_vote(adreno_dev, ((0 as i32)) != 0);
            if (*(device)).gmu_fault {
                gen8_gmu_suspend(adreno_dev);
                return ret;
            }
        } // label: clks_gdsc_off
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
    } // label: gdsc_off
    kgsl_pwrctrl_disable_cx_gdsc(device);
    gen8_rdpm_cx_freq_update(gmu, (0 as u32));
    return ret;
    0 as i32
}

// source line 464
unsafe extern "C" fn gen8_hwsched_notify_slumber(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut req: hfi_prep_slumber_cmd = core::mem::zeroed::<hfi_prep_slumber_cmd>();
    let mut ret: i32 = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (33 as i32), (12u64));
    if (ret) != 0 {
        return ret;
    }
    core::ptr::write_unaligned(((&raw mut (req).freq)) as *mut u32, ((((((*(gmu)).dcvs_table).gpu_level_num).wrapping_sub((*(pwr)).default_pwrlevel))).wrapping_sub((((1 as i32)) as u32))));
    core::ptr::write_unaligned(((&raw mut (req).bw)) as *mut u32, ((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).bus_freq);
    { let __up = ((&raw mut (req).bw)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (adreno_gmu_bus_ab_quantize(adreno_dev, (0 as u32)))); core::ptr::write_unaligned(__up, __nv); __nv };
    gmu_core_regwrite(device, (((130064 as i32)) as u32), (0 as u32));
    ret = gen8_hfi_send_cmd_async(adreno_dev, (((((&raw mut (req))) as *mut hfi_prep_slumber_cmd)) as *mut core::ffi::c_void), (((12u64)) as u32));
    gmu_core_regwrite(device, (((129005 as i32)) as u32), (((1 as i32)) as u32));
    return ret;
}

// source line 493
unsafe extern "C" fn gen8_hwsched_gmu_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        ret = (0 as i32);
        if (*(device)).gmu_fault {
            break '__lbl_error;
        }
        ret = gen8_gmu_wait_for_lowest_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_hwsched_notify_slumber(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_gmu_wait_for_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_error;
        }
        ret = gen8_rscc_sleep_sequence(adreno_dev);
        gen8_rdpm_mx_freq_update(gmu, (0 as u32));
        ret = gen8_halt_gbif(adreno_dev);
        gen8_gmu_irq_disable(adreno_dev);
        gen8_hwsched_hfi_stop(adreno_dev);
        clk_bulk_disable_unprepare((*(gmu)).num_clks, (((*(gmu)).clks) as *const clk_bulk_data));
        kgsl_pwrctrl_disable_cx_gdsc(device);
        gen8_rdpm_cx_freq_update(gmu, (0 as u32));
        kgsl_pwrctrl_set_state(device, (0 as u32));
        return ret;
    } // label: error
    gen8_gmu_irq_disable(adreno_dev);
    gen8_hwsched_hfi_stop(adreno_dev);
    gen8_gmu_suspend(adreno_dev);
    return ret;
    0 as i32
}

// source line 544
unsafe extern "C" fn gen8_hwsched_init_ucode_regs(mut adreno_dev: *mut adreno_device) {
    let mut fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((0 as i32)) as isize))) as *mut adreno_firmware);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((2070 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
    kgsl_regwrite(device, (((2071 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0 {
        fw = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
        kgsl_regwrite(device, (((2072 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
        kgsl_regwrite(device, (((2073 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
        if (*(adreno_dev)).lpac_enabled {
            kgsl_regwrite(device, (((2074 as i32)) as u32), (((((*((*(fw)).memdesc)).gpuaddr) & ((((4294967295 as u32)) as u64)))) as u32));
            kgsl_regwrite(device, (((2075 as i32)) as u32), (((((((*((*(fw)).memdesc)).gpuaddr) >> (((16 as i32)) as u32))) >> (((16 as i32)) as u32))) as u32));
        }
    }
}

// source line 574
unsafe extern "C" fn gen8_hwsched_gpu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        ret = kgsl_mmu_start(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = gen8_gmu_oob_set(device, (0 as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        memset((((((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data)) as *mut core::ffi::c_void), (0 as i32), (52u64));
        gen8_start(adreno_dev);
        adreno_coresight_start(adreno_dev);
        adreno_perfcounter_start(adreno_dev);
        kgsl_mmu_clear_fsr((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
        gen8_enable_gpu_irq(adreno_dev);
        gen8_hwsched_init_ucode_regs(adreno_dev);
        ret = gen8_hwsched_boot_gpu(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        if !((*(device)).snapshot).is_null() {
            (*((*(device)).snapshot)).recovered = ((1 as i32)) != 0;
        }
        { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        clear_bit((((16 as i32)) as i64), (((((&raw mut (*(adreno_dev)).r#priv)) as *mut u64)) as *mut u64));
    } // label: err
    gen8_gmu_oob_clear(device, (0 as u32));
    if (ret) != 0 {
        gen8_hwsched_gmu_power_off(adreno_dev);
    }
    return ret;
    0 as i32
}

// source line 633
unsafe extern "C" fn hwsched_idle_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
}

// source line 641
unsafe extern "C" fn gen8_gmu_warmboot_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((524288 as u64)))) != 0)) {
        return ret;
    }
    if IS_ERR_OR_NULL((((*(gmu)).gmu_init_scratch) as *const core::ffi::c_void)) {
        (*(gmu)).gmu_init_scratch = gen8_reserve_gmu_kernel_block(gmu, (0 as u32), (((4096 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        ret = PTR_ERR_OR_ZERO((((*(gmu)).gmu_init_scratch) as *const core::ffi::c_void));
        if (ret) != 0 {
            return ret;
        }
    }
    if IS_ERR_OR_NULL((((*(gmu)).gpu_boot_scratch) as *const core::ffi::c_void)) {
        (*(gmu)).gpu_boot_scratch = gen8_reserve_gmu_kernel_block(gmu, (0 as u32), (((4096 as i32)) as u32), (((1 as i32)) as u32), (0 as u32));
        ret = PTR_ERR_OR_ZERO((((*(gmu)).gpu_boot_scratch) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 666
unsafe extern "C" fn gen8_hwsched_gmu_memory_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    if IS_ERR_OR_NULL((((*(gmu)).vrb) as *const core::ffi::c_void)) {
        (*(gmu)).vrb = gen8_reserve_gmu_kernel_block(gmu, (0 as u32), (((4096 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err((((*(gmu)).vrb) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err((((*(gmu)).vrb) as *const core::ffi::c_void))) as i32);
        }
        ret = gmu_core_set_vrb_register((*(gmu)).vrb, (0 as u32), (((((*((*(gmu)).vrb)).size) >> (((2 as i32)) as u32))) as u32));
        if (ret) != 0 {
            return ret;
        }
    }
    if IS_ERR_OR_NULL(((((*(gmu)).trace).md) as *const core::ffi::c_void)) {
        ((*(gmu)).trace).md = gen8_reserve_gmu_kernel_block(gmu, (0 as u32), (((16384 as i32)) as u32), (((4 as i32)) as u32), (0 as u32));
        if __kforge_is_err(((((*(gmu)).trace).md) as *const core::ffi::c_void)) {
            return ((__kforge_ptr_err(((((*(gmu)).trace).md) as *const core::ffi::c_void))) as i32);
        }
        ret = gmu_core_set_vrb_register((*(gmu)).vrb, (((2 as i32)) as u32), (*(((*(gmu)).trace).md)).gmuaddr);
        if (ret) != 0 {
            return ret;
        }
        gmu_core_trace_header_init((((&raw mut (*(gmu)).trace)) as *mut kgsl_gmu_trace));
    }
    if ((*(gen8_core)).cl_no_ft_timeout_ms) != 0 {
        gmu_core_set_vrb_register((*(gmu)).vrb, (((4 as i32)) as u32), (*(gen8_core)).cl_no_ft_timeout_ms);
    }
    return (0 as i32);
}

// source line 712
unsafe extern "C" fn gen8_hwsched_gmu_init(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((((*((*(adreno_dev)).gpucore)).features) & ((2097152 as u64)))) != 0 {
        set_bit((((7 as i32)) as i64), (((((&raw mut ((*((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device))).gmu_core).flags)) as *mut u64)) as *mut u64));
    }
    ret = gen8_gmu_parse_fw(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gmu_memory_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_gmu_warmboot_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hwsched_gmu_memory_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return gen8_hwsched_hfi_init(adreno_dev);
}

// source line 738
unsafe extern "C" fn gen8_hwsched_touch_wakeup(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
        ret = gen8_hwsched_gmu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        ret = gen8_hwsched_gpu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        kgsl_pwrscale_wake(device);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        ((*(device)).pwrctrl).last_stat_updated = ktime_get();
        kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    } // label: done
    mod_timer((((&raw mut (*(device)).idle_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_wake_timeout))));
}

// source line 784
unsafe extern "C" fn gen8_hwsched_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    adreno_hwsched_start(adreno_dev);
    ret = gen8_hwsched_gmu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hwsched_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_start_idle_timer(device);
    kgsl_pwrscale_wake(device);
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    return ret;
}

// source line 817
unsafe extern "C" fn gen8_aqe_microcode_read(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut aqe_fw: *mut adreno_firmware = (((((((&raw mut (*(adreno_dev)).fw)) as *mut adreno_firmware)).wrapping_offset(((1 as i32)) as isize))) as *mut adreno_firmware);
    let mut gen8_core: *const adreno_gen8_core = to_gen8_core(adreno_dev);
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((262144 as u64)))) != 0)) {
        return (0 as i32);
    }
    return adreno_get_firmware(adreno_dev, (*(gen8_core)).aqefw_name, aqe_fw);
}

// source line 828
unsafe extern "C" fn gen8_hwsched_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return gen8_hwsched_boot(adreno_dev);
    }
    adreno_hwsched_start(adreno_dev);
    ret = gen8_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_aqe_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hwsched_gmu_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = gen8_hwsched_gmu_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hwsched_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    adreno_get_bus_counters(adreno_dev);
    (*(adreno_dev)).cooperative_reset = ((((*((*(adreno_dev)).gpucore)).features) & ((512 as u64)))) != 0;
    set_bit((0 as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((4096 as u64)))) != 0 {
        (*(adreno_dev)).bcl_enabled = ((1 as i32)) != 0;
    }
    ((*(device)).pwrscale).devfreq_enabled = ((1 as i32)) != 0;
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    return (0 as i32);
}

// source line 909
unsafe extern "C" fn drain_ctx_hw_fences_cpu(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            kgsl_hw_fence_trigger_cpu((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (*(entry)).kfence);
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
}

// source line 922
unsafe extern "C" fn drain_hw_fences_cpu(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut id: i32 = 0 as i32;
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            if (*(context)).gmu_registered {
                drain_ctx_hw_fences_cpu(adreno_dev, { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) });
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
}

// source line 940
unsafe extern "C" fn check_inflight_hw_fences(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut hwsched: *mut adreno_hwsched = (((&raw mut (*(adreno_dev)).hwsched)) as *mut adreno_hwsched);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut id: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(hwsched)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(hwsched)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            if (*(context)).gmu_registered {
                ret = gen8_hwsched_check_context_inflight_hw_fences(adreno_dev, { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) });
                if (ret) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    if (ret) != 0 {
        gmu_core_fault_snapshot(device, (((14 as i32)) as u32));
    }
    return ret;
}

// source line 968
unsafe extern "C" fn gen8_hwsched_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    let mut drain_cpu: bool = false;
    '__lbl_no_gx_power: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        ret = (0 as i32);
        drain_cpu = ((0 as i32)) != 0;
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((128 as i32)) as u32));
        ret = gen8_gmu_oob_set(device, (0 as u32));
        if (ret) != 0 {
            gen8_gmu_oob_clear(device, (0 as u32));
            break '__lbl_no_gx_power;
        }
        kgsl_pwrscale_update_stats(device);
        adreno_coresight_stop(adreno_dev);
        adreno_irqctrl(adreno_dev, (0 as i32));
        gen8_gmu_oob_clear(device, (0 as u32));
    } // label: no_gx_power
    kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
    if (check_inflight_hw_fences(adreno_dev)) != 0 {
        drain_cpu = ((1 as i32)) != 0;
    }
    gen8_hwsched_gmu_power_off(adreno_dev);
    if drain_cpu {
        drain_hw_fences_cpu(adreno_dev);
    }
    adreno_hwsched_unregister_contexts(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
    timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
    kgsl_pwrscale_sleep(device);
    kgsl_pwrctrl_clear_l3_vote(device);
    gen8_hwsched_soccp_vote(adreno_dev, ((0 as i32)) != 0);
    kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 1027
unsafe extern "C" fn check_hw_fence_unack_count(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut unack_count: u32 = 0 as u32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut ((*(adreno_dev)).hwsched).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    gen8_hwsched_process_msgq(adreno_dev);
    spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    unack_count = ((*(hfi)).hw_fence).unack_count;
    spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
    if (!((unack_count) != 0)) {
        return;
    }
    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"hardware fence unack_count(%d) isn't zero before SLUMBER\n\0".as_ptr()) as *const u8), unack_count);
 };
    gmu_core_fault_snapshot(device, (((14 as i32)) as u32));
}

// source line 1051
unsafe extern "C" fn hwsched_idle_check(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    '__lbl_done: {
        device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1608 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
        adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        if (((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0) || (((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_sub((*(device)).idle_jiffies))) as i64)) < ((0 as i64))))))) {
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
            break '__lbl_done;
        }
        spin_lock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if ((*(device)).submit_now) != 0 {
            spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
            break '__lbl_done;
        }
        (*(device)).skip_inline_submit = ((1 as i32)) != 0;
        spin_unlock((((&raw mut (*(device)).submit_lock)) as *mut spinlock));
        if (!(gen8_hw_isidle(adreno_dev))) {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"GPU isn't idle before SLUMBER\n\0".as_ptr()) as *const u8));
 };
            gmu_core_fault_snapshot(device, (0 as u32));
        }
        check_hw_fence_unack_count(adreno_dev);
        gen8_hwsched_power_off(adreno_dev);
    } // label: done
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 1092
unsafe extern "C" fn gen8_hwsched_first_open(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = gen8_hwsched_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    adreno_active_count_put(adreno_dev);
    return (0 as i32);
}

// source line 1116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_gen8_hwsched_144();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ret = gen8_hwsched_boot(adreno_dev);
    }
    if ((ret) == ((0 as i32))) {
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    }
    trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    return ret;
}

// source line 1140
unsafe extern "C" fn gen8_hwsched_dcvs_set(mut adreno_dev: *mut adreno_device, mut gpu_pwrlevel: i32, mut bus_level: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut table: *mut gen8_dcvs_table = (((&raw mut (*(gmu)).dcvs_table)) as *mut gen8_dcvs_table);
    let mut req: hfi_gx_bw_perf_vote_cmd = { let mut __init: hfi_gx_bw_perf_vote_cmd = core::mem::zeroed();
__init.ack_type = (((1 as i32)) as u32);
__init.freq = (((255 as i32)) as u32);
__init.bw = (((255 as i32)) as u32);
__init };
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return (0 as i32);
    }
    if ((((gpu_pwrlevel) != ((255 as i32)))) && (((((gpu_pwrlevel) as u32)) >= ((((*(table)).gpu_level_num).wrapping_sub((((1 as i32)) as u32))))))) {
        { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Invalid gpu dcvs request: %d\n\0".as_ptr()) as *const u8), gpu_pwrlevel);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((gpu_pwrlevel) as u32)) < ((((*(table)).gpu_level_num).wrapping_sub((((1 as i32)) as u32))))) {
        core::ptr::write_unaligned(((&raw mut (req).freq)) as *mut u32, (((((*(table)).gpu_level_num).wrapping_sub(((gpu_pwrlevel) as u32)))).wrapping_sub((((1 as i32)) as u32))));
    }
    if ((((bus_level) < ((*(pwr)).ddr_table_count))) && (((bus_level) > ((0 as i32))))) {
        core::ptr::write_unaligned(((&raw mut (req).bw)) as *mut u32, ((bus_level) as u32));
    }
    { let __up = ((&raw mut (req).bw)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | (adreno_gmu_bus_ab_quantize(adreno_dev, ab))); core::ptr::write_unaligned(__up, __nv); __nv };
    if ((((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) == ((((255 as i32)) as u32)))) && (((((core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32)) as u64)) == ((4294902015 as u64))))) {
        return (0 as i32);
    }
    ret = _CMD_MSG_HDR((((&raw mut (req).hdr)) as *mut u32), (30 as i32), (16u64));
    if (ret) != 0 {
        return ret;
    }
    ret = gen8_hfi_send_cmd_async(adreno_dev, (((((&raw mut (req))) as *mut hfi_gx_bw_perf_vote_cmd)) as *mut core::ffi::c_void), (((16u64)) as u32));
    if (ret) != 0 {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_hwsched_dcvs_set\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Failed to set GPU perf idx %u, bw idx %u\n\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32), core::ptr::read_unaligned(((&raw mut (req).bw)) as *const u32));
 };
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            gen8_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
        }
    }
    if ((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) != ((((255 as i32)) as u32))) {
        gen8_rdpm_mx_freq_update(gmu, core::ptr::read_unaligned(((&raw mut ((*((((&raw mut ((*(gmu)).dcvs_table).gx_votes)) as *mut opp_gx_desc)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (req).freq)) as *const u32)) as isize))).freq)) as *const u32));
    }
    return ret;
}

// source line 1202
unsafe extern "C" fn gen8_hwsched_clock_set(mut adreno_dev: *mut adreno_device, mut pwrlevel: u32) -> i32 {
    return gen8_hwsched_dcvs_set(adreno_dev, ((pwrlevel) as i32), (255 as i32), (((65535 as i32)) as u32));
}

// source line 1208
unsafe extern "C" fn scale_gmu_frequency(mut adreno_dev: *mut adreno_device, mut buslevel: i32) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    let mut cur_freq: u32 = (*(gmu)).cur_freq;
    let mut req_freq: u32 = (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    if (!(((*(gmu)).perf_ddr_bw) != 0)) {
        return;
    }
    if (((*((*(pwr)).ddr_table).wrapping_offset((buslevel) as isize))) >= ((*(gmu)).perf_ddr_bw)) {
        req_freq = (*((((&raw mut (*(gmu)).freqs)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    }
    if ((cur_freq) == (req_freq)) {
        return;
    }
    gen8_gmu_clock_set_rate(adreno_dev, req_freq);
}

// source line 1232
unsafe extern "C" fn gen8_hwsched_bus_set(mut adreno_dev: *mut adreno_device, mut buslevel: i32, mut ab: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut ret: i32 = (0 as i32);
    if ((buslevel) == ((*(pwr)).cur_buslevel)) {
        buslevel = (255 as i32);
    }
    if ((((ab) == ((*(pwr)).cur_ab))) || (((((ab) == ((0 as u32)))) && (((((*(adreno_dev)).gmu_ab) as i32)) != 0)))) {
        ab = (((65535 as i32)) as u32);
    }
    if ((((ab) == ((((65535 as i32)) as u32)))) && (((buslevel) == ((255 as i32))))) {
        return (0 as i32);
    }
    ret = gen8_hwsched_dcvs_set(adreno_dev, (255 as i32), buslevel, ab);
    if (ret) != 0 {
        return ret;
    }
    if ((buslevel) != ((255 as i32))) {
        scale_gmu_frequency(adreno_dev, buslevel);
        (*(pwr)).cur_buslevel = buslevel;
    }
    if ((ab) != ((((65535 as i32)) as u32))) {
        if (!((*(adreno_dev)).gmu_ab)) {
            icc_set_bw((*(pwr)).icc_path, ((ab).wrapping_mul((((1000 as i32)) as u32))), (0 as u32));
        }
        (*(pwr)).cur_ab = ab;
    }
    trace_kgsl_buslevel(device, (*(pwr)).active_pwrlevel, (((*(pwr)).cur_buslevel) as u32), (*(pwr)).cur_ab);
    return ret;
}

// source line 1269
unsafe extern "C" fn gen8_hwsched_pm_suspend(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut ret: i32 = 0 as i32;
    let mut active_count: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        gmu = to_gen8_gmu(adreno_dev);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((16 as i32)) as u32));
        reinit_completion((((&raw mut (*(device)).halt_gate)) as *mut completion));
        ret = kgsl_active_count_wait(device, (0 as i32), msecs_to_jiffies((((100 as i32)) as u32)));
        if (ret) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Timed out waiting for the active count\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = adreno_hwsched_idle(adreno_dev);
        if (ret) != 0 {
            break '__lbl_err;
        }
        active_count = atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t));
        if ((active_count) > ((0 as i32))) {
            ret = ((110 as i32)).wrapping_neg();
            {
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_hwsched_pm_suspend\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"Aborting suspend because of active count:%d\n\0".as_ptr()) as *const u8), active_count);
 };
                }
            }
            break '__lbl_err;
        }
        gen8_hwsched_power_off(adreno_dev);
        adreno_get_gpu_halt(adreno_dev);
        set_bit((((4 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        kgsl_pwrctrl_set_state(device, (((16 as i32)) as u32));
        return (0 as i32);
    } // label: err
    adreno_hwsched_start(adreno_dev);
    return ret;
    0 as i32
}

// source line 1323
unsafe extern "C" fn gen8_hwsched_pm_resume(mut adreno_dev: *mut adreno_device) {
    let mut gmu: *mut gen8_gmu_device = to_gen8_gmu(adreno_dev);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"resume invoked without a suspend\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_gen8_hwsched_145();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    adreno_put_gpu_halt(adreno_dev);
    adreno_hwsched_start(adreno_dev);
    clear_bit((((4 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
}

// source line 1338
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_handle_watchdog(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut mask: u32 = 0 as u32;
    gmu_core_regread(device, (((146182 as i32)) as u32), (((&raw mut (mask))) as *mut u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), ((((((mask) as u64)) | ((1 as u64)))) as u32));
    gen8_gmu_send_nmi(device, ((0 as i32)) != 0, (0 as u32));
    {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"gen8_hwsched_handle_watchdog\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*(((*(device)).gmu_core).pdev)).dev)) as *mut device)) as *const device), ((b"GMU watchdog expired interrupt received\n\0".as_ptr()) as *const u8));
 };
        }
    }
    gen8_hwsched_fault(adreno_dev, (((32 as u64)) as u32));
}

// source line 1357
unsafe extern "C" fn gen8_hwsched_drain_ctxt_unregister(mut adreno_dev: *mut adreno_device) {
    let mut hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    let mut cmd: *mut pending_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pending_cmd);
    _raw_read_lock((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
    {
        cmd = { {
}
((((((((*((((&raw mut (*(hfi)).msglist)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut pending_cmd) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut pending_cmd = { {
}
(((((((((*(cmd)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut pending_cmd) }; cmd = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(cmd)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hfi)).msglist)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(cmd)).sent_hdr) & ((((255 as i32)) as u32)))) == ((((129 as i32)) as u32))) {
                complete((((&raw mut (*(cmd)).complete)) as *mut completion));
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(hfi)).msglock)) as *mut rwlock));
}

// source line 1377
unsafe extern "C" fn process_context_hw_fences_after_reset(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut reset_list: *mut list_head) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    spin_lock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_inflight_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut drawctxt: *mut adreno_context = (*(entry)).drawctxt;
            let mut hdr: *mut gmu_context_queue_header = ((((*(drawctxt)).gmu_context_queue).hostptr) as *mut gmu_context_queue_header);
            let mut retired: bool = kgsl_check_timestamp(device, (((&raw mut (*(drawctxt)).base)) as *mut kgsl_context), ((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32));
            if ((timestamp_cmp(core::ptr::read_volatile(((&raw mut (*(hdr)).out_fence_ts)) as *const u32), ((core::ptr::read_unaligned(((&raw mut ((*(entry)).cmd).ts)) as *const u64)) as u32))) >= ((0 as i32))) {
                adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
                continue '__kf_loop_1;
            }
            if (((((retired) as i32)) != 0) || ((((kgsl_context_is_bad((((&raw mut (*(drawctxt)).base)) as *mut kgsl_context))) as i32)) != 0)) {
                { let __up = ((&raw mut ((*(entry)).cmd).flags)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u64))); core::ptr::write_unaligned(__up, __nv); __nv };
            }
            list_add_tail((((&raw mut (*(entry)).reset_node)) as *mut list_head), reset_list);
        }
    }
    spin_unlock((((&raw mut (*(drawctxt)).lock)) as *mut spinlock));
}

// source line 1412
unsafe extern "C" fn process_inflight_hw_fences_after_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut id: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut hw_fence_list: list_head = core::mem::zeroed::<list_head>();
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    INIT_LIST_HEAD((((&raw mut (hw_fence_list))) as *mut list_head));
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            process_context_hw_fences_after_reset(adreno_dev, { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) }, (((&raw mut (hw_fence_list))) as *mut list_head));
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (hw_fence_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).reset_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).reset_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).reset_node)) as *mut list_head)) as *const list_head), (((((&raw mut (hw_fence_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            ret = gen8_send_hw_fence_hfi_wait_ack(adreno_dev, entry, (0 as u64));
            if (ret) != 0 {
                break '__kf_loop_2;
            }
            list_del_init((((&raw mut (*(entry)).reset_node)) as *mut list_head));
        }
    }
    return ret;
}

// source line 1456
unsafe extern "C" fn process_detached_hw_fences_after_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut hfi: *mut gen8_hwsched_hfi = to_gen8_hwsched_hfi(adreno_dev);
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut ret: i32 = (0 as i32);
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(hfi)).detached_hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(hfi)).detached_hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ret = gen8_send_hw_fence_hfi_wait_ack(adreno_dev, entry, (((1 as i32)) as u64));
            if (ret) != 0 {
                return ret;
            }
            context = (((&raw mut (*((*(entry)).drawctxt)).base)) as *mut kgsl_context);
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
            kgsl_context_put(context);
        }
    }
    return ret;
}

// source line 1484
unsafe extern "C" fn gen8_hwsched_drain_context_hw_fences(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context) -> i32 {
    let mut entry: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut tmp: *mut adreno_hw_fence_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_hw_fence_entry);
    let mut ret: i32 = (0 as i32);
    {
        { { let __v: *mut adreno_hw_fence_entry = { {
}
((((((((*((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(entry)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_hw_fence_entry = tmp; entry = __v; __v }; { let __v: *mut adreno_hw_fence_entry = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_hw_fence_entry) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(drawctxt)).hw_fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ret = gen8_send_hw_fence_hfi_wait_ack(adreno_dev, entry, (((1 as i32)) as u64));
            if (ret) != 0 {
                break '__kf_loop_1;
            }
            adreno_hwsched_remove_hw_fence_entry(adreno_dev, entry);
        }
    }
    return ret;
}

// source line 1505
unsafe extern "C" fn _get_guilty_context(mut device: *mut kgsl_device) -> *mut adreno_context {
    let mut context: *mut kgsl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context);
    let mut guilty: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut id: i32 = 0 as i32;
    _raw_read_lock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    {
        id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = __old.wrapping_add((((1 as u32)) as i32)); id = __nv; __nv }; }
            if !((({ let __v: *mut kgsl_context = ((idr_get_next((((&raw mut (*(device)).context_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_context); context = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_context)))) { break '__kf_loop_1; }
            if (((((test_and_clear_bit((((17 as i32)) as i64), (((((&raw mut (*(context)).r#priv)) as *mut u64)) as *mut u64))) as i32)) != 0) && ((_kgsl_context_get(context)) != 0)) {
                guilty = { {
}
(((((((context) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
                break '__kf_loop_1;
            }
        }
    }
    _raw_read_unlock((((&raw mut (*(device)).context_lock)) as *mut rwlock));
    return guilty;
}

// source line 1524
unsafe extern "C" fn drain_guilty_context_hw_fences(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut guilty: *mut adreno_context = _get_guilty_context(device);
    let mut ret: i32 = (0 as i32);
    '__kf_loop_1: while !(guilty).is_null() {
        ret = gen8_hwsched_drain_context_hw_fences(adreno_dev, guilty);
        kgsl_context_put((((&raw mut (*(guilty)).base)) as *mut kgsl_context));
        if (ret) != 0 {
            break '__kf_loop_1;
        }
        guilty = _get_guilty_context(device);
    }
    return ret;
}

// source line 1549
unsafe extern "C" fn handle_hw_fences_after_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = drain_guilty_context_hw_fences(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = process_inflight_hw_fences_after_reset(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = process_detached_hw_fences_after_reset(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    return gen8_hwsched_disable_hw_fence_throttle(adreno_dev);
}

// source line 1572
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_reset_replay(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gmu: *mut gen8_gmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_gmu_device);
    let mut hfi: *mut gen8_hwsched_hfi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_hwsched_hfi);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        gmu = to_gen8_gmu(adreno_dev);
        hfi = to_gen8_hwsched_hfi(adreno_dev);
        gen8_hwsched_drain_ctxt_unregister(adreno_dev);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(gmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        gen8_disable_gpu_irq(adreno_dev);
        gen8_gmu_irq_disable(adreno_dev);
        gen8_hwsched_hfi_stop(adreno_dev);
        gen8_gmu_suspend(adreno_dev);
        adreno_hwsched_unregister_contexts(adreno_dev);
        adreno_llcc_slice_deactivate(adreno_dev);
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(gmu)).flags)) as *mut u64)) as *mut u64));
        spin_lock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        ((*(hfi)).hw_fence).unack_count = (0 as u32);
        spin_unlock((((&raw mut ((*(hfi)).hw_fence).lock)) as *mut spinlock));
        adreno_mark_for_coldboot(adreno_dev);
        ret = gen8_hwsched_boot(adreno_dev);
        if (ret) != 0 {
            break '__lbl_done;
        }
        adreno_hwsched_replay(adreno_dev);
        ret = handle_hw_fences_after_reset(adreno_dev);
    } // label: done
    {
        if core::hint::unlikely((ret) != 0) {
            __kabi_asm_msm_kgsl_adreno_gen8_hwsched_146();
            {
                {
                }
                core::hint::unreachable_unchecked();
            }
        }
    }
    return ret;
    0 as i32
}

// source line 1647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut gen8_hwsched_dev: *mut gen8_hwsched_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gen8_hwsched_device);
    let mut ret: i32 = 0 as i32;
    gen8_hwsched_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (21544u64), (3264 as u32))) as *mut gen8_hwsched_device);
    if (!(!(gen8_hwsched_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    adreno_dev = (((&raw mut ((*(gen8_hwsched_dev)).gen8_dev).adreno_dev)) as *mut adreno_device);
    (*(adreno_dev)).hwsched_enabled = ((1 as i32)) != 0;
    (*(adreno_dev)).irq_mask = (((322961474 as i32)) as u32);
    ret = gen8_probe_common(pdev, adreno_dev, chipid, gpucore);
    if (ret) != 0 {
        return ret;
    }
    device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).func = Some(hwsched_idle_check);
        }
    }
    timer_init_key((((&raw mut (*(device)).idle_timer)) as *mut timer_list), Some(hwsched_idle_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((16384 as u64)))) != 0 {
        (*(adreno_dev)).lpac_enabled = ((1 as i32)) != 0;
    }
    kgsl_mmu_set_feature(device, (((8 as i32)) as u32));
    if ((((*((*(adreno_dev)).gpucore)).features) & ((65536 as u64)))) != 0 {
        (*(device)).max_syncobj_hw_fence_count = { let mut __UNIQUE_ID_x__893: u32 = (((31 as u64)) as u32);
let mut __UNIQUE_ID_y__894: u32 = (((128 as i32)) as u32);
(if ((__UNIQUE_ID_x__893) < (__UNIQUE_ID_y__894)) { __UNIQUE_ID_x__893 } else { __UNIQUE_ID_y__894 }) };
    }
    return adreno_hwsched_init(adreno_dev, (((&raw const (gen8_hwsched_ops))) as *const adreno_hwsched_ops));
}

// source line 1688
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gen8_hwsched_add_to_minidump(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut gen8_dev: *mut gen8_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5096 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_device) };
    let mut gen8_hwsched: *mut gen8_hwsched_device = { {
}
(((((((gen8_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut gen8_hwsched_device) };
    let mut hw_hfi: *mut gen8_hwsched_hfi = (((&raw mut (*(gen8_hwsched)).hwsched_hfi)) as *mut gen8_hwsched_hfi);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hwsched_device\0".as_ptr()) as *const u8), ((gen8_hwsched) as *mut core::ffi::c_void), (21544u64));
    if (ret) != 0 {
        return ret;
    }
    if (!(IS_ERR_OR_NULL(((((*(gen8_dev)).gmu).gmu_log) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_log\0".as_ptr()) as *const u8), (*(((*(gen8_dev)).gmu).gmu_log)).hostptr, (*(((*(gen8_dev)).gmu).gmu_log)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    if (!(IS_ERR_OR_NULL((((((*(gen8_dev)).gmu).hfi).hfi_mem) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hfi_mem\0".as_ptr()) as *const u8), (*((((*(gen8_dev)).gmu).hfi).hfi_mem)).hostptr, (*((((*(gen8_dev)).gmu).hfi).hfi_mem)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    if (!(IS_ERR_OR_NULL(((((*(gen8_dev)).gmu).vrb) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_vrb\0".as_ptr()) as *const u8), (*(((*(gen8_dev)).gmu).vrb)).hostptr, (*(((*(gen8_dev)).gmu).vrb)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    if (!(IS_ERR_OR_NULL((((((*(gen8_dev)).gmu).trace).md) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_gmu_trace\0".as_ptr()) as *const u8), (*((((*(gen8_dev)).gmu).trace).md)).hostptr, (*((((*(gen8_dev)).gmu).trace).md)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(hw_hfi)).mem_alloc_entries))) { break '__kf_loop_1; }
            let mut entry: *mut hfi_mem_alloc_entry = (((((((&raw mut (*(hw_hfi)).mem_alloc_table)) as *mut hfi_mem_alloc_entry)).wrapping_offset((i) as isize))) as *mut hfi_mem_alloc_entry);
            let mut hfi_minidump_str: [u8; 32] = { let mut __init: [u8; 32] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            let mut rb_id: u32 = (0 as u32);
            if (!((hfi_get_minidump_string(core::ptr::read_unaligned(((&raw mut ((*(entry)).desc).mem_kind)) as *const u32), (((((((&raw mut (hfi_minidump_str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (32u64), (((&raw mut (rb_id))) as *mut u32))) != 0)) {
                ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, (((((&raw mut (hfi_minidump_str))) as *mut u8)) as *const u8), (*((*(entry)).md)).hostptr, (*((*(entry)).md)).size);
                if (ret) != 0 {
                    return ret;
                }
            }
        }
    }
    if (!(IS_ERR_OR_NULL((((*(hw_hfi)).big_ib) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hfi_big_ib\0".as_ptr()) as *const u8), (*((*(hw_hfi)).big_ib)).hostptr, (*((*(hw_hfi)).big_ib)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    if (!(IS_ERR_OR_NULL((((*(hw_hfi)).big_ib_recurring) as *const core::ffi::c_void)))) {
        ret = kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_hfi_big_ib_rec\0".as_ptr()) as *const u8), (*((*(hw_hfi)).big_ib_recurring)).hostptr, (*((*(hw_hfi)).big_ib_recurring)).size);
    }
    return ret;
}

