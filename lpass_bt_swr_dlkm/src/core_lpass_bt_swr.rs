// ===========================================================================
// LAYER 1: Module Core Logic — lpass_bt_swr
// Source: qcom/opensource/audio-kernel/asoc/codecs/lpass-bt-swr.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut lpass_bt_priv: *mut lpass_bt_swr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv);
    pub static lpass_bt_swr_ssr_ops: snd_event_ops = unsafe { { let mut __init: snd_event_ops = core::mem::zeroed();
__init.enable = Some(lpass_bt_swr_ssr_enable);
__init.disable = Some(lpass_bt_swr_ssr_disable);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static lpass_bt_swr_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 108u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 97u8;
__init[0].compatible[8] = 115u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 45u8;
__init[0].compatible[11] = 98u8;
__init[0].compatible[12] = 116u8;
__init[0].compatible[13] = 45u8;
__init[0].compatible[14] = 115u8;
__init[0].compatible[15] = 119u8;
__init[0].compatible[16] = 114u8;
__init } };
    pub static lpass_bt_swr_pm_ops: dev_pm_ops = unsafe { { let mut __init: dev_pm_ops = core::mem::zeroed();
__init.suspend = Some(pm_runtime_force_suspend);
__init.resume = Some(pm_runtime_force_resume);
__init.freeze = Some(pm_runtime_force_suspend);
__init.thaw = Some(pm_runtime_force_resume);
__init.poweroff = Some(pm_runtime_force_suspend);
__init.restore = Some(pm_runtime_force_resume);
__init.runtime_suspend = Some(lpass_bt_swr_runtime_suspend);
__init.runtime_resume = Some(lpass_bt_swr_runtime_resume);
__init.runtime_idle = (Option::<unsafe extern "C" fn(*mut device) -> i32>::None);
__init } };
    pub static mut lpass_bt_swr_drv: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.driver.name = ((b"lpass-bt-swr\0".as_ptr()) as *const u8);
__init.driver.pm = (((&raw const (lpass_bt_swr_pm_ops))) as *const dev_pm_ops);
__init.driver.of_match_table = (((&raw const (lpass_bt_swr_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init.probe = Some(lpass_bt_swr_probe);
__init.remove = Some(lpass_bt_swr_remove);
__init } };
}
use __globals::lpass_bt_priv;
use __globals::lpass_bt_swr_ssr_ops;
use __globals::lpass_bt_swr_dt_match;
use __globals::lpass_bt_swr_pm_ops;
use __globals::lpass_bt_swr_drv;

core::arch::global_asm!(".globl __mod_device_table__kmod_lpass_bt_swr_dlkm__of__lpass_bt_swr_dt_match\n.set __mod_device_table__kmod_lpass_bt_swr_dlkm__of__lpass_bt_swr_dt_match, lpass_bt_swr_dt_match\n.type __mod_device_table__kmod_lpass_bt_swr_dlkm__of__lpass_bt_swr_dt_match, %object\n.size __mod_device_table__kmod_lpass_bt_swr_dlkm__of__lpass_bt_swr_dt_match, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, lpass_bt_swr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, lpass_bt_swr_exit");

// source line 83
unsafe extern "C" fn lpass_bt_swr_add_child_devices(mut work: *mut work_struct) {
    let mut r#priv: *mut lpass_bt_swr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut swr_ctrl_data: *mut lpass_bt_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_ctrl_data);
    let mut temp: *mut lpass_bt_swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_ctrl_data);
    let mut ret: i32 = 0 as i32;
    let mut count: u16 = 0 as u16;
    let mut ctrl_num: u16 = 0 as u16;
    let mut platdata: *mut lpass_bt_swr_ctrl_platform_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_ctrl_platform_data);
    let mut plat_dev_name: [u8; 80] = core::mem::zeroed::<[u8; 80]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_pdev_add: {
        swr_ctrl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_ctrl_data);
        count = (0 as u16);
        ctrl_num = (0 as u16);
        r#priv = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((200 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut lpass_bt_swr_priv) };
        if (!(!(r#priv).is_null())) {
            { {
}
_printk(((b"\x013%s: Memory for priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_add_child_devices\0".as_ptr()) as *const u8)) };
            return;
        }
        if (((!(!((*(r#priv)).dev).is_null()))) || ((!(!((*((*(r#priv)).dev)).of_node).is_null())))) {
            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: DT node for priv does not exist\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_add_child_devices\0".as_ptr()) as *const u8));
 };
            return;
        }
        platdata = (((&raw mut (*(r#priv)).swr_plat_data)) as *mut lpass_bt_swr_ctrl_platform_data);
        (*(r#priv)).child_count = (0 as i32);
        {
            node = of_get_next_available_child((((*((*(r#priv)).dev)).of_node) as *const device_node), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node));
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut device_node = of_get_next_available_child((((*((*(r#priv)).dev)).of_node) as *const device_node), node); node = __v; __v }; }
                if !(((node) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node)))) { break '__kf_loop_1; }
                if ((strnstr((*(node)).name, ((b"bt_swr_mstr\0".as_ptr()) as *const u8), strlen(((b"bt_swr_mstr\0".as_ptr()) as *const u8)))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    sized_strscpy((((&raw mut (plat_dev_name))) as *mut u8), ((b"bt_swr_mstr\0".as_ptr()) as *const u8), (((79 as i32)) as u64));
                } else {
                    continue '__kf_loop_1;
                }
                pdev = platform_device_alloc((((((&raw mut (plat_dev_name))) as *mut u8)) as *const u8), ((1 as i32)).wrapping_neg());
                if (!(!(pdev).is_null())) {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: pdev memory alloc failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_add_child_devices\0".as_ptr()) as *const u8));
 };
                    ret = ((12 as i32)).wrapping_neg();
                    return;
                }
                ((*(pdev)).dev).parent = (*(r#priv)).dev;
                ((*(pdev)).dev).of_node = node;
                ret = platform_device_add_data(pdev, ((platdata) as *const core::ffi::c_void), (56u64));
                if (ret) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: cannot add plat data ctrl:%d\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_add_child_devices\0".as_ptr()) as *const u8), ((ctrl_num) as i32));
 };
                    break '__lbl_fail_pdev_add;
                }
                temp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof(((swr_ctrl_data) as *const core::ffi::c_void), ((((((((ctrl_num) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof(((swr_ctrl_data) as *const core::ffi::c_void), ((((((((ctrl_num) as i32)).wrapping_add((1 as i32)))) as u64)).wrapping_mul((8u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut lpass_bt_swr_ctrl_data);
                if (!(!(temp).is_null())) {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"out of memory\n\0".as_ptr()) as *const u8));
 };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_pdev_add;
                }
                swr_ctrl_data = temp;
                ((*(swr_ctrl_data).wrapping_offset((ctrl_num) as isize))).lpass_bt_swr_pdev = pdev;
                { let __old = ctrl_num; let __nv = (__old).wrapping_add(1); ctrl_num = __nv; __old };
                {  };
                (*(r#priv)).swr_ctrl_data = swr_ctrl_data;
                ret = platform_device_add(pdev);
                if (ret) != 0 {
                    { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Cannot add platform device\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_add_child_devices\0".as_ptr()) as *const u8));
 };
                    break '__lbl_fail_pdev_add;
                }
                if (((*(r#priv)).child_count) < ((1 as i32))) {
                    (*((((&raw mut (*(r#priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset(({ let __lp = ((&raw mut (*(r#priv)).child_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = pdev;
                } else {
                    return;
                }
            }
        }
        return;
    } // label: fail_pdev_add
    {
        count = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((count) as i32)) < ((*(r#priv)).child_count))) { break '__kf_loop_2; }
            platform_device_put((*((((&raw mut (*(r#priv)).pdev_child_devices)) as *mut *mut platform_device)).wrapping_offset((count) as isize)));
        }
    }
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_bt_swr_check_core_votes(mut r#priv: *mut lpass_bt_swr_priv) -> bool {
    let mut ret: bool = ((1 as i32)) != 0;
    mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    if (((((!((*(r#priv)).dev_up))) || (((!((*(r#priv)).lpass_core_hw_vote).is_null()) && ((!(((*(r#priv)).core_hw_vote_count) != 0))))))) || (((!((*(r#priv)).lpass_audio_hw_vote).is_null()) && ((!(((*(r#priv)).core_audio_vote_count) != 0)))))) {
        ret = ((0 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    return ret;
}

// source line 190
unsafe extern "C" fn lpass_bt_swr_core_vote(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut r#priv: *mut lpass_bt_swr_priv = ((handle) as *mut lpass_bt_swr_priv);
    if ((r#priv) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_core_vote\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: priv data is NULL\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_core_vote\0".as_ptr()) as *const u8)) };
}
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((*(r#priv)).dev_up))) && ((((enable) as i32)) != 0)) {
        { {
}
_printk(((b"\x013%s: adsp is not up\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_core_vote\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if enable {
        pm_runtime_get_sync((*(r#priv)).dev);
        if lpass_bt_swr_check_core_votes(r#priv) {
            rc = (0 as i32);
        } else {
            rc = ((522 as i32)).wrapping_neg();
        }
    } else {
        pm_runtime_put_autosuspend((*(r#priv)).dev);
        pm_runtime_mark_last_busy((*(r#priv)).dev);
    }
    return rc;
}

// source line 218
unsafe extern "C" fn lpass_bt_swr_mclk_enable(mut r#priv: *mut lpass_bt_swr_priv, mut mclk_enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_error: {
        ret = (0 as i32);
        {  };
        if mclk_enable {
            ret = clk_prepare_enable((*(r#priv)).clk_handle);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt_swr_clk enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_mclk_enable\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_error;
            }
            if !((*(r#priv)).clk_handle_2x).is_null() {
                ret = clk_prepare_enable((*(r#priv)).clk_handle_2x);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_bt_swr_mclk_enable\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt_swr_2x_clk enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_mclk_enable\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    clk_disable_unprepare((*(r#priv)).clk_handle);
                }
            }
        } else {
            clk_disable_unprepare((*(r#priv)).clk_handle);
            if !((*(r#priv)).clk_handle_2x).is_null() {
                clk_disable_unprepare((*(r#priv)).clk_handle_2x);
            }
        }
    } // label: error
    return ret;
    0 as i32
}

// source line 253
unsafe extern "C" fn lpass_bt_swrm_clock(mut handle: *mut core::ffi::c_void, mut enable: bool) -> i32 {
    let mut r#priv: *mut lpass_bt_swr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        r#priv = ((handle) as *mut lpass_bt_swr_priv);
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex));
        {  };
        if enable {
            pm_runtime_get_sync((*(r#priv)).dev);
            if (((*(r#priv)).swr_clk_users) == ((0 as i32))) {
                ret = msm_cdc_pinctrl_select_active_state((*(r#priv)).bt_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt swr pinctrl enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(r#priv)).dev);
                    pm_runtime_put_autosuspend((*(r#priv)).dev);
                    break '__lbl_exit;
                }
                ret = lpass_bt_swr_mclk_enable(r#priv, ((1 as i32)) != 0);
                if ((ret) < ((0 as i32))) {
                    msm_cdc_pinctrl_select_sleep_state((*(r#priv)).bt_swr_gpio_p);
                    {
                        if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: lpass bt swr request clock enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    pm_runtime_mark_last_busy((*(r#priv)).dev);
                    pm_runtime_put_autosuspend((*(r#priv)).dev);
                    break '__lbl_exit;
                }
            }
            { let __lp = ((&raw mut (*(r#priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            pm_runtime_mark_last_busy((*(r#priv)).dev);
            pm_runtime_put_autosuspend((*(r#priv)).dev);
        } else {
            if (((*(r#priv)).swr_clk_users) <= ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: clock already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8));
 };
                    }
                }
                (*(r#priv)).swr_clk_users = (0 as i32);
                break '__lbl_exit;
            }
            { let __lp = ((&raw mut (*(r#priv)).swr_clk_users)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            if (((*(r#priv)).swr_clk_users) == ((0 as i32))) {
                lpass_bt_swr_mclk_enable(r#priv, ((0 as i32)) != 0);
                ret = msm_cdc_pinctrl_select_sleep_state((*(r#priv)).bt_swr_gpio_p);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt swr pinctrl disable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swrm_clock\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_exit;
                }
            }
        }
        {  };
    } // label: exit
    mutex_unlock((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 317
unsafe extern "C" fn lpass_bt_swr_ssr_disable(mut dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut r#priv: *mut lpass_bt_swr_priv = ((data) as *mut lpass_bt_swr_priv);
    if (!((*(r#priv)).dev_up)) {
        {
            static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_ssr_disable\0".as_ptr()) as *const u8))) != 0 {
                { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: already disabled\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_ssr_disable\0".as_ptr()) as *const u8));
 };
            }
        }
        return;
    }
    mutex_lock((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex));
    (*(r#priv)).dev_up = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex));
    swrm_wcd_notify((*((*(r#priv)).swr_ctrl_data)).lpass_bt_swr_pdev, (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 336
unsafe extern "C" fn lpass_bt_swr_ssr_enable(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut r#priv: *mut lpass_bt_swr_priv = ((data) as *mut lpass_bt_swr_priv);
    let mut ret: i32 = 0 as i32;
    if (*(r#priv)).initial_boot {
        (*(r#priv)).initial_boot = ((0 as i32)) != 0;
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex));
    (*(r#priv)).dev_up = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex));
    {  };
    if (((*(r#priv)).swr_clk_users) > ((0 as i32))) {
        lpass_bt_swr_mclk_enable(r#priv, ((0 as i32)) != 0);
        ret = msm_cdc_pinctrl_select_sleep_state((*(r#priv)).bt_swr_gpio_p);
        if ((ret) < ((0 as i32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_ssr_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt swr pinctrl disable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_ssr_enable\0".as_ptr()) as *const u8));
 };
                }
            }
        }
        lpass_bt_swr_mclk_enable(r#priv, ((1 as i32)) != 0);
        ret = msm_cdc_pinctrl_select_active_state((*(r#priv)).bt_swr_gpio_p);
        if ((ret) < ((0 as i32))) {
            {
                static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
                if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_ssr_enable\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err((((*(r#priv)).dev) as *const device), ((b"%s: bt swr pinctrl enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_ssr_enable\0".as_ptr()) as *const u8));
 };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex));
    swrm_wcd_notify((*((*(r#priv)).swr_ctrl_data)).lpass_bt_swr_pdev, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 387
unsafe extern "C" fn lpass_bt_swr_probe(mut pdev: *mut platform_device) -> i32 {
    let mut r#priv: *mut lpass_bt_swr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv);
    let mut ret: i32 = 0 as i32;
    let mut lpass_core_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut lpass_audio_hw_vote: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut bt_swr_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    let mut bt_swr_2x_clk: *mut clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
    r#priv = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (320u64), (3264 as u32))) as *mut lpass_bt_swr_priv);
    if (!(!(r#priv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        {
            static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
            __init_rwsem((((&raw mut (*((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head))).rwsem)) as *mut rw_semaphore), ((b"&(&priv->notifier)->rwsem\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        (*((((&raw mut (*(r#priv)).notifier)) as *mut blocking_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    }
    (*(r#priv)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
    (*(r#priv)).dev_up = ((1 as i32)) != 0;
    (*(r#priv)).core_hw_vote_count = (0 as i32);
    (*(r#priv)).core_audio_vote_count = (0 as i32);
    dev_set_drvdata((((&raw mut (*(pdev)).dev)) as *mut device), ((r#priv) as *mut core::ffi::c_void));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex), ((b"&priv->vote_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex), ((b"&priv->swr_clk_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex), ((b"&priv->ssr_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(r#priv)).bt_swr_gpio_p = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,bt-swr-gpios\0".as_ptr()) as *const u8), (0 as i32));
    if (!(!((*(r#priv)).bt_swr_gpio_p).is_null())) {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: swr_gpios handle not provided!\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_probe\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((msm_cdc_pinctrl_get_state((*(r#priv)).bt_swr_gpio_p)) < ((0 as i32))) {
        { {
}
_dev_info((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: failed to get swr pin state\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_probe\0".as_ptr()) as *const u8));
 };
        return ((517 as i32)).wrapping_neg();
    }
    lpass_core_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_core_hw_vote\0".as_ptr()) as *const u8));
    if __kforge_is_err(((lpass_core_hw_vote) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((lpass_core_hw_vote) as *const core::ffi::c_void))) as i32);
        {  };
        lpass_core_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(r#priv)).lpass_core_hw_vote = lpass_core_hw_vote;
    lpass_audio_hw_vote = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"lpass_audio_hw_vote\0".as_ptr()) as *const u8));
    if __kforge_is_err(((lpass_audio_hw_vote) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((lpass_audio_hw_vote) as *const core::ffi::c_void))) as i32);
        {  };
        lpass_audio_hw_vote = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(r#priv)).lpass_audio_hw_vote = lpass_audio_hw_vote;
    bt_swr_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"bt_swr_mclk_clk\0".as_ptr()) as *const u8));
    if __kforge_is_err(((bt_swr_clk) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((bt_swr_clk) as *const core::ffi::c_void))) as i32);
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: clk get %s failed %d\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_probe\0".as_ptr()) as *const u8), ((b"bt_swr_clk\0".as_ptr()) as *mut u8), ret);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(r#priv)).clk_handle = bt_swr_clk;
    bt_swr_2x_clk = devm_clk_get((((&raw mut (*(pdev)).dev)) as *mut device), ((b"bt_swr_mclk_clk_2x\0".as_ptr()) as *const u8));
    if __kforge_is_err(((bt_swr_2x_clk) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err(((bt_swr_2x_clk) as *const core::ffi::c_void))) as i32);
        {  };
        bt_swr_2x_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        ret = (0 as i32);
    }
    (*(r#priv)).clk_handle_2x = bt_swr_2x_clk;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(r#priv)).lpass_bt_swr_add_child_devices_work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(r#priv)).lpass_bt_swr_add_child_devices_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(r#priv)).lpass_bt_swr_add_child_devices_work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(r#priv)).lpass_bt_swr_add_child_devices_work)) as *mut work_struct))).func = Some(lpass_bt_swr_add_child_devices);
        }
    }
    ((*(r#priv)).swr_plat_data).handle = ((r#priv) as *mut core::ffi::c_void);
    ((*(r#priv)).swr_plat_data).read = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32) -> i32>::None);
    ((*(r#priv)).swr_plat_data).write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i32, i32) -> i32>::None);
    ((*(r#priv)).swr_plat_data).bulk_write = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32, *mut u32, u64) -> i32>::None);
    ((*(r#priv)).swr_plat_data).clk = Some(lpass_bt_swrm_clock);
    ((*(r#priv)).swr_plat_data).core_vote = Some(lpass_bt_swr_core_vote);
    ((*(r#priv)).swr_plat_data).handle_irq = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, *mut core::ffi::c_void, i32) -> i32>::None);
    lpass_bt_priv = r#priv;
    pm_runtime_set_autosuspend_delay((((&raw mut (*(pdev)).dev)) as *mut device), (100 as i32));
    pm_runtime_use_autosuspend((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_suspend_ignore_children((((&raw mut (*(pdev)).dev)) as *mut device), ((1 as i32)) != 0);
    pm_runtime_enable((((&raw mut (*(pdev)).dev)) as *mut device));
    schedule_work((((&raw mut (*(r#priv)).lpass_bt_swr_add_child_devices_work)) as *mut work_struct));
    (*(r#priv)).initial_boot = ((1 as i32)) != 0;
    ret = snd_event_client_register((*(r#priv)).dev, (((&raw const (lpass_bt_swr_ssr_ops))) as *const snd_event_ops), ((r#priv) as *mut core::ffi::c_void));
    if (!((ret) != 0)) {
        snd_event_notify((*(r#priv)).dev, (((1 as i32)) as u32));
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Registered SSR ops\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_probe\0".as_ptr()) as *const u8));
 };
    } else {
        { {
}
_dev_err((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device), ((b"%s: Registration with SND event FWK failed ret = %d\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_probe\0".as_ptr()) as *const u8), ret);
 };
    }
    return (0 as i32);
}

// source line 505
unsafe extern "C" fn lpass_bt_swr_remove(mut pdev: *mut platform_device) {
    let mut r#priv: *mut lpass_bt_swr_priv = ((dev_get_drvdata((((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device))) as *mut lpass_bt_swr_priv);
    if (!(!(r#priv).is_null())) {
        return;
    }
    pm_runtime_disable((((&raw mut (*(pdev)).dev)) as *mut device));
    pm_runtime_set_suspended((((&raw mut (*(pdev)).dev)) as *mut device));
    of_platform_depopulate((((&raw mut (*(pdev)).dev)) as *mut device));
    mutex_destroy((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).swr_clk_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(r#priv)).ssr_lock)) as *mut mutex));
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_bt_swr_runtime_resume(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut r#priv: *mut lpass_bt_swr_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut lpass_bt_swr_priv);
    let mut ret: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_done: {
        '__lbl_audio_vote: {
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            r#priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut lpass_bt_swr_priv);
            ret = (0 as i32);
            {  };
            mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
            if (((*(r#priv)).lpass_core_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
                {  };
                break '__lbl_audio_vote;
            }
            if (((*(r#priv)).core_hw_vote_count) == ((0 as i32))) {
                ret = digital_cdc_rsc_mgr_hw_vote_enable((*(r#priv)).lpass_core_hw_vote, dev);
                if ((ret) < ((0 as i32))) {
                    {
                        if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"lpass_bt_swr_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                            { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass core hw enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_runtime_resume\0".as_ptr()) as *const u8));
 };
                        }
                    }
                    break '__lbl_audio_vote;
                }
            }
            { let __lp = ((&raw mut (*(r#priv)).core_hw_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } // label: audio_vote
        if (((*(r#priv)).lpass_audio_hw_vote) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
            {  };
            break '__lbl_done;
        }
        if (((*(r#priv)).core_audio_vote_count) == ((0 as i32))) {
            ret = digital_cdc_rsc_mgr_hw_vote_enable((*(r#priv)).lpass_audio_hw_vote, dev);
            if ((ret) < ((0 as i32))) {
                {
                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"lpass_bt_swr_runtime_resume\0".as_ptr()) as *const u8))) != 0 {
                        { {
}
_dev_err(((dev) as *const device), ((b"%s:lpass audio hw enable failed\n\0".as_ptr()) as *const u8), ((b"lpass_bt_swr_runtime_resume\0".as_ptr()) as *const u8));
 };
                    }
                }
                break '__lbl_done;
            }
        }
        { let __lp = ((&raw mut (*(r#priv)).core_audio_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: done
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    {  };
    pm_runtime_set_autosuspend_delay((*(r#priv)).dev, (100 as i32));
    return (0 as i32);
    0 as i32
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lpass_bt_swr_runtime_suspend(mut dev: *mut device) -> i32 {
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut r#priv: *mut lpass_bt_swr_priv = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut lpass_bt_swr_priv);
    {  };
    mutex_lock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    if (((*(r#priv)).lpass_core_hw_vote) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        if (({ let __lp = ((&raw mut (*(r#priv)).core_hw_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            digital_cdc_rsc_mgr_hw_vote_disable((*(r#priv)).lpass_core_hw_vote, dev);
        }
        if (((*(r#priv)).core_hw_vote_count) < ((0 as i32))) {
            (*(r#priv)).core_hw_vote_count = (0 as i32);
        }
    } else {
        {  };
    }
    if (((*(r#priv)).lpass_audio_hw_vote) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))) {
        if (({ let __lp = ((&raw mut (*(r#priv)).core_audio_vote_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) == ((0 as i32))) {
            digital_cdc_rsc_mgr_hw_vote_disable((*(r#priv)).lpass_audio_hw_vote, dev);
        }
        if (((*(r#priv)).core_audio_vote_count) < ((0 as i32))) {
            (*(r#priv)).core_audio_vote_count = (0 as i32);
        }
    } else {
        {  };
    }
    mutex_unlock((((&raw mut (*(r#priv)).vote_lock)) as *mut mutex));
    {  };
    return (0 as i32);
}

// source line 636
unsafe extern "C" fn lpass_bt_swr_drv_init() -> i32 {
    return __platform_driver_register((((&raw mut (lpass_bt_swr_drv))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"lpass_bt_swr_dlkm\0".as_ptr()) as *const u8));
}

// source line 641
unsafe extern "C" fn lpass_bt_swr_drv_exit() {
    platform_driver_unregister((((&raw mut (lpass_bt_swr_drv))) as *mut platform_driver));
}

// source line 646
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn lpass_bt_swr_init() -> i32 {
    lpass_bt_swr_drv_init();
    return (0 as i32);
}

// source line 653
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn lpass_bt_swr_exit() {
    lpass_bt_swr_drv_exit();
}

