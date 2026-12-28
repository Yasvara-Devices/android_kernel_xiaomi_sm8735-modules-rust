// ===========================================================================
// LAYER 1: Module Core Logic — adreno_a6xx_rgmu
// Source: qcom/opensource/graphics-kernel/adreno_a6xx_rgmu.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t34_trace_kgsl_active_count"]
    fn trace_kgsl_active_count(device: *mut kgsl_device, ip: u64);
    #[link_name = "__kabi_wrap_msm_kgsl_t34_trace_kgsl_gmu_oob_clear"]
    fn trace_kgsl_gmu_oob_clear(mask: u32);
    #[link_name = "__kabi_wrap_msm_kgsl_t34_trace_kgsl_gmu_oob_set"]
    fn trace_kgsl_gmu_oob_set(mask: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static a6xx_rgmu_registers: [u32; 46] = unsafe { { let mut __init: [u32; 46] = core::mem::zeroed();
__init[0] = (((129039 as i32)) as u32);
__init[1] = (((129085 as i32)) as u32);
__init[2] = (((129088 as i32)) as u32);
__init[3] = (((129240 as i32)) as u32);
__init[4] = (((129424 as i32)) as u32);
__init[5] = (((129438 as i32)) as u32);
__init[6] = (((129472 as i32)) as u32);
__init[7] = (((129484 as i32)) as u32);
__init[8] = (((146179 as i32)) as u32);
__init[9] = (((146198 as i32)) as u32);
__init[10] = (((146304 as i32)) as u32);
__init[11] = (((146306 as i32)) as u32);
__init[12] = (((147456 as i32)) as u32);
__init[13] = (((147474 as i32)) as u32);
__init[14] = (((147520 as i32)) as u32);
__init[15] = (((147538 as i32)) as u32);
__init[16] = (((148480 as i32)) as u32);
__init[17] = (((148484 as i32)) as u32);
__init[18] = (((148487 as i32)) as u32);
__init[19] = (((148491 as i32)) as u32);
__init[20] = (((148501 as i32)) as u32);
__init[21] = (((148508 as i32)) as u32);
__init[22] = (((148510 as i32)) as u32);
__init[23] = (((148525 as i32)) as u32);
__init[24] = (((148540 as i32)) as u32);
__init[25] = (((148541 as i32)) as u32);
__init[26] = (((148543 as i32)) as u32);
__init[27] = (((148544 as i32)) as u32);
__init[28] = (((148546 as i32)) as u32);
__init[29] = (((148553 as i32)) as u32);
__init[30] = (((148568 as i32)) as u32);
__init[31] = (((148570 as i32)) as u32);
__init[32] = (((148800 as i32)) as u32);
__init[33] = (((148830 as i32)) as u32);
__init[34] = (((149504 as i32)) as u32);
__init[35] = (((149506 as i32)) as u32);
__init[36] = (((150528 as i32)) as u32);
__init[37] = (((150530 as i32)) as u32);
__init[38] = (((152576 as i32)) as u32);
__init[39] = (((152578 as i32)) as u32);
__init[40] = (((153600 as i32)) as u32);
__init[41] = (((153602 as i32)) as u32);
__init[42] = (((154624 as i32)) as u32);
__init[43] = (((154626 as i32)) as u32);
__init[44] = (((155648 as i32)) as u32);
__init[45] = (((155650 as i32)) as u32);
__init } };
    pub static a6xx_rgmudev: gmu_dev_ops = unsafe { { let mut __init: gmu_dev_ops = core::mem::zeroed();
__init.oob_set = Some(a6xx_rgmu_oob_set);
__init.oob_clear = Some(a6xx_rgmu_oob_clear);
__init.ifpc_store = Some(a6xx_rgmu_ifpc_store);
__init.ifpc_isenabled = Some(a6xx_rgmu_ifpc_isenabled);
__init.send_nmi = Some(a6xx_rgmu_halt_execution);
__init } };
    #[unsafe(no_mangle)]
    pub static a6xx_rgmu_power_ops: adreno_power_ops = unsafe { { let mut __init: adreno_power_ops = core::mem::zeroed();
__init.first_open = Some(a6xx_rgmu_first_open);
__init.last_close = Some(a6xx_power_off);
__init.active_count_get = Some(a6xx_rgmu_active_count_get);
__init.pm_suspend = Some(a6xx_rgmu_pm_suspend);
__init.pm_resume = Some(a6xx_rgmu_pm_resume);
__init.touch_wakeup = Some(a6xx_rgmu_touch_wakeup);
__init.gpu_clock_set = Some(a6xx_rgmu_clock_set);
__init } };
    pub static a6xx_rgmu_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(a6xx_rgmu_bind);
__init.unbind = Some(a6xx_rgmu_unbind);
__init } };
    pub static a6xx_rgmu_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 103u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 117u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 103u8;
__init[0].compatible[11] = 109u8;
__init[0].compatible[12] = 117u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut a6xx_rgmu_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(a6xx_rgmu_probe_dev);
__init.remove = Some(a6xx_rgmu_remove_dev);
__init.driver.name = ((b"kgsl-rgmu\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (a6xx_rgmu_match_table))) as *const of_device_id);
__init } };
}
use __globals::a6xx_rgmu_registers;
use __globals::a6xx_rgmudev;
pub use __globals::a6xx_rgmu_power_ops;
use __globals::a6xx_rgmu_component_ops;
use __globals::a6xx_rgmu_match_table;
pub use __globals::a6xx_rgmu_driver;

// source line 45
unsafe extern "C" fn to_a6xx_rgmu(mut adreno_dev: *mut adreno_device) -> *mut a6xx_rgmu_device {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    return (((&raw mut (*(a6xx_dev)).rgmu)) as *mut a6xx_rgmu_device);
}

// source line 53
unsafe extern "C" fn a6xx_rgmu_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((146181 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (((((status) as u64)) & ((8 as u64)))) != 0 {
        let mut fence_status: u32 = 0 as u32;
        gmu_core_regread(device, (((146195 as i32)) as u32), (((&raw mut (fence_status))) as *mut u32));
        gmu_core_regwrite(device, (((146180 as i32)) as u32), status);
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_rgmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"FENCE error interrupt received %x\n\0".as_ptr()) as *const u8), fence_status);
 };
            }
        }
    }
    if (((((status) as u64)) & ((!((8 as u64)))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_rgmu_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled RGMU interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((8 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 81
unsafe extern "C" fn a6xx_oob_irq_handler(mut irq: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut status: u32 = (0 as u32);
    gmu_core_regread(device, (((129426 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    if (((((status) as u64)) & ((16777216 as u64)))) != 0 {
        gmu_core_regwrite(device, (((129425 as i32)) as u32), status);
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_oob_irq_handler\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"RGMU oob irq error\n\0".as_ptr()) as *const u8));
 };
            }
        }
        adreno_scheduler_fault(adreno_dev, (((32 as u64)) as u32));
    }
    if (((((status) as u64)) & ((!((4278190080 as u64)))))) != 0 {
        static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_oob_irq_handler\0".as_ptr()) as *const u8))) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Unhandled OOB interrupts 0x%lx\n\0".as_ptr()) as *const u8), ((((status) as u64)) & ((!((4278190080 as u64))))));
 };
        }
    }
    return (((1 as i32)) as u32);
}

// source line 105
unsafe extern "C" fn oob_to_str(mut req: u32) -> *const u8 {
    if ((req) == ((0 as u32))) {
        return ((b"oob_gpu\0".as_ptr()) as *const u8);
    } else {
        if ((req) == ((((1 as i32)) as u32))) {
            return ((b"oob_perfcntr\0".as_ptr()) as *const u8);
        }
    }
    return ((b"unknown\0".as_ptr()) as *const u8);
}

// source line 119
unsafe extern "C" fn a6xx_rgmu_oob_set(mut device: *mut kgsl_device, mut req: u32) -> i32 {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    let mut ret: i32 = 0 as i32;
    let mut set: i32 = 0 as i32;
    let mut check: i32 = 0 as i32;
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(rgmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0)) {
        return (0 as i32);
    }
    set = (((((1 as u64)) << ((((req).wrapping_add((((16 as i32)) as u32)))) as u32))) as i32);
    check = (((((1 as u64)) << ((((req).wrapping_add((((16 as i32)) as u32)))) as u32))) as i32);
    gmu_core_regwrite(device, (((129428 as i32)) as u32), ((set) as u32));
    ret = gmu_core_timed_poll_check(device, (((129426 as i32)) as u32), ((check) as u32), (((100 as i32)) as u32), ((check) as u32));
    if (ret) != 0 {
        let mut status: u32 = 0 as u32;
        if ((req) == ((((1 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(rgmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        gmu_core_regread(device, (((129085 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Timed out while setting OOB req:%s status:0x%x\n\0".as_ptr()) as *const u8), oob_to_str(req), status);
 };
        gmu_core_fault_snapshot(device, (0 as u32));
        return ret;
    }
    gmu_core_regwrite(device, (((129425 as i32)) as u32), ((check) as u32));
    trace_kgsl_gmu_oob_set(((set) as u32));
    return (0 as i32);
}

// source line 162
unsafe extern "C" fn a6xx_rgmu_oob_clear(mut device: *mut kgsl_device, mut req: u32) {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    if ((((req) == ((((1 as i32)) as u32)))) && (({ let __lp = ((&raw mut (*(rgmu)).num_oob_perfcntr)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
        return;
    }
    gmu_core_regwrite(device, (((129428 as i32)) as u32), (((((1 as u64)) << ((((req).wrapping_add((((24 as i32)) as u32)))) as u32))) as u32));
    trace_kgsl_gmu_oob_clear((((((1 as u64)) << ((((req).wrapping_add((((24 as i32)) as u32)))) as u32))) as u32));
}

// source line 174
unsafe extern "C" fn a6xx_rgmu_bcl_config(mut device: *mut kgsl_device, mut on: bool) {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    if on {
        gmu_core_regwrite(device, (((146306 as i32)) as u32), (0 as u32));
    } else {
        gmu_core_regwrite(device, (((146306 as i32)) as u32), (((1 as i32)) as u32));
        if (gmu_core_timed_poll_check(device, (((146305 as i32)) as u32), (((2 as u64)) as u32), (((10 as i32)) as u32), (((2 as u64)) as u32))) != 0 {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"a6xx_rgmu_bcl_config\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Timed out waiting for HW CRC disable acknowledgment\n\0".as_ptr()) as *const u8));
 };
            }
        }
        gmu_core_regrmw(device, (((146304 as i32)) as u32), (((128 as u64)) as u32), (0 as u32));
    }
}

// source line 201
unsafe extern "C" fn a6xx_rgmu_irq_enable(mut adreno_dev: *mut adreno_device) {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (!((((4278190080 as u64)) as u32))));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (((!((8 as u64)))) as u32));
    enable_irq((*(rgmu)).oob_interrupt_num);
    enable_irq((*(rgmu)).rgmu_interrupt_num);
}

// source line 220
unsafe extern "C" fn a6xx_rgmu_irq_disable(mut adreno_dev: *mut adreno_device) {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    disable_irq((*(rgmu)).rgmu_interrupt_num);
    disable_irq((*(rgmu)).oob_interrupt_num);
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146182 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((146180 as i32)) as u32), (4294967295 as u32));
}

// source line 237
unsafe extern "C" fn a6xx_rgmu_ifpc_store(mut device: *mut kgsl_device, mut val: u32) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut requested_idle_level: u32 = 0 as u32;
    if (!(((((*((*(adreno_dev)).gpucore)).features) & ((64 as u64)))) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (val) != 0 {
        requested_idle_level = (((3 as i32)) as u32);
    } else {
        requested_idle_level = (0 as u32);
    }
    if ((requested_idle_level) == ((*(rgmu)).idle_level)) {
        return (0 as i32);
    }
    return adreno_power_cycle_u32(adreno_dev, (((&raw mut (*(rgmu)).idle_level)) as *mut u32), requested_idle_level);
}

// source line 260
unsafe extern "C" fn a6xx_rgmu_ifpc_isenabled(mut device: *mut kgsl_device) -> u32 {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    return (((((*(rgmu)).idle_level) == ((((3 as i32)) as u32)))) as u32);
}

// source line 268
unsafe extern "C" fn a6xx_rgmu_prepare_stop(mut device: *mut kgsl_device) {
    kgsl_regwrite(device, (((80 as i32)) as u32), (0 as u32));
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rgmu_gx_is_on(mut adreno_dev: *mut adreno_device) -> bool {
    let mut val: u32 = 0 as u32;
    gmu_core_regread((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (((129232 as i32)) as u32), (((&raw mut (val))) as *mut u32));
    return (!((((((val) as u64)) & ((64 as u64)))) != 0));
}

// source line 284
unsafe extern "C" fn a6xx_rgmu_wait_for_lowest_idle(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut reg: [u32; 10] = { let mut __init: [u32; 10] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut t: u64 = 0 as u64;
    let mut ts1: u64 = 0 as u64;
    let mut ts2: u64 = 0 as u64;
    let mut ts3: u64 = 0 as u64;
    if (((*(rgmu)).idle_level) != ((((3 as i32)) as u32))) {
        return (0 as i32);
    }
    ts1 = a6xx_read_alwayson(adreno_dev);
    t = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((100 as i32)) as u32))));
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            gmu_core_regread(device, (((129232 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
            if ((((((*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((64 as u64)))) != 0 {
                return (0 as i32);
            }
            usleep_range((((10 as i32)) as u64), (((100 as i32)) as u64));
        }
        if !((!(((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((t).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64)))))))) { break '__kf_loop_1; }
    }
    ts2 = a6xx_read_alwayson(adreno_dev);
    gmu_core_regread(device, (((129232 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32));
    if ((((((*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64)) & ((64 as u64)))) != 0 {
        return (0 as i32);
    }
    ts3 = a6xx_read_alwayson(adreno_dev);
    gmu_core_regread(device, (((129085 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32));
    gmu_core_regread(device, (((129084 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as *mut u32));
    gmu_core_regread(device, (((146188 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as *mut u32));
    kgsl_regread(device, (((2085 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as *mut u32));
    gmu_core_regread(device, (((146197 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((5 as i32)) as isize))) as *mut u32));
    gmu_core_regread(device, (((129219 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((6 as i32)) as isize))) as *mut u32));
    kgsl_regread(device, (((2066 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((7 as i32)) as isize))) as *mut u32));
    kgsl_regread(device, (((2208 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((8 as i32)) as isize))) as *mut u32));
    gmu_core_regread(device, (((146198 as i32)) as u32), (((((((&raw mut (reg))) as *mut u32)).wrapping_offset(((9 as i32)) as isize))) as *mut u32));
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"----------------------[ RGMU error ]----------------------\n\0".as_ptr()) as *const u8));
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Timeout waiting for lowest idle level\n\0".as_ptr()) as *const u8));
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Timestamps: %llx %llx %llx\n\0".as_ptr()) as *const u8), ts1, ts2, ts3);
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"SPTPRAC_PWR_CLK_STATUS=%x PCC_DEBUG=%x PCC_STATUS=%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((2 as i32)) as isize)));
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"CX_BUSY_STATUS=%x CP_STATUS_1=%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((3 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((4 as i32)) as isize)));
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"RBBM_INT_UNMASKED_STATUS=%x PWR_COL_KEEPALIVE=%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((5 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((6 as i32)) as isize)));
 };
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"CP2GMU_STATUS=%x CONTEXT_SWITCH_CNTL=%x AO_SPARE_CNTL=%x\n\0".as_ptr()) as *const u8), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((7 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((8 as i32)) as isize)), (*((((&raw mut (reg))) as *mut u32)).wrapping_offset(((9 as i32)) as isize)));
 };
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_102();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    gmu_core_fault_snapshot(device, (0 as u32));
    return ((110 as i32)).wrapping_neg();
}

// source line 373
unsafe extern "C" fn a6xx_rgmu_fw_start(mut adreno_dev: *mut adreno_device, mut boot_state: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    match ((boot_state) as i128) {
        1 | 0 => '__kf_sw_1: {
            gmu_core_regwrite(device, (((129484 as i32)) as u32), (((1 as i32)) as u32));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(rgmu)).fw_size))) { break '__kf_loop_2; }
                    gmu_core_regwrite(device, (((((111616 as i32)).wrapping_add(i))) as u32), (*((*(rgmu)).fw_hostptr).wrapping_offset((i) as isize)));
                }
            }
            break '__kf_sw_1;
        },
        _ => {}
    }
    if (((*(rgmu)).idle_level) == ((((3 as i32)) as u32))) {
        gmu_core_regwrite(device, (((129217 as i32)) as u32), (((((655360 as u64)) | ((((*(adreno_dev)).ifpc_hyst) as u64)))) as u32));
        gmu_core_regwrite(device, (((129216 as i32)) as u32), (((1 as u64)) as u32));
    }
    gmu_core_regwrite(device, (((129039 as i32)) as u32), (((131168 as u64)) as u32));
    gmu_core_regwrite(device, (((146179 as i32)) as u32), (((8 as u64)) as u32));
    gmu_core_regwrite(device, (((129433 as i32)) as u32), (((16711680 as i32)) as u32));
    gmu_core_regwrite(device, (((129434 as i32)) as u32), (4278190080 as u32));
    gmu_core_regwrite(device, (((146193 as i32)) as u32), ((((-2136995680i128) as i32)) as u32));
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    a6xx_rgmu_bcl_config(device, ((1 as i32)) != 0);
    gmu_core_regwrite(device, (((129080 as i32)) as u32), (0 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    gmu_core_regwrite(device, (((129080 as i32)) as u32), (((1 as i32)) as u32));
    if (gmu_core_timed_poll_check(device, (((129081 as i32)) as u32), (((1 as u64)) as u32), (((100 as i32)) as u32), (((1 as u64)) as u32))) != 0 {
        gmu_core_regread(device, (((129085 as i32)) as u32), (((&raw mut (status))) as *mut u32));
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"rgmu boot Failed. status:%08x\n\0".as_ptr()) as *const u8), status);
 };
        gmu_core_fault_snapshot(device, (0 as u32));
        return ((110 as i32)).wrapping_neg();
    }
    gmu_core_regread(device, (((129477 as i32)) as u32), (((&raw mut (*(rgmu)).ver)) as *mut u32));
    return (0 as i32);
}

// source line 448
unsafe extern "C" fn a6xx_rgmu_notify_slumber(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    gmu_core_regwrite(device, (((129088 as i32)) as u32), (0 as u32));
    a6xx_rgmu_bcl_config(device, ((0 as i32)) != 0);
}

// source line 459
unsafe extern "C" fn a6xx_rgmu_disable_clks(mut adreno_dev: *mut adreno_device) {
    let mut rgmu: *mut a6xx_rgmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_rgmu_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    '__lbl_done: {
        rgmu = to_a6xx_rgmu(adreno_dev);
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        if (!(a6xx_rgmu_gx_is_on(adreno_dev))) {
            break '__lbl_done;
        }
        kgsl_pwrctrl_enable_gx_gdsc(device);
        kgsl_pwrctrl_disable_gx_gdsc(device);
        if a6xx_rgmu_gx_is_on(adreno_dev) {
            { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"gx is stuck on\n\0".as_ptr()) as *const u8));
 };
        }
    } // label: done
    clk_bulk_disable_unprepare((*(rgmu)).num_clks, (((*(rgmu)).clks) as *const clk_bulk_data));
}

// source line 486
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rgmu_snapshot(mut adreno_dev: *mut adreno_device, mut snapshot: *mut kgsl_snapshot) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    adreno_snapshot_registers(device, snapshot, (((&raw const (a6xx_rgmu_registers))) as *const u32), (((23 as u64)) as u32));
    a6xx_snapshot(adreno_dev, snapshot);
    gmu_core_regwrite(device, (((129425 as i32)) as u32), (4294967295 as u32));
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (((4278190080 as u64)) as u32));
    if (*(device)).gmu_fault {
        { let __lp = ((&raw mut (*(rgmu)).fault_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}

// source line 505
unsafe extern "C" fn a6xx_rgmu_suspend(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    a6xx_rgmu_irq_disable(adreno_dev);
    a6xx_rgmu_disable_clks(adreno_dev);
    kgsl_pwrctrl_disable_cx_gdsc(device);
    kgsl_pwrctrl_set_state((((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device), (0 as u32));
}

// source line 516
unsafe extern "C" fn a6xx_rgmu_enable_clks(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    ret = clk_set_rate((*(rgmu)).rgmu_clk, (((200000000 as i32)) as u64));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't set the RGMU clock\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = clk_set_rate((*(rgmu)).gpu_clk, ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).gpu_freq) as u64));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't set the GPU clock\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = clk_bulk_prepare_enable((*(rgmu)).num_clks, (((*(rgmu)).clks) as *const clk_bulk_data));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Failed to enable RGMU clocks\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    (*(device)).state = (((32 as i32)) as u32);
    return (0 as i32);
}

// source line 551
unsafe extern "C" fn a6xx_rgmu_load_firmware(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut a6xx_core: *const adreno_a6xx_core = to_a6xx_core(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if !((*(rgmu)).fw_hostptr).is_null() {
        return (0 as i32);
    }
    ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), (*(a6xx_core)).gmufw_name, (((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"request_firmware (%s) failed: %d\n\0".as_ptr()) as *const u8), (*(a6xx_core)).gmufw_name, ret);
 };
        return ret;
    }
    (*(rgmu)).fw_hostptr = ((devm_kmemdup((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device), (((*(fw)).data) as *const core::ffi::c_void), (*(fw)).size, (3264 as u32))) as *mut u32);
    if !((*(rgmu)).fw_hostptr).is_null() {
        (*(rgmu)).fw_size = (({ let __a: u64 = (*(fw)).size; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    release_firmware(fw);
    return (if !((*(rgmu)).fw_hostptr).is_null() { (0 as i32) } else { ((12 as i32)).wrapping_neg() });
}

// source line 580
unsafe extern "C" fn a6xx_rgmu_halt_execution(mut device: *mut kgsl_device, mut force: bool, mut gf_policy: u32) {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    let mut ticks: u64 = (((*(gpudev)).read_alwayson).unwrap_unchecked())(adreno_dev);
    let mut index: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut fence: u32 = 0 as u32;
    if (!((*(device)).gmu_fault)) {
        return;
    }
    gmu_core_regwrite(device, (((129427 as i32)) as u32), (4294967295 as u32));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    gmu_core_regread(device, (((129085 as i32)) as u32), (((&raw mut (index))) as *mut u32));
    gmu_core_regread(device, (((129084 as i32)) as u32), (((&raw mut (status))) as *mut u32));
    gmu_core_regread(device, (((146192 as i32)) as u32), (((&raw mut (fence))) as *mut u32));
    { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"RGMU Fault PCC_DEBUG:0x%x PCC_STATUS:0x%x FENCE_CTRL:0x%x\n\0".as_ptr()) as *const u8), index, status, fence);
 };
    gmu_core_regwrite(device, (((129080 as i32)) as u32), (0 as u32));
    gmu_core_regwrite(device, (((146192 as i32)) as u32), (0 as u32));
    {
        if (((((((*(device)).gmu_core).gf_panic) as u64)) & ((((1 as u64)) << ((gf_policy) as u32))))) != 0 {
            { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"GMU always on ticks: %llx\n\0".as_ptr()) as *const u8), ticks);
 };
            {
                __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_103();
                {
                    {
                    }
                    core::hint::unreachable_unchecked();
                }
            }
        }
    }
}

// source line 621
unsafe extern "C" fn halt_gbif_arb(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((2 as u64)) as u32));
    adreno_wait_for_halt_ack(device, (15430 as i32), (((2 as u64)) as u32));
    kgsl_regwrite(device, (((15429 as i32)) as u32), (0 as u32));
}

// source line 636
unsafe extern "C" fn a6xx_rgmu_power_off(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    kgsl_pwrctrl_axi(device, ((0 as i32)) != 0);
    if (*(device)).gmu_fault {
        a6xx_rgmu_suspend(adreno_dev);
        return;
    }
    ret = a6xx_rgmu_wait_for_lowest_idle(adreno_dev);
    if (ret) != 0 {
        a6xx_rgmu_suspend(adreno_dev);
        return;
    }
    a6xx_rgmu_notify_slumber(adreno_dev);
    halt_gbif_arb(adreno_dev);
    a6xx_rgmu_irq_disable(adreno_dev);
    a6xx_rgmu_disable_clks(adreno_dev);
    kgsl_pwrctrl_disable_cx_gdsc(device);
    kgsl_pwrctrl_clear_l3_vote(device);
    kgsl_pwrctrl_set_state(device, (0 as u32));
}

// source line 665
unsafe extern "C" fn a6xx_rgmu_clock_set(mut adreno_dev: *mut adreno_device, mut pwrlevel: u32) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    let mut rate: u64 = 0 as u64;
    if ((pwrlevel) == ((((255 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    rate = ((((*((((&raw mut ((*(device)).pwrctrl).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((pwrlevel) as isize))).gpu_freq) as u64);
    ret = clk_set_rate((*(rgmu)).gpu_clk, rate);
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"Couldn't set the GPU clock\n\0".as_ptr()) as *const u8));
 };
    }
    return ret;
}

// source line 685
unsafe extern "C" fn a6xx_gpu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_err_oob_clear: {
            device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
            adreno_set_active_ctxs_null(adreno_dev);
            ret = kgsl_mmu_start(device);
            if (ret) != 0 {
                break '__lbl_err;
            }
            ret = a6xx_rgmu_oob_set(device, (0 as u32));
            if (ret) != 0 {
                break '__lbl_err_oob_clear;
            }
            memset((((((&raw mut (*(adreno_dev)).busy_data)) as *mut adreno_busy_data)) as *mut core::ffi::c_void), (0 as i32), (52u64));
            adreno_perfcounter_restore(adreno_dev);
            a6xx_start(adreno_dev);
            adreno_coresight_start(adreno_dev);
            adreno_perfcounter_start(adreno_dev);
            kgsl_mmu_clear_fsr((((&raw mut (*(device)).mmu)) as *mut kgsl_mmu));
            a6xx_enable_gpu_irq(adreno_dev);
            ret = a6xx_rb_start(adreno_dev);
            if (ret) != 0 {
                a6xx_disable_gpu_irq(adreno_dev);
                break '__lbl_err_oob_clear;
            }
            if !((*(device)).snapshot).is_null() {
                (*((*(device)).snapshot)).recovered = ((1 as i32)) != 0;
            }
            adreno_dispatcher_start(device);
            { let __lp = ((&raw mut (*(device)).reset_counter)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            a6xx_rgmu_oob_clear(device, (0 as u32));
            return (0 as i32);
        } // label: err_oob_clear
        a6xx_rgmu_oob_clear(device, (0 as u32));
    } // label: err
    a6xx_rgmu_power_off(adreno_dev);
    return ret;
    0 as i32
}

// source line 750
unsafe extern "C" fn a6xx_rgmu_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        kgsl_pwrctrl_request_state(device, (((32 as i32)) as u32));
        ret = kgsl_pwrctrl_enable_cx_gdsc(device);
        if (ret) != 0 {
            return ret;
        }
        ret = a6xx_rgmu_enable_clks(adreno_dev);
        if (ret) != 0 {
            kgsl_pwrctrl_disable_cx_gdsc(device);
            return ret;
        }
        a6xx_rgmu_irq_enable(adreno_dev);
        adreno_clear_gpu_fault(adreno_dev);
        ret = a6xx_rgmu_fw_start(adreno_dev, (((1 as i32)) as u32));
        if (ret) != 0 {
            break '__lbl_err;
        }
        ret = kgsl_pwrctrl_setup_default_votes(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        (*(device)).gmu_fault = ((0 as i32)) != 0;
        kgsl_pwrctrl_set_state(device, (((32 as i32)) as u32));
        return (0 as i32);
    } // label: err
    a6xx_rgmu_power_off(adreno_dev);
    return ret;
    0 as i32
}

// source line 794
unsafe extern "C" fn rgmu_idle_check(mut work: *mut work_struct) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut ret: i32 = 0 as i32;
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
        ret = a6xx_power_off(adreno_dev);
        if ((ret) == (((16 as i32)).wrapping_neg())) {
            kgsl_pwrscale_update(device);
            kgsl_start_idle_timer(device);
        }
    } // label: done
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
}

// source line 834
unsafe extern "C" fn rgmu_idle_timer(mut t: *mut timer_list) {
    let mut device: *mut kgsl_device = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1640 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_device) };
    kgsl_schedule_work((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct));
}

// source line 842
unsafe extern "C" fn a6xx_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return (0 as i32);
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = a6xx_rgmu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_start_idle_timer(device);
    kgsl_pwrscale_wake(device);
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    return (0 as i32);
}

// source line 874
unsafe extern "C" fn a6xx_rgmu_touch_wakeup(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_rgmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_done: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        rgmu = to_a6xx_rgmu(adreno_dev);
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
            return;
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            break '__lbl_done;
        }
        kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
        ret = a6xx_rgmu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        ret = a6xx_gpu_boot(adreno_dev);
        if (ret) != 0 {
            return;
        }
        kgsl_pwrscale_wake(device);
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
        ((*(device)).pwrctrl).last_stat_updated = ktime_get();
        kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    } // label: done
    mod_timer((((&raw mut (*(device)).idle_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies(adreno_wake_timeout))));
}

// source line 921
unsafe extern "C" fn a6xx_first_boot(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return a6xx_boot(adreno_dev);
    }
    ret = a6xx_ringbuffer_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_microcode_read(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_init(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_rgmu_load_firmware(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    kgsl_pwrctrl_request_state(device, (((2 as i32)) as u32));
    ret = a6xx_rgmu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_gpu_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    adreno_get_bus_counters(adreno_dev);
    adreno_create_profile_buffer(adreno_dev);
    set_bit((0 as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    ((*(device)).pwrscale).devfreq_enabled = ((1 as i32)) != 0;
    ((*(device)).pwrctrl).last_stat_updated = ktime_get();
    kgsl_pwrctrl_set_state(device, (((2 as i32)) as u32));
    return (0 as i32);
}

// source line 984
unsafe extern "C" fn a6xx_rgmu_first_open(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut ret: i32 = a6xx_first_boot(adreno_dev);
    if (ret) != 0 {
        return ret;
    }
    atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
    adreno_active_count_put(adreno_dev);
    return (0 as i32);
}

// source line 1004
unsafe extern "C" fn a6xx_power_off(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_rgmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_no_gx_power: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        rgmu = to_a6xx_rgmu(adreno_dev);
        adreno_suspend_context(device);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((128 as i32)) as u32));
        ret = a6xx_rgmu_oob_set(device, (0 as u32));
        if (ret) != 0 {
            a6xx_rgmu_oob_clear(device, (0 as u32));
            break '__lbl_no_gx_power;
        }
        if a6xx_irq_pending(adreno_dev) {
            a6xx_gmu_oob_clear(device, (0 as u32));
            return ((16 as i32)).wrapping_neg();
        }
        kgsl_pwrscale_update_stats(device);
        adreno_coresight_stop(adreno_dev);
        adreno_perfcounter_save(adreno_dev);
        adreno_irqctrl(adreno_dev, (0 as i32));
        a6xx_rgmu_prepare_stop(device);
        a6xx_rgmu_oob_clear(device, (0 as u32));
    } // label: no_gx_power
    kgsl_regwrite(device, (((15429 as i32)) as u32), (((1 as u64)) as u32));
    adreno_wait_for_halt_ack(device, (15430 as i32), (((1 as u64)) as u32));
    kgsl_pwrctrl_irq(device, ((0 as i32)) != 0);
    a6xx_rgmu_power_off(adreno_dev);
    adreno_set_active_ctxs_null(adreno_dev);
    adreno_dispatcher_stop(adreno_dev);
    adreno_ringbuffer_stop(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    timer_delete_sync((((&raw mut (*(device)).idle_timer)) as *mut timer_list));
    kgsl_pwrscale_sleep(device);
    kgsl_pwrctrl_set_state(device, (((128 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 1077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rgmu_reset(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    a6xx_disable_gpu_irq(adreno_dev);
    a6xx_rgmu_suspend(adreno_dev);
    a6xx_reset_preempt_records(adreno_dev);
    adreno_llcc_slice_deactivate(adreno_dev);
    clear_bit((((1 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    return a6xx_boot(adreno_dev);
}

// source line 1096
unsafe extern "C" fn a6xx_rgmu_active_count_get(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut ret: i32 = (0 as i32);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_104();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((atomic_read((((((&raw mut (*(device)).active_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ret = a6xx_boot(adreno_dev);
    }
    if ((ret) == ((0 as i32))) {
        atomic_inc((((&raw mut (*(device)).active_cnt)) as *mut atomic_t));
        trace_kgsl_active_count(device, ((core::ptr::null_mut::<core::ffi::c_void>()) as u64));
    }
    return ret;
}

// source line 1120
unsafe extern "C" fn a6xx_rgmu_pm_suspend(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_rgmu_device);
    let mut ret: i32 = 0 as i32;
    '__lbl_err: {
        device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
        rgmu = to_a6xx_rgmu(adreno_dev);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            return (0 as i32);
        }
        kgsl_pwrctrl_request_state(device, (((16 as i32)) as u32));
        reinit_completion((((&raw mut (*(device)).halt_gate)) as *mut completion));
        ret = kgsl_active_count_wait(device, (0 as i32), (((300 as i32)) as u64));
        if (ret) != 0 {
            { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Timed out waiting for the active count\n\0".as_ptr()) as *const u8));
 };
            break '__lbl_err;
        }
        ret = adreno_idle(device);
        if (ret) != 0 {
            break '__lbl_err;
        }
        a6xx_power_off(adreno_dev);
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
        adreno_get_gpu_halt(adreno_dev);
        kgsl_pwrctrl_set_state(device, (((16 as i32)) as u32));
        return (0 as i32);
    } // label: err
    adreno_dispatcher_start(device);
    return ret;
    0 as i32
}

// source line 1160
unsafe extern "C" fn a6xx_rgmu_pm_resume(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(rgmu)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"resume invoked without a suspend\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_adreno_a6xx_rgmu_105();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    adreno_put_gpu_halt(adreno_dev);
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*(rgmu)).flags)) as *mut u64)) as *mut u64));
    adreno_dispatcher_start(device);
}

// source line 1184
unsafe extern "C" fn a6xx_rgmu_irq_probe(mut device: *mut kgsl_device) -> i32 {
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) });
    let mut ret: i32 = kgsl_request_irq((*(rgmu)).pdev, ((b"kgsl_oob\0".as_ptr()) as *const u8), Some(a6xx_oob_irq_handler), ((device) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    (*(rgmu)).oob_interrupt_num = ((ret) as u32);
    ret = kgsl_request_irq((*(rgmu)).pdev, ((b"kgsl_rgmu\0".as_ptr()) as *const u8), Some(a6xx_rgmu_irq_handler), ((device) as *mut core::ffi::c_void));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    (*(rgmu)).rgmu_interrupt_num = ((ret) as u32);
    return (0 as i32);
}

// source line 1205
unsafe extern "C" fn a6xx_rgmu_clocks_probe(mut rgmu: *mut a6xx_rgmu_device, mut node: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    ret = devm_clk_bulk_get_all((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device), (((&raw mut (*(rgmu)).clks)) as *mut *mut clk_bulk_data));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (ret))) { break '__kf_loop_1; }
                if (!((strcmp(((*((*(rgmu)).clks).wrapping_offset((i) as isize))).id, ((b"apb_pclk\0".as_ptr()) as *const u8))) != 0)) {
                    ((*((*(rgmu)).clks).wrapping_offset((i) as isize))).clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
                    break '__kf_loop_1;
                }
            }
        }
    }
    (*(rgmu)).num_clks = ret;
    (*(rgmu)).gpu_clk = kgsl_of_clk_by_name((*(rgmu)).clks, ret, ((b"core\0".as_ptr()) as *const u8));
    if (!(!((*(rgmu)).gpu_clk).is_null())) {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"The GPU clock isn't defined\n\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    (*(rgmu)).rgmu_clk = kgsl_of_clk_by_name((*(rgmu)).clks, ret, ((b"gmu\0".as_ptr()) as *const u8));
    if (!(!((*(rgmu)).rgmu_clk).is_null())) {
        { {
}
_dev_err((((((&raw mut (*((*(rgmu)).pdev)).dev)) as *mut device)) as *const device), ((b"The RGMU clock isn't defined\n\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rgmu_device_probe(mut pdev: *mut platform_device, mut chipid: u32, mut gpucore: *const adreno_gpu_core) -> i32 {
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut a6xx_dev: *mut a6xx_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut a6xx_device);
    let mut ret: i32 = 0 as i32;
    a6xx_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (19584u64), (3264 as u32))) as *mut a6xx_device);
    if (!(!(a6xx_dev).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    adreno_dev = (((&raw mut (*(a6xx_dev)).adreno_dev)) as *mut adreno_device);
    (*(adreno_dev)).irq_mask = (((332456898 as i32)) as u32);
    ret = a6xx_probe_common(pdev, adreno_dev, chipid, gpucore);
    if (ret) != 0 {
        return ret;
    }
    ret = adreno_dispatcher_init(adreno_dev);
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
            (*((((&raw mut (*(device)).idle_check_ws)) as *mut work_struct))).func = Some(rgmu_idle_check);
        }
    }
    timer_init_key((((&raw mut (*(device)).idle_timer)) as *mut timer_list), Some(rgmu_idle_timer), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    return (0 as i32);
}

// source line 1288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn a6xx_rgmu_add_to_minidump(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut a6xx_dev: *mut a6xx_device = { {
}
(((((((adreno_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((5024 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut a6xx_device) };
    return kgsl_add_va_to_minidump(((*(adreno_dev)).dev).dev, ((b"kgsl_a6xx_device\0".as_ptr()) as *const u8), ((a6xx_dev) as *mut core::ffi::c_void), (19584u64));
}

// source line 1298
unsafe extern "C" fn a6xx_rgmu_probe(mut device: *mut kgsl_device, mut pdev: *mut platform_device) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut rgmu: *mut a6xx_rgmu_device = to_a6xx_rgmu(adreno_dev);
    let mut ret: i32 = 0 as i32;
    (*(rgmu)).pdev = pdev;
    ret = kgsl_pwrctrl_probe_gdscs(device, pdev);
    if (ret) != 0 {
        return ret;
    }
    ret = a6xx_rgmu_clocks_probe(rgmu, ((*(pdev)).dev).of_node);
    if (ret) != 0 {
        return ret;
    }
    ret = kgsl_regmap_add_region((((&raw mut (*(device)).regmap)) as *mut kgsl_regmap), pdev, ((b"kgsl_rgmu\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_regmap_ops), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Unable to map the RGMU registers\n\0".as_ptr()) as *const u8));
 };
        return ret;
    }
    ret = a6xx_rgmu_irq_probe(device);
    if (ret) != 0 {
        return ret;
    }
    if ((((*((*({ {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) })).gpucore)).features) & ((64 as u64)))) != 0 {
        (*(rgmu)).idle_level = (((3 as i32)) as u32);
        (*(adreno_dev)).ifpc_hyst = (((5760 as u64)) as u32);
        (*(adreno_dev)).ifpc_hyst_floor = (((3840 as u64)) as u32);
    } else {
        (*(rgmu)).idle_level = (0 as u32);
    }
    set_bit((((4 as i32)) as i64), (((((&raw mut ((*(device)).gmu_core).flags)) as *mut u64)) as *mut u64));
    ((*(device)).gmu_core).dev_ops = (((&raw const (a6xx_rgmudev))) as *const gmu_dev_ops);
    return (0 as i32);
}

// source line 1344
unsafe extern "C" fn a6xx_rgmu_remove(mut device: *mut kgsl_device) {
    memset((((((&raw mut (*(device)).gmu_core)) as *mut gmu_core_device)) as *mut core::ffi::c_void), (0 as i32), (48u64));
}

// source line 1350
unsafe extern "C" fn a6xx_rgmu_bind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    return a6xx_rgmu_probe(device, { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) });
}

// source line 1357
unsafe extern "C" fn a6xx_rgmu_unbind(mut dev: *mut device, mut master: *mut device, mut data: *mut core::ffi::c_void) {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((master) as *const device))) as *mut kgsl_device);
    a6xx_rgmu_remove(device);
}

// source line 1370
unsafe extern "C" fn a6xx_rgmu_probe_dev(mut pdev: *mut platform_device) -> i32 {
    return component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (a6xx_rgmu_component_ops))) as *const component_ops));
}

// source line 1375
unsafe extern "C" fn a6xx_rgmu_remove_dev(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (a6xx_rgmu_component_ops))) as *const component_ops));
}

