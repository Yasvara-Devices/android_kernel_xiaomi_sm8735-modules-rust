// ===========================================================================
// LAYER 1: Module Core Logic — mi_cam
// Source: qcom/opensource/camera-kernel/drivers/mi_cam/mi_cam.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut cpu_param: u32 = (0 as u32);
    pub static __param_str_cpu_param: [u8; 10] = [99u8, 112u8, 117u8, 95u8, 112u8, 97u8, 114u8, 97u8, 109u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_cpu_param: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_cpu_param))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (cpu_param))) as *mut u32)) as *mut core::ffi::c_void);
__init } };
    pub static mut cam_dev: micam_dev = unsafe { core::mem::zeroed() };
    pub static mut micam_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut micam_major: u32 = 0 as u32;
    #[unsafe(no_mangle)]
    #[unsafe(link_section = ".data..percpu")]
    #[used(compiler)]
    pub static mut micam_amu_data: micam_amu_data = unsafe { core::mem::zeroed() };
    pub static mut mem_stall_pct_max: u64 = (((60 as i32)) as u64);
    pub static mut mem_stall_delta_mult: u64 = (((1000 as i32)) as u64);
    pub static mut dev_attr_cam_memstall_max_pct: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cam_memstall_max_pct\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cam_memstall_max_pct_show);
__init.store = Some(cam_memstall_max_pct_store);
__init } };
    pub static mut dev_attr_cam_memstall_mult: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cam_memstall_mult\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cam_memstall_mult_show);
__init.store = Some(cam_memstall_mult_store);
__init } };
    pub static mut cam_cpubg_pressure_enable: bool = ((0 as i32)) != 0;
    pub static mut dev_attr_cam_cpubg_pressure_enable: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cam_cpubg_pressure_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cam_cpubg_pressure_enable_show);
__init.store = Some(cam_cpubg_pressure_enable_store);
__init } };
    pub static mut cam_cpubg_target_load_thresh: i32 = (1024 as i32);
    pub static mut dev_attr_cam_cpubg_target_load_thresh: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cam_cpubg_target_load_thresh\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cam_cpubg_target_load_thresh_show);
__init.store = Some(cam_cpubg_target_load_thresh_store);
__init } };
    pub static mut cam_cpubg_max_freq: u64 = (((2438400 as i32)) as u64);
    pub static mut dev_attr_cam_cpubg_max_freq: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"cam_cpubg_max_freq\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(cam_cpubg_max_freq_show);
__init.store = Some(cam_cpubg_max_freq_store);
__init } };
    pub static mut cam_cpubg_pressure_attrs: [*mut attribute; 6] = unsafe { { let mut __init: [*mut attribute; 6] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_cam_cpubg_pressure_enable).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_cam_cpubg_target_load_thresh).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_cam_cpubg_max_freq).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_cam_memstall_max_pct).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_cam_memstall_mult).attr)) as *mut attribute);
__init[5] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut cam_cpubg_pressure_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (cam_cpubg_pressure_attrs))) as *mut *mut attribute);
__init } };
    pub static micam_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(micam_ioctl);
__init.open = Some(micam_open);
__init.release = Some(micam_release);
__init.read = Some(micam_read);
__init.write = Some(micam_write);
__init } };
}
use __globals::cpu_param;
use __globals::__param_str_cpu_param;
use __globals::__param_cpu_param;
use __globals::cam_dev;
use __globals::micam_class;
use __globals::micam_major;
pub use __globals::micam_amu_data;
use __globals::mem_stall_pct_max;
use __globals::mem_stall_delta_mult;
use __globals::dev_attr_cam_memstall_max_pct;
use __globals::dev_attr_cam_memstall_mult;
use __globals::cam_cpubg_pressure_enable;
use __globals::dev_attr_cam_cpubg_pressure_enable;
use __globals::cam_cpubg_target_load_thresh;
use __globals::dev_attr_cam_cpubg_target_load_thresh;
use __globals::cam_cpubg_max_freq;
use __globals::dev_attr_cam_cpubg_max_freq;
use __globals::cam_cpubg_pressure_attrs;
use __globals::cam_cpubg_pressure_attr_group;
use __globals::micam_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, mi_camera_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, mi_cam_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_micam_amu_data: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad micam_amu_data ; .previous");

// source line 156
#[unsafe(no_mangle)]
pub unsafe extern "C" fn micam_exception_process(mut timer: *mut timer_list) {
}

// source line 170
unsafe extern "C" fn cam_memstall_max_pct_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    rc = kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    mem_stall_pct_max = ((val) as u64);
    return ((count) as i64);
}

// source line 184
unsafe extern "C" fn cam_memstall_max_pct_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((mem_stall_pct_max) as i32))) as i64);
}

// source line 192
unsafe extern "C" fn cam_memstall_mult_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    rc = kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    mem_stall_delta_mult = ((val) as u64);
    return ((count) as i64);
}

// source line 206
unsafe extern "C" fn cam_memstall_mult_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((mem_stall_delta_mult) as i32))) as i64);
}

// source line 213
unsafe extern "C" fn cam_cpubg_pressure_enable_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: bool = ((0 as i32)) != 0;
    rc = kstrtobool(buf, (((&raw mut (val))) as *mut bool));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    cam_cpubg_pressure_enable = val;
    return ((count) as i64);
}

// source line 227
unsafe extern "C" fn cam_cpubg_pressure_enable_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), ((cam_cpubg_pressure_enable) as i32))) as i64);
}

// source line 235
unsafe extern "C" fn cam_cpubg_target_load_thresh_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: i32 = (0 as i32);
    rc = kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (val))) as *mut i32));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    if ((val) <= ((1024 as i32))) {
        cam_cpubg_target_load_thresh = val;
    }
    return ((count) as i64);
}

// source line 250
unsafe extern "C" fn cam_cpubg_target_load_thresh_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), cam_cpubg_target_load_thresh)) as i64);
}

// source line 258
unsafe extern "C" fn cam_cpubg_max_freq_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut val: u64 = (0 as u64);
    rc = kstrtoul(buf, (((10 as i32)) as u32), (((&raw mut (val))) as *mut u64));
    if (rc) != 0 {
        return ((rc) as i64);
    }
    if ((val) <= ((((2438400 as i32)) as u64))) {
        cam_cpubg_max_freq = val;
    }
    return ((count) as i64);
}

// source line 274
unsafe extern "C" fn cam_cpubg_max_freq_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((snprintf(buf, (4096 as u64), ((b"%lu\n\0".as_ptr()) as *const u8), cam_cpubg_max_freq)) as i64);
}

// source line 294
unsafe extern "C" fn micam_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    { {
}
_printk(((b"\x016%s:[MICAM_SCHED] open success!\n\0".as_ptr()) as *const u8), ((b"micam_open\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 300
unsafe extern "C" fn micam_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    { {
}
_printk(((b"\x016%s:[MICAM_SCHED] release success!\n\0".as_ptr()) as *const u8), ((b"micam_release\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn micam_read(mut file: *mut file, mut buff: *mut u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    { {
}
_printk(((b"\x016%s:[MICAM_SCHED] read success!\n\0".as_ptr()) as *const u8), ((b"micam_read\0".as_ptr()) as *const u8)) };
    return (0 as i64);
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn micam_write(mut file: *mut file, mut buf: *const u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    { {
}
_printk(((b"\x016%s:[MICAM_SCHED] write success!\n\0".as_ptr()) as *const u8), ((b"micam_write\0".as_ptr()) as *const u8)) };
    return (0 as i64);
}

// source line 320
unsafe extern "C" fn micam_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut micam_dev: *mut micam_dev = (((&raw mut (cam_dev))) as *mut micam_dev);
    match ((cmd) as i128) {
        61440 => '__kf_sw_1: {
            _raw_write_lock((((&raw mut (*(micam_dev)).f_lock)) as *mut rwlock));
            (*(micam_dev)).enable_feature = (((1 as i32)) as u32);
            _raw_write_unlock((((&raw mut (*(micam_dev)).f_lock)) as *mut rwlock));
            mod_timer((((&raw mut (*(micam_dev)).crm_wdog)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32)))));
            { {
}
_printk(((b"\x016%s : [MICAM_SCHED] Start adjust walt!\n\0".as_ptr()) as *const u8), ((b"micam_ioctl\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
        61441 => '__kf_sw_1: {
            _raw_write_lock((((&raw mut (*(micam_dev)).f_lock)) as *mut rwlock));
            (*(micam_dev)).enable_feature = (0 as u32);
            _raw_write_unlock((((&raw mut (*(micam_dev)).f_lock)) as *mut rwlock));
            timer_delete((((&raw mut (*(micam_dev)).crm_wdog)) as *mut timer_list));
            { {
}
_printk(((b"\x016%s: [MICAM_SCHED] Stop adjust walt!\n\0".as_ptr()) as *const u8), ((b"micam_ioctl\0".as_ptr()) as *const u8)) };
            break '__kf_sw_1;
        },
        61444 => '__kf_sw_1: {
            mod_timer((((&raw mut (*(micam_dev)).crm_wdog)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32)))));
            break '__kf_sw_1;
        },
        1074065410 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2147807235 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ((ret) as i64);
}

// source line 365
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn mi_camera_init() -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut device: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut micam_dev: *mut micam_dev = (((&raw mut (cam_dev))) as *mut micam_dev);
    micam_major = ((register_chrdev((0 as u32), ((b"micam\0".as_ptr()) as *const u8), (((&raw const (micam_fops))) as *const file_operations))) as u32);
    micam_class = class_create(((b"micam\0".as_ptr()) as *const u8));
    if __kforge_is_err(((micam_class) as *const core::ffi::c_void)) {
        unregister_chrdev(micam_major, ((b"micam\0".as_ptr()) as *const u8));
        { {
}
_printk(((b"\x014Failed to create class.\n\0".as_ptr()) as *const u8)) };
        return ((__kforge_ptr_err(((micam_class) as *const core::ffi::c_void))) as i32);
    }
    (*(micam_dev)).enable_feature = (0 as u32);
    (*(micam_dev)).dev = ((micam_major) << (((20 as i32)) as u32));
    device = device_create(((micam_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(micam_dev)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"mi_cam_sched\0".as_ptr()) as *const u8));
    if __kforge_is_err(((device) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013error while trying to create %s\n\0".as_ptr()) as *const u8), ((b"mi_cam_sched\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(micam_dev)).micam_device = device;
    {
        (*((((&raw mut (*(micam_dev)).f_lock)) as *mut rwlock))) = { let mut __init: rwlock = core::mem::zeroed();
__init.raw_lock.cnts.counter = (0 as i32);
__init.raw_lock.wait_lock.val.counter = (0 as i32);
__init };
    }
    timer_init_key((((&raw mut (*(micam_dev)).crm_wdog)) as *mut timer_list), Some(micam_exception_process), (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    ((*(micam_dev)).crm_wdog).expires = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((5000 as i32)) as u32))));
    if ((device) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
        rc = sysfs_create_group((((&raw mut (*(device)).kobj)) as *mut kobject), (((((&raw mut (cam_cpubg_pressure_attr_group))) as *mut attribute_group)) as *const attribute_group));
        if (rc) != 0 {
            { {
}
_printk(((b"\x014Failed to create cam_cpubg_pressure attributes!, rc = %d\n\0".as_ptr()) as *const u8), rc) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 422
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn mi_cam_exit() {
    let mut micam_dev: *mut micam_dev = (((&raw mut (cam_dev))) as *mut micam_dev);
    sysfs_remove_group((((&raw mut (*((*(micam_dev)).micam_device)).kobj)) as *mut kobject), (((((&raw mut (cam_cpubg_pressure_attr_group))) as *mut attribute_group)) as *const attribute_group));
    device_destroy(((micam_class) as *const class), (*(micam_dev)).dev);
    class_destroy(((micam_class) as *const class));
}

