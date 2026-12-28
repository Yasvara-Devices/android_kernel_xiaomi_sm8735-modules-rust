// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_pwrscale
// Source: qcom/opensource/graphics-kernel/kgsl_pwrscale.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_kgsl_t9_trace_kgsl_pwrstats"]
    fn trace_kgsl_pwrstats(device: *mut kgsl_device, time: i64, pstats: *mut kgsl_power_stats, ctxt_count: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut adreno_tz_data: devfreq_msm_adreno_tz_data = unsafe { { let mut __init: devfreq_msm_adreno_tz_data = core::mem::zeroed();
__init.bus.max = (((350 as i32)) as u32);
__init.bus.floating = ((1 as i32)) != 0;
__init.mod_percent = (((100 as i32)) as u32);
__init } };
    pub static mut last_xstats: xstats = unsafe { core::mem::zeroed() };
    pub static mut last_status: devfreq_dev_status = unsafe { { let mut __init: devfreq_dev_status = core::mem::zeroed();
__init.private_data = (((((&raw mut (last_xstats))) as *mut xstats)) as *mut core::ffi::c_void);
__init } };
}
use __globals::adreno_tz_data;
use __globals::last_xstats;
use __globals::last_status;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_fast_bus_hint(mut on: bool) {
    (adreno_tz_data).fast_bus_hint = on;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_sleep(mut device: *mut kgsl_device) {
    if (!(((*(device)).pwrscale).enabled)) {
        return;
    }
    queue_work(((*(device)).pwrscale).devfreq_wq, (((&raw mut ((*(device)).pwrscale).devfreq_suspend_ws)) as *mut work_struct));
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_wake(mut device: *mut kgsl_device) {
    let mut stats: kgsl_power_stats = core::mem::zeroed::<kgsl_power_stats>();
    let mut psc: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if (!(((*(device)).pwrscale).enabled)) {
        return;
    }
    memset((((((&raw mut (*(psc)).accum_stats)) as *mut kgsl_power_stats)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    memset((((((&raw mut (last_xstats))) as *mut xstats)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (((*((*(device)).ftbl)).power_stats).unwrap_unchecked())(device, (((&raw mut (stats))) as *mut kgsl_power_stats));
    (*(psc)).time = ktime_get();
    (*(psc)).next_governor_call = ktime_add_us((*(psc)).time, (((10000 as i32)) as u64));
    queue_work((*(psc)).devfreq_wq, (((&raw mut (*(psc)).devfreq_resume_ws)) as *mut work_struct));
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_update_stats(mut device: *mut kgsl_device) {
    let mut pwrctrl: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut psc: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrscale_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if (!((*(psc)).enabled)) {
        return;
    }
    if (((*(device)).state) == ((((2 as i32)) as u32))) {
        let mut stats: kgsl_power_stats = core::mem::zeroed::<kgsl_power_stats>();
        let mut cur_time: i64 = ktime_get();
        (((*((*(device)).ftbl)).power_stats).unwrap_unchecked())(device, (((&raw mut (stats))) as *mut kgsl_power_stats));
        { let __lp = ((&raw mut (((*(device)).pwrscale).accum_stats).busy_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((stats).busy_time); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (((*(device)).pwrscale).accum_stats).ram_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((stats).ram_time); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (((*(device)).pwrscale).accum_stats).ram_wait)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((stats).ram_wait); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(pwrctrl)).clock_times)) as *mut u64)).wrapping_offset(((*(pwrctrl)).active_pwrlevel) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((stats).busy_time); *__lp = __nv; __nv };
        if ((*(pwrctrl)).thermal_pwrlevel) != 0 {
            { let __lp = ((&raw mut (*(pwrctrl)).thermal_time)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((stats).busy_time); *__lp = __nv; __nv };
        }
        { let __lp = ((((((&raw mut (*(pwrctrl)).time_in_pwrlevel)) as *mut u64)).wrapping_offset(((*(pwrctrl)).active_pwrlevel) as isize))) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((ktime_us_delta(cur_time, (*(pwrctrl)).last_stat_updated)) as u64)); *__lp = __nv; __nv };
        (*(pwrctrl)).last_stat_updated = cur_time;
    }
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_update(mut device: *mut kgsl_device) {
    let mut t: i64 = 0 as i64;
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrscale_21();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if (!((*(pwrscale)).enabled)) {
        return;
    }
    t = ktime_get();
    if ((ktime_compare(t, (*(pwrscale)).next_governor_call)) < ((0 as i32))) {
        return;
    }
    (*(pwrscale)).next_governor_call = ktime_add_us(t, (((10000 as i32)) as u64));
    if (((*(device)).state) != ((((128 as i32)) as u32))) {
        kthread_queue_work((*(pwrscale)).devfreq_notify_worker, (((&raw mut (*(pwrscale)).devfreq_notify_work)) as *mut kthread_work));
    }
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_disable(mut device: *mut kgsl_device, mut turbo: bool) {
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrscale_22();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if !(((*(device)).pwrscale).devfreqptr).is_null() {
        queue_work(((*(device)).pwrscale).devfreq_wq, (((&raw mut ((*(device)).pwrscale).devfreq_suspend_ws)) as *mut work_struct));
    }
    ((*(device)).pwrscale).enabled = ((0 as i32)) != 0;
    if turbo {
        kgsl_pwrctrl_pwrlevel_change(device, (0 as u32));
    }
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_enable(mut device: *mut kgsl_device) {
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(mutex_is_locked((((&raw mut (*(device)).mutex)) as *mut mutex))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrscale_23();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if !(((*(device)).pwrscale).devfreqptr).is_null() {
        queue_work(((*(device)).pwrscale).devfreq_wq, (((&raw mut ((*(device)).pwrscale).devfreq_resume_ws)) as *mut work_struct));
        ((*(device)).pwrscale).enabled = ((1 as i32)) != 0;
    } else {
        kgsl_pwrctrl_pwrlevel_change(device, ((*(device)).pwrctrl).default_pwrlevel);
        ((*(device)).pwrscale).enabled = ((0 as i32)) != 0;
    }
}

// source line 218
unsafe extern "C" fn kgsl_devfreq_target(mut dev: *mut device, mut freq: *mut u64, mut flags: u32) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut level: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut cur_freq: u64 = 0 as u64;
    let mut rec_freq: u64 = 0 as u64;
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if ((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((freq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(pwrscale)).devfreq_enabled)) {
        if (!((*(pwrscale)).enabled)) {
            return (0 as i32);
        }
        return ((71 as i32)).wrapping_neg();
    }
    pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    rec_freq = (*(freq));
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    cur_freq = kgsl_pwrctrl_active_freq(pwr);
    level = (((*(pwr)).active_pwrlevel) as i32);
    if ((rec_freq) != (cur_freq)) {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
                if ((rec_freq) == (((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as u64))) {
                    level = ((i) as i32);
                    break '__kf_loop_1;
                }
            }
        }
        if ((((level) as u32)) != ((*(pwr)).active_pwrlevel)) {
            kgsl_pwrctrl_pwrlevel_change(device, ((level) as u32));
        }
    }
    (*(freq)) = kgsl_pwrctrl_active_freq(pwr);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 278
unsafe extern "C" fn kgsl_devfreq_get_dev_status(mut dev: *mut device, mut stat: *mut devfreq_dev_status) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwrctrl: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut pwrscale: *mut kgsl_pwrscale = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrscale);
    let mut tmp1: i64 = 0 as i64;
    let mut tmp2: i64 = 0 as i64;
    if ((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((stat) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut devfreq_dev_status))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(device)).pwrscale).devfreq_enabled)) {
        return ((71 as i32)).wrapping_neg();
    }
    pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    tmp1 = ktime_get();
    kgsl_pwrscale_update_stats(device);
    tmp2 = ktime_get();
    (*(stat)).total_time = ((ktime_us_delta(tmp2, (*(pwrscale)).time)) as u64);
    (*(pwrscale)).time = tmp1;
    (*(stat)).busy_time = ((*(pwrscale)).accum_stats).busy_time;
    (*(stat)).current_frequency = kgsl_pwrctrl_active_freq((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl));
    (*(stat)).private_data = (((((&raw mut (*(device)).active_context_count)) as *mut i32)) as *mut core::ffi::c_void);
    if (*(pwrctrl)).bus_control {
        let mut pwrlevel: *mut kgsl_pwrlevel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrlevel);
        let mut last_b: *mut xstats = (((last_status).private_data) as *mut xstats);
        (last_status).total_time = (*(stat)).total_time;
        (last_status).busy_time = (*(stat)).busy_time;
        (last_status).current_frequency = (*(stat)).current_frequency;
        (*(last_b)).ram_time = (((*(device)).pwrscale).accum_stats).ram_time;
        (*(last_b)).ram_wait = (((*(device)).pwrscale).accum_stats).ram_wait;
        (*(last_b)).buslevel = ((((*(device)).pwrctrl).cur_dcvs_buslevel) as i32);
        pwrlevel = (((((((&raw mut (*(pwrctrl)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwrctrl)).min_pwrlevel) as isize))) as *mut kgsl_pwrlevel);
        (*(last_b)).gpu_minfreq = (((*(pwrlevel)).gpu_freq) as u64);
    }
    kgsl_pwrctrl_busy_time(device, (*(stat)).total_time, (*(stat)).busy_time);
    trace_kgsl_pwrstats(device, (((*(stat)).total_time) as i64), (((&raw mut (*(pwrscale)).accum_stats)) as *mut kgsl_power_stats), (((*(device)).active_context_count) as u32));
    memset((((((&raw mut (*(pwrscale)).accum_stats)) as *mut kgsl_power_stats)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 356
unsafe extern "C" fn kgsl_devfreq_get_cur_freq(mut dev: *mut device, mut freq: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if ((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((freq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*(pwrscale)).devfreq_enabled)) {
        if (!((*(pwrscale)).enabled)) {
            return (0 as i32);
        }
        return ((71 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    (*(freq)) = kgsl_pwrctrl_active_freq((((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl));
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 395
unsafe extern "C" fn kgsl_busmon_get_dev_status(mut dev: *mut device, mut stat: *mut devfreq_dev_status) -> i32 {
    let mut b: *mut xstats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xstats);
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    if (!(((*(device)).pwrscale).devfreq_enabled)) {
        return ((71 as i32)).wrapping_neg();
    }
    (*(stat)).total_time = (last_status).total_time;
    (*(stat)).busy_time = (last_status).busy_time;
    (*(stat)).current_frequency = (last_status).current_frequency;
    if !((*(stat)).private_data).is_null() {
        let mut last_b: *mut xstats = (((last_status).private_data) as *mut xstats);
        b = (((*(stat)).private_data) as *mut xstats);
        (*(b)).ram_time = (*(last_b)).ram_time;
        (*(b)).ram_wait = (*(last_b)).ram_wait;
        (*(b)).buslevel = (*(last_b)).buslevel;
        (*(b)).gpu_minfreq = (*(last_b)).gpu_minfreq;
    }
    return (0 as i32);
}

// source line 420
unsafe extern "C" fn _read_hint(mut flags: u32) -> i32 {
    match ((flags) as i128) {
        1 => '__kf_sw_1: {
            return (1 as i32);
        },
        2 => '__kf_sw_1: {
            return (2 as i32);
        },
        4 => '__kf_sw_1: {
            return ((1 as i32)).wrapping_neg();
        },
        _ => '__kf_sw_1: {
            return (0 as i32);
        },
    }
    0 as i32
}

// source line 442
unsafe extern "C" fn kgsl_busmon_target(mut dev: *mut device, mut freq: *mut u64, mut flags: u32) -> i32 {
    let mut device: *mut kgsl_device = ((dev_get_drvdata(((dev) as *const device))) as *mut kgsl_device);
    let mut pwr: *mut kgsl_pwrctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrctrl);
    let mut pwr_level: *mut kgsl_pwrlevel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrlevel);
    let mut level: i32 = 0 as i32;
    let mut b: i32 = 0 as i32;
    let mut bus_flag: u32 = 0 as u32;
    let mut ab_mbytes: u64 = 0 as u64;
    if ((device) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device))) {
        return ((19 as i32)).wrapping_neg();
    }
    if ((freq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(device)).pwrscale).enabled)) {
        return (0 as i32);
    }
    if (!(((*(device)).pwrscale).devfreq_enabled)) {
        return ((71 as i32)).wrapping_neg();
    }
    pwr = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    if (!((*(pwr)).bus_control)) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    level = (((*(pwr)).active_pwrlevel) as i32);
    pwr_level = (((((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((level) as isize))) as *mut kgsl_pwrlevel);
    bus_flag = (((*(device)).pwrscale).bus_profile).flag;
    (((*(device)).pwrscale).bus_profile).flag = (0 as u32);
    ab_mbytes = (((*(device)).pwrscale).bus_profile).ab_mbytes;
    if (((((*(pwr_level)).gpu_freq) as u64)) != ((*(freq)))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return (0 as i32);
    }
    b = (*(pwr)).bus_mod;
    { let __lp = ((&raw mut (*(pwr)).bus_mod)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(_read_hint(bus_flag)); *__lp = __nv; __nv };
    if (((((*(pwr_level)).bus_freq).wrapping_add((((*(pwr)).bus_mod) as u32)))) < ((*(pwr_level)).bus_min)) {
        (*(pwr)).bus_mod = ((((((*(pwr_level)).bus_freq).wrapping_sub((*(pwr_level)).bus_min))).wrapping_neg()) as i32);
    } else {
        if (((((*(pwr_level)).bus_freq).wrapping_add((((*(pwr)).bus_mod) as u32)))) > ((*(pwr_level)).bus_max)) {
            (*(pwr)).bus_mod = (((((*(pwr_level)).bus_max).wrapping_sub((*(pwr_level)).bus_freq))) as i32);
        }
    }
    if (((((*(pwr)).bus_mod) != (b))) || ((((*(pwr)).bus_ab_mbytes) != (ab_mbytes)))) {
        (*(pwr)).bus_percent_ab = (((((*(device)).pwrscale).bus_profile).percent_ab) as u32);
        if (((((((*(pwr)).thermal_pwrlevel) != ((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))))) && ((((*(pwr)).pmqos_max_pwrlevel) != ((((*(pwr)).num_pwrlevels).wrapping_sub((((1 as i32)) as u32)))))))) || ((((*(pwr)).num_pwrlevels) == ((((1 as i32)) as u32))))) {
            (*(pwr)).bus_ab_mbytes = ab_mbytes;
        } else {
            (*(pwr)).bus_ab_mbytes = (0 as u64);
        }
        kgsl_bus_update(device, (((1 as i32)) as u32));
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 515
unsafe extern "C" fn kgsl_busmon_get_cur_freq(mut dev: *mut device, mut freq: *mut u64) -> i32 {
    return (0 as i32);
}

// source line 520
unsafe extern "C" fn busmon_dev_release(mut dev: *mut device) {
}

// source line 524
unsafe extern "C" fn pwrscale_busmon_create(mut device: *mut kgsl_device, mut pdev: *mut platform_device, mut table: *mut u64) {
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    let mut dev: *mut device = (((&raw mut (*(pwrscale)).busmondev)) as *mut device);
    let mut bus_profile: *mut msm_busmon_extended_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_busmon_extended_profile);
    let mut bus_devfreq: *mut devfreq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut devfreq);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    bus_profile = (((&raw mut (*(pwrscale)).bus_profile)) as *mut msm_busmon_extended_profile);
    (*(bus_profile)).private_data = (((&raw mut (adreno_tz_data))) as *mut devfreq_msm_adreno_tz_data);
    ((*(bus_profile)).profile).target = Some(kgsl_busmon_target);
    ((*(bus_profile)).profile).get_dev_status = Some(kgsl_busmon_get_dev_status);
    ((*(bus_profile)).profile).get_cur_freq = Some(kgsl_busmon_get_cur_freq);
    ((*(bus_profile)).profile).max_state = (*(pwr)).num_pwrlevels;
    ((*(bus_profile)).profile).freq_table = table;
    (*(dev)).parent = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(dev)).release = Some(busmon_dev_release);
    dev_set_name(dev, ((b"kgsl-busmon\0".as_ptr()) as *const u8));
    dev_set_drvdata(dev, ((device) as *mut core::ffi::c_void));
    if (device_register(dev)) != 0 {
        put_device(dev);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) != 0)) {
                continue '__kf_loop_1;
            }
            dev_pm_opp_add(dev, ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as u64), (0 as u64));
        }
    }
    ret = devfreq_gpubw_init();
    if (ret) != 0 {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Failed to add busmon governor: %d\n\0".as_ptr()) as *const u8), ret);
 };
        dev_pm_opp_remove_all_dynamic(dev);
        device_unregister(dev);
        return;
    }
    bus_devfreq = devfreq_add_device(dev, (((&raw mut ((*(pwrscale)).bus_profile).profile)) as *mut devfreq_dev_profile), ((b"gpubw_mon\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if IS_ERR_OR_NULL(((bus_devfreq) as *const core::ffi::c_void)) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"Bus scaling not enabled\n\0".as_ptr()) as *const u8));
 };
        devfreq_gpubw_exit();
        dev_pm_opp_remove_all_dynamic(dev);
        device_unregister(dev);
        return;
    }
    (*(pwrscale)).bus_devfreq = bus_devfreq;
}

// source line 584
unsafe extern "C" fn pwrscale_of_get_ca_target_pwrlevel(mut device: *mut kgsl_device, mut node: *mut device_node) {
    let mut pwrlevel: u32 = (((1 as i32)) as u32);
    of_property_read_u32(((node) as *const device_node), ((b"qcom,ca-target-pwrlevel\0".as_ptr()) as *const u8), (((&raw mut (pwrlevel))) as *mut u32));
    if ((pwrlevel) >= (((*(device)).pwrctrl).num_pwrlevels)) {
        pwrlevel = (((1 as i32)) as u32);
    }
    ((*(device)).pwrscale).ctxt_aware_target_pwrlevel = pwrlevel;
}

// source line 598
unsafe extern "C" fn pwrscale_of_ca_aware(mut device: *mut kgsl_device) {
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    let mut parent: *mut device_node = ((*((*(device)).pdev)).dev).of_node;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut child: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    (*(pwrscale)).ctxt_aware_enable = of_property_read_bool(((parent) as *const device_node), ((b"qcom,enable-ca-jump\0".as_ptr()) as *const u8));
    if (!((*(pwrscale)).ctxt_aware_enable)) {
        return;
    }
    (*(pwrscale)).ctxt_aware_busy_penalty = (((12000 as i32)) as u32);
    of_property_read_u32(((parent) as *const device_node), ((b"qcom,ca-busy-penalty\0".as_ptr()) as *const u8), (((&raw mut (*(pwrscale)).ctxt_aware_busy_penalty)) as *mut u32));
    (*(pwrscale)).ctxt_aware_target_pwrlevel = (((1 as i32)) as u32);
    node = of_find_node_by_name(parent, ((b"qcom,gpu-pwrlevel-bins\0".as_ptr()) as *const u8));
    if ((node) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node))) {
        pwrscale_of_get_ca_target_pwrlevel(device, parent);
        return;
    }
    {
        child = of_get_next_child(((node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_child(((node) as *const device_node), child); child = __v; __v }; }
            if !(((child) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
            let mut bin: u32 = 0 as u32;
            if (of_property_read_u32(((child) as *const device_node), ((b"qcom,speed-bin\0".as_ptr()) as *const u8), (((&raw mut (bin))) as *mut u32))) != 0 {
                continue '__kf_loop_1;
            }
            if ((bin) == ((*(device)).speed_bin)) {
                pwrscale_of_get_ca_target_pwrlevel(device, child);
                of_node_put(child);
                break '__kf_loop_1;
            }
        }
    }
    of_node_put(node);
}

// source line 639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_init(mut device: *mut kgsl_device, mut pdev: *mut platform_device, mut governor: *const u8) -> i32 {
    let mut pwrscale: *mut kgsl_pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    let mut devfreq: *mut devfreq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut devfreq);
    let mut gpu_profile: *mut msm_adreno_extended_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_adreno_extended_profile);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    gpu_profile = (((&raw mut (*(pwrscale)).gpu_profile)) as *mut msm_adreno_extended_profile);
    (*(gpu_profile)).private_data = (((&raw mut (adreno_tz_data))) as *mut devfreq_msm_adreno_tz_data);
    ((*(gpu_profile)).profile).target = Some(kgsl_devfreq_target);
    ((*(gpu_profile)).profile).get_dev_status = Some(kgsl_devfreq_get_dev_status);
    ((*(gpu_profile)).profile).get_cur_freq = Some(kgsl_devfreq_get_cur_freq);
    ((*(gpu_profile)).profile).initial_freq = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset(((*(pwr)).default_pwrlevel) as isize))).gpu_freq) as u64);
    ((*(gpu_profile)).profile).polling_ms = (((10 as i32)) as u32);
    pwrscale_of_ca_aware(device);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pwr)).num_pwrlevels))) { break '__kf_loop_1; }
            (*((((&raw mut (*(pwrscale)).freq_table)) as *mut u64)).wrapping_offset((i) as isize)) = ((((*((((&raw mut (*(pwr)).pwrlevels)) as *mut kgsl_pwrlevel)).wrapping_offset((i) as isize))).gpu_freq) as u64);
        }
    }
    ((*(gpu_profile)).profile).max_state = (*(pwr)).num_pwrlevels;
    ((*(gpu_profile)).profile).freq_table = (((&raw mut (*(pwrscale)).freq_table)) as *mut u64);
    if ((((*(gpu_profile)).profile).max_state) == ((((1 as i32)) as u32))) {
        governor = ((b"performance\0".as_ptr()) as *const u8);
    }
    (adreno_tz_data).disable_busy_time_burst = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,disable-busy-time-burst\0".as_ptr()) as *const u8));
    if (*(pwrscale)).ctxt_aware_enable {
        (adreno_tz_data).ctxt_aware_enable = (*(pwrscale)).ctxt_aware_enable;
        ((adreno_tz_data).bin).ctxt_aware_target_pwrlevel = (*(pwrscale)).ctxt_aware_target_pwrlevel;
        ((adreno_tz_data).bin).ctxt_aware_busy_penalty = (*(pwrscale)).ctxt_aware_busy_penalty;
    }
    if (*(pwr)).bus_control {
        ((adreno_tz_data).bus).num = (((*(pwr)).ddr_table_count) as u32);
        ((adreno_tz_data).bus).ib_kbps = (*(pwr)).ddr_table;
        ((adreno_tz_data).bus).width = (*(pwr)).bus_width;
        if (!((kgsl_of_property_read_ddrtype(((*((*(device)).pdev)).dev).of_node, ((b"qcom,bus-accesses\0".as_ptr()) as *const u8), (((&raw mut ((adreno_tz_data).bus).max)) as *mut u32))) != 0)) {
            ((adreno_tz_data).bus).floating = ((0 as i32)) != 0;
        }
    }
    (*(pwrscale)).devfreq_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262158 as i32)) as u32), (1 as i32), ((b"kgsl_devfreq_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((262158 as i32)) as u32), (1 as i32), ((b"kgsl_devfreq_wq\0".as_ptr()) as *mut u8));
}
_res } };
    if (!(!((*(pwrscale)).devfreq_wq).is_null())) {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to allocate kgsl devfreq workqueue\n\0".as_ptr()) as *const u8));
 };
        ((*(device)).pwrscale).enabled = ((0 as i32)) != 0;
        return ((12 as i32)).wrapping_neg();
    }
    (*(pwrscale)).devfreq_notify_worker = kthread_create_worker_on_node((0 as u32), ((1 as i32)).wrapping_neg(), ((b"kgsl_devfreq_notifier\0".as_ptr()) as *mut u8));
    if __kforge_is_err((((*(pwrscale)).devfreq_notify_worker) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(pwrscale)).devfreq_notify_worker) as *const core::ffi::c_void))) as i32);
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to create devfreq notify worker ret: %d\n\0".as_ptr()) as *const u8), ret);
 };
        return ret;
    }
    ret = msm_adreno_tz_init();
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to add adreno tz governor: %d\n\0".as_ptr()) as *const u8), ret);
 };
        ((*(device)).pwrscale).enabled = ((0 as i32)) != 0;
        return ret;
    }
    devfreq = devfreq_add_device((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw mut (*(gpu_profile)).profile)) as *mut devfreq_dev_profile), governor, (((((&raw mut (adreno_tz_data))) as *mut devfreq_msm_adreno_tz_data)) as *mut core::ffi::c_void));
    if IS_ERR_OR_NULL(((devfreq) as *const core::ffi::c_void)) {
        ((*(device)).pwrscale).enabled = ((0 as i32)) != 0;
        msm_adreno_tz_exit();
        return (((if (((__kforge_is_err(((devfreq) as *const core::ffi::c_void))) as i32)) != 0 { __kforge_ptr_err(((devfreq) as *const core::ffi::c_void)) } else { ((((22 as i32)).wrapping_neg()) as i64) })) as i32);
    }
    (*(pwrscale)).enabled = ((1 as i32)) != 0;
    (*(pwrscale)).devfreqptr = devfreq;
    if (((adreno_tz_data).bus).num) != 0 {
        pwrscale_busmon_create(device, pdev, (((&raw mut (*(pwrscale)).freq_table)) as *mut u64));
    }
    { let mut __ret_warn_on: i32 = (((!((!((sysfs_create_link((((&raw mut (*((*(device)).dev)).kobj)) as *mut kobject), (((&raw mut ((*(devfreq)).dev).kobj)) as *mut kobject), ((b"devfreq\0".as_ptr()) as *const u8))) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_pwrscale_24();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(pwrscale)).devfreq_suspend_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(pwrscale)).devfreq_suspend_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwrscale)).devfreq_suspend_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(pwrscale)).devfreq_suspend_ws)) as *mut work_struct))).func = Some(do_devfreq_suspend);
        }
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(pwrscale)).devfreq_resume_ws)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(pwrscale)).devfreq_resume_ws)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwrscale)).devfreq_resume_ws)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(pwrscale)).devfreq_resume_ws)) as *mut work_struct))).func = Some(do_devfreq_resume);
        }
    }
    {
        memset((((((&raw mut (*(pwrscale)).devfreq_notify_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(pwrscale)).devfreq_notify_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(pwrscale)).devfreq_notify_work)) as *mut kthread_work))).func = Some(do_devfreq_notify);
    }
    sched_set_fifo((*((*(pwrscale)).devfreq_notify_worker)).task);
    (*(pwrscale)).next_governor_call = ktime_add_us(ktime_get(), (((10000 as i32)) as u64));
    return (0 as i32);
}

// source line 759
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pwrscale_close(mut device: *mut kgsl_device) {
    let mut pwrscale: *mut kgsl_pwrscale = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pwrscale);
    let mut pwr: *mut kgsl_pwrctrl = (((&raw mut (*(device)).pwrctrl)) as *mut kgsl_pwrctrl);
    pwrscale = (((&raw mut (*(device)).pwrscale)) as *mut kgsl_pwrscale);
    if !((*(pwrscale)).bus_devfreq).is_null() {
        devfreq_remove_device((*(pwrscale)).bus_devfreq);
        (*(pwrscale)).bus_devfreq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut devfreq);
        devfreq_gpubw_exit();
        dev_pm_opp_remove_all_dynamic((((&raw mut (*(pwrscale)).busmondev)) as *mut device));
        device_unregister((((&raw mut (*(pwrscale)).busmondev)) as *mut device));
    }
    if (!(!((*(pwrscale)).devfreqptr).is_null())) {
        return;
    }
    if (!(IS_ERR_OR_NULL((((*(pwrscale)).devfreq_notify_worker) as *const core::ffi::c_void)))) {
        kthread_destroy_worker((*(pwrscale)).devfreq_notify_worker);
    }
    if !((*(pwrscale)).devfreq_wq).is_null() {
        { let mut _wq: *mut workqueue_struct = (*(pwrscale)).devfreq_wq;
__flush_workqueue(_wq);
 };
        destroy_workqueue((*(pwrscale)).devfreq_wq);
        (*(pwrscale)).devfreq_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    devfreq_remove_device(((*(device)).pwrscale).devfreqptr);
    ((*(device)).pwrscale).devfreqptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut devfreq);
    msm_adreno_tz_exit();
}

// source line 792
unsafe extern "C" fn do_devfreq_suspend(mut work: *mut work_struct) {
    let mut pwrscale: *mut kgsl_pwrscale = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((496 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pwrscale) };
    devfreq_suspend_device((*(pwrscale)).devfreqptr);
    devfreq_suspend_device((*(pwrscale)).bus_devfreq);
}

// source line 801
unsafe extern "C" fn do_devfreq_resume(mut work: *mut work_struct) {
    let mut pwrscale: *mut kgsl_pwrscale = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((528 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pwrscale) };
    devfreq_resume_device((*(pwrscale)).devfreqptr);
    devfreq_resume_device((*(pwrscale)).bus_devfreq);
}

// source line 810
unsafe extern "C" fn do_devfreq_notify(mut work: *mut kthread_work) {
    let mut pwrscale: *mut kgsl_pwrscale = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((568 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pwrscale) };
    mutex_lock((((&raw mut (*((*(pwrscale)).devfreqptr)).lock)) as *mut mutex));
    update_devfreq((*(pwrscale)).devfreqptr);
    mutex_unlock((((&raw mut (*((*(pwrscale)).devfreqptr)).lock)) as *mut mutex));
    if !((*(pwrscale)).bus_devfreq).is_null() {
        mutex_lock((((&raw mut (*((*(pwrscale)).bus_devfreq)).lock)) as *mut mutex));
        update_devfreq((*(pwrscale)).bus_devfreq);
        mutex_unlock((((&raw mut (*((*(pwrscale)).bus_devfreq)).lock)) as *mut mutex));
    }
}

