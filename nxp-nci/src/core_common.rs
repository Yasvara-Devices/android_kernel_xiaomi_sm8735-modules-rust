// ===========================================================================
// LAYER 1: Module Core Logic — common
// Source: nxp/opensource/driver/nfc/common.c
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
    #[unsafe(no_mangle)]
    pub static mut secure_peripheral_not_found: bool = ((1 as i32)) != 0;
}
pub use __globals::secure_peripheral_not_found;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_parse_dt(mut dev: *mut device, mut nfc_configs: *mut platform_configs, mut interface: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut np: *mut device_node = (*(dev)).of_node;
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut (*(nfc_configs)).gpio)) as *mut platform_gpio);
    let mut ldo: *mut platform_ldo = (((&raw mut (*(nfc_configs)).ldo)) as *mut platform_ldo);
    if (!(!(np).is_null())) {
        { {
}
_printk(((b"\x013NxpDrv: %s: nfc of_node NULL\n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(nfc_gpio)).irq = ((((22 as i32)).wrapping_neg()) as u32);
    (*(nfc_gpio)).dwl_req = ((((22 as i32)).wrapping_neg()) as u32);
    (*(nfc_gpio)).ven = ((((22 as i32)).wrapping_neg()) as u32);
    (*(nfc_gpio)).clkreq = ((((22 as i32)).wrapping_neg()) as u32);
    if ((((interface) as i32)) == ((0 as i32))) {
        (*(nfc_gpio)).irq = ((of_get_named_gpio(((np) as *const device_node), ((b"qcom,sn-irq\0".as_ptr()) as *const u8), (0 as i32))) as u32);
        if (!(gpio_is_valid((((*(nfc_gpio)).irq) as i32)))) {
            { {
}
_printk(((b"\x013NxpDrv: %s: irq gpio invalid %d\n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8), (*(nfc_gpio)).irq) };
            return (((*(nfc_gpio)).irq) as i32);
        }
        { {
}
_printk(((b"\x016NxpDrv: %s: irq %d\n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8), (*(nfc_gpio)).irq) };
    }
    (*(nfc_gpio)).ven = ((of_get_named_gpio(((np) as *const device_node), ((b"qcom,sn-ven\0".as_ptr()) as *const u8), (0 as i32))) as u32);
    if (!(gpio_is_valid((((*(nfc_gpio)).ven) as i32)))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: ven gpio invalid %d\n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8), (*(nfc_gpio)).ven) };
        return (((*(nfc_gpio)).ven) as i32);
    }
    (*(nfc_gpio)).dwl_req = ((of_get_named_gpio(((np) as *const device_node), ((b"qcom,sn-firm\0".as_ptr()) as *const u8), (0 as i32))) as u32);
    if (!(gpio_is_valid((((*(nfc_gpio)).dwl_req) as i32)))) {
        { {
}
_printk(((b"\x014NxpDrv: %s: dwl_req gpio invalid %d\n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8), (*(nfc_gpio)).dwl_req) };
    }
    (*(nfc_gpio)).clkreq = ((of_get_named_gpio(((np) as *const device_node), ((b"qcom,sn-clkreq\0".as_ptr()) as *const u8), (0 as i32))) as u32);
    if (!(gpio_is_valid((((*(nfc_gpio)).clkreq) as i32)))) {
        { {
}
_dev_err(((dev) as *const device), ((b"NxpDrv: clkreq gpio invalid %d\n\0".as_ptr()) as *const u8), (*(nfc_gpio)).clkreq);
 };
        return ((22 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016NxpDrv: %s: irq %d, ven %d, dwl %d, clkreq %d \n\0".as_ptr()) as *const u8), ((b"nfc_parse_dt\0".as_ptr()) as *const u8), (*(nfc_gpio)).irq, (*(nfc_gpio)).ven, (*(nfc_gpio)).dwl_req, (*(nfc_gpio)).clkreq) };
    ret = of_property_read_u32_array(((np) as *const device_node), ((b"qcom,sn-vdd-1p8-voltage\0".as_ptr()) as *const u8), (((((&raw mut (*(ldo)).vdd_levels)) as *mut i32)) as *mut u32), (2 as u64));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"NxpDrv: error reading NFC VDDIO min and max value\n\0".as_ptr()) as *const u8));
 };
        (*((((&raw mut (*(ldo)).vdd_levels)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)) = (1650000 as i32);
        (*((((&raw mut (*(ldo)).vdd_levels)) as *mut i32)).wrapping_offset(((1 as i32)) as isize)) = (1950000 as i32);
    }
    ret = of_property_read_u32(((np) as *const device_node), ((b"qcom,sn-vdd-1p8-current\0".as_ptr()) as *const u8), (((((&raw mut (*(ldo)).max_current)) as *mut i32)) as *mut u32));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"NxpDrv: error reading NFC current value\n\0".as_ptr()) as *const u8));
 };
        (*(ldo)).max_current = (157000 as i32);
    }
    return (0 as i32);
}

// source line 111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn set_valid_gpio(mut gpio: i32, mut value: i32) {
    if gpio_is_valid(gpio) {
        (0 as i32);
        gpio_set_value(((gpio) as u32), value);
        usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
    }
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_valid_gpio(mut gpio: i32) -> i32 {
    let mut value: i32 = ((22 as i32)).wrapping_neg();
    if gpio_is_valid(gpio) {
        value = gpio_get_value(((gpio) as u32));
        (0 as i32);
    }
    return value;
}

// source line 133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpio_set_ven(mut nfc_dev: *mut nfc_dev, mut value: i32) {
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if ((gpio_get_value((*(nfc_gpio)).ven)) != (value)) {
        (0 as i32);
        gpio_set_value((*(nfc_gpio)).ven, value);
        usleep_range((((10000 as i32)) as u64), (((10100 as i32)) as u64));
    }
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_gpio(mut gpio: u32, mut flag: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    (0 as i32);
    if gpio_is_valid(((gpio) as i32)) {
        ret = gpio_request(gpio, ((b"nfc_gpio\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013NxpDrv: %s: unable to request nfc gpio [%d]\n\0".as_ptr()) as *const u8), ((b"configure_gpio\0".as_ptr()) as *const u8), gpio) };
            return ret;
        }
        if (((flag) & ((1 as i32)))) != 0 {
            ret = gpio_direction_output(gpio, (((2 as i32)) & (flag)));
            (0 as i32);
        } else {
            ret = gpio_direction_input(gpio);
            (0 as i32);
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013NxpDrv: %s: unable to set direction for nfc gpio [%d]\n\0".as_ptr()) as *const u8), ((b"configure_gpio\0".as_ptr()) as *const u8), gpio) };
            gpio_free(gpio);
            return ret;
        }
        if (((flag) & ((4 as i32)))) != 0 {
            ret = gpio_to_irq(gpio);
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013NxpDrv: %s: unable to set irq [%d]\n\0".as_ptr()) as *const u8), ((b"configure_gpio\0".as_ptr()) as *const u8), gpio) };
                gpio_free(gpio);
                return ret;
            }
            (0 as i32);
            return ret;
        }
    } else {
        { {
}
_printk(((b"\x013NxpDrv: %s: invalid gpio\n\0".as_ptr()) as *const u8), ((b"configure_gpio\0".as_ptr()) as *const u8)) };
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn gpio_free_all(mut nfc_dev: *mut nfc_dev) {
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if gpio_is_valid((((*(nfc_gpio)).clkreq) as i32)) {
        gpio_free((*(nfc_gpio)).clkreq);
    }
    if gpio_is_valid((((*(nfc_gpio)).dwl_req) as i32)) {
        gpio_free((*(nfc_gpio)).dwl_req);
    }
    if gpio_is_valid((((*(nfc_gpio)).irq) as i32)) {
        gpio_free((*(nfc_gpio)).irq);
    }
    if gpio_is_valid((((*(nfc_gpio)).ven) as i32)) {
        gpio_free((*(nfc_gpio)).ven);
    }
}

// source line 224
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_misc_unregister(mut nfc_dev: *mut nfc_dev, mut count: i32) {
    (0 as i32);
    kfree((((*(nfc_dev)).kbuf) as *const core::ffi::c_void));
    device_destroy((((*(nfc_dev)).nfc_class) as *const class), (*(nfc_dev)).devno);
    cdev_del((((&raw mut (*(nfc_dev)).c_dev)) as *mut cdev));
    class_destroy((((*(nfc_dev)).nfc_class) as *const class));
    unregister_chrdev_region((*(nfc_dev)).devno, ((count) as u32));
    if !((*(nfc_dev)).ipcl).is_null() {
        ipc_log_context_destroy((*(nfc_dev)).ipcl);
    }
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_misc_register(mut nfc_dev: *mut nfc_dev, mut nfc_fops: *const file_operations, mut count: i32, mut devname: *mut u8, mut classname: *const u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = alloc_chrdev_region((((&raw mut (*(nfc_dev)).devno)) as *mut u32), (0 as u32), ((count) as u32), ((devname) as *const u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: failed to alloc chrdev region ret %d\n\0".as_ptr()) as *const u8), ((b"nfc_misc_register\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    (*(nfc_dev)).nfc_class = class_create(classname);
    if __kforge_is_err((((*(nfc_dev)).nfc_class) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(nfc_dev)).nfc_class) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013NxpDrv: %s: failed to register device class ret %d\n\0".as_ptr()) as *const u8), ((b"nfc_misc_register\0".as_ptr()) as *const u8), ret) };
        unregister_chrdev_region((*(nfc_dev)).devno, ((count) as u32));
        return ret;
    }
    cdev_init((((&raw mut (*(nfc_dev)).c_dev)) as *mut cdev), nfc_fops);
    ret = cdev_add((((&raw mut (*(nfc_dev)).c_dev)) as *mut cdev), (*(nfc_dev)).devno, ((count) as u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: failed to add cdev ret %d\n\0".as_ptr()) as *const u8), ((b"nfc_misc_register\0".as_ptr()) as *const u8), ret) };
        class_destroy((((*(nfc_dev)).nfc_class) as *const class));
        unregister_chrdev_region((*(nfc_dev)).devno, ((count) as u32));
        return ret;
    }
    (*(nfc_dev)).nfc_device = device_create((((*(nfc_dev)).nfc_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(nfc_dev)).devno, ((nfc_dev) as *mut core::ffi::c_void), ((devname) as *const u8));
    if __kforge_is_err((((*(nfc_dev)).nfc_device) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(nfc_dev)).nfc_device) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013NxpDrv: %s: failed to create the device ret %d\n\0".as_ptr()) as *const u8), ((b"nfc_misc_register\0".as_ptr()) as *const u8), ret) };
        cdev_del((((&raw mut (*(nfc_dev)).c_dev)) as *mut cdev));
        class_destroy((((*(nfc_dev)).nfc_class) as *const class));
        unregister_chrdev_region((*(nfc_dev)).devno, ((count) as u32));
        return ret;
    }
    (*(nfc_dev)).ipcl = ipc_log_context_create((2 as i32), dev_name((((*(nfc_dev)).nfc_device) as *const device)), (0 as u32));
    (*(nfc_dev)).kbuflen = (((258 as i32)) as u64);
    (*(nfc_dev)).kbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((258 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((258 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!((*(nfc_dev)).kbuf).is_null())) {
        nfc_misc_unregister(nfc_dev, count);
        return ((12 as i32)).wrapping_neg();
    }
    ((*(nfc_dev)).cold_reset).rsp_pending = ((0 as i32)) != 0;
    ((*(nfc_dev)).cold_reset).is_nfc_enabled = ((0 as i32)) != 0;
    ((*(nfc_dev)).cold_reset).is_crp_en = ((0 as i32)) != 0;
    ((*(nfc_dev)).cold_reset).last_src_ese_prot = (((255 as i32)) as u8);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), ((b"&nfc_dev->cold_reset.read_wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 320
unsafe extern "C" fn nfc_gpio_info(mut nfc_dev: *mut nfc_dev, mut arg: u64) -> i32 {
    let mut gpios_status: u32 = (0 as u32);
    let mut value: i32 = (0 as i32);
    let mut gpio_no: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            gpio_no = (((*((((nfc_gpio) as *mut u32)).wrapping_offset((i) as isize)))) as i32);
            value = get_valid_gpio(gpio_no);
            if ((value) < ((0 as i32))) {
                value = ((2 as i32)).wrapping_neg();
            }
            { let __old = gpios_status; let __nv = (__old | (((((((value) & ((3 as i32)))) << (((((2 as i32)).wrapping_mul(i))) as u32))) as u32))); gpios_status = __nv; __nv };
        }
    }
    ret = ((copy_to_user(((((arg) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (gpios_status))) as *mut u32)) as *const core::ffi::c_void), (4u64))) as i32);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s : Unable to copy data from kernel space to user space\0".as_ptr()) as *const u8), ((b"nfc_gpio_info\0".as_ptr()) as *const u8)) };
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 356
unsafe extern "C" fn nfc_ioctl_power_states(mut nfc_dev: *mut nfc_dev, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if ((arg) == ((0 as u64))) {
        (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
        set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (0 as i32));
        gpio_set_ven(nfc_dev, (0 as i32));
        (*(nfc_dev)).nfc_ven_enabled = ((0 as i32)) != 0;
        (*(nfc_dev)).nfc_state = (((2 as i32)) as u8);
    } else {
        if ((arg) == ((((1 as i32)) as u64))) {
            (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
            set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (0 as i32));
            gpio_set_ven(nfc_dev, (1 as i32));
            (*(nfc_dev)).nfc_ven_enabled = ((1 as i32)) != 0;
            (*(nfc_dev)).nfc_state = (((2 as i32)) as u8);
        } else {
            if ((arg) == ((((2 as i32)) as u64))) {
                (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
                set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (1 as i32));
                (*(nfc_dev)).nfc_state = (((1 as i32)) as u8);
                gpio_set_ven(nfc_dev, (0 as i32));
                gpio_set_ven(nfc_dev, (1 as i32));
                (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
            } else {
                if ((arg) == ((((4 as i32)) as u64))) {
                    (0 as i32);
                    set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (1 as i32));
                    (*(nfc_dev)).nfc_state = (((1 as i32)) as u8);
                } else {
                    if ((arg) == ((((5 as i32)) as u64))) {
                        (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
                        gpio_set_ven(nfc_dev, (0 as i32));
                        gpio_set_ven(nfc_dev, (1 as i32));
                        (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
                        { {
}
_printk(((b"\x016NxpDrv: %s VEN forced reset done\n\0".as_ptr()) as *const u8), ((b"nfc_ioctl_power_states\0".as_ptr()) as *const u8)) };
                    } else {
                        if ((arg) == ((((6 as i32)) as u64))) {
                            (0 as i32);
                            set_valid_gpio((((*(nfc_gpio)).dwl_req) as i32), (0 as i32));
                            (*(nfc_dev)).nfc_state = (((2 as i32)) as u8);
                        } else {
                            if ((arg) == ((((7 as i32)) as u64))) {
                                ((*(nfc_dev)).cold_reset).is_nfc_enabled = ((1 as i32)) != 0;
                            } else {
                                if ((arg) == ((((8 as i32)) as u64))) {
                                    ((*(nfc_dev)).cold_reset).is_nfc_enabled = ((0 as i32)) != 0;
                                } else {
                                    { {
}
_printk(((b"\x013NxpDrv: %s: bad arg %lu\n\0".as_ptr()) as *const u8), ((b"nfc_ioctl_power_states\0".as_ptr()) as *const u8), arg) };
                                    ret = ((515 as i32)).wrapping_neg();
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ret;
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_post_init(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut clkreq_gpio: u32 = (0 as u32);
    static mut post_init_success: i32 = 0 as i32;
    let mut nfc_configs: platform_configs = core::mem::zeroed::<platform_configs>();
    let mut nfc_gpio: *mut platform_gpio = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_gpio);
    if (post_init_success) != 0 {
        return (0 as i32);
    }
    if (!(!(nfc_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (nfc_configs))) as *mut platform_configs)) as *mut core::ffi::c_void), (((((&raw mut (*(nfc_dev)).configs)) as *mut platform_configs)) as *const core::ffi::c_void), (40u64));
    nfc_gpio = (((&raw mut (nfc_configs).gpio)) as *mut platform_gpio);
    ret = configure_gpio((*(nfc_gpio)).ven, (1 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013NxpDrv: %s: unable to request nfc reset gpio [%d]\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8), (*(nfc_gpio)).ven) };
        return ret;
    }
    ret = configure_gpio((*(nfc_gpio)).dwl_req, (1 as i32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013NxpDrv: %s: unable to request nfc firm downl gpio [%d]\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8), (*(nfc_gpio)).dwl_req) };
    }
    ret = of_property_read_u32_index(((((*(((*(nfc_dev)).i2c_dev).client)).dev).of_node) as *const device_node), ((b"qcom,sn-clkreq\0".as_ptr()) as *const u8), (((1 as i32)) as u32), (((&raw mut (clkreq_gpio))) as *mut u32));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s Failed to read clkreq gipo number, ret: %d\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = msm_gpio_mpm_wake_set(clkreq_gpio, ((1 as i32)) != 0);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s Failed to setup clkreq gpio %d as wakeup capable, ret: %d\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8), clkreq_gpio, ret) };
        return ret;
    } else {
        { {
}
_printk(((b"\x016NxpDrv: %s clkreq gpio %d successfully setup for wakeup capable\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8), clkreq_gpio) };
    }
    ret = nfcc_hw_check(nfc_dev);
    if (((ret) != 0) || ((((((*(nfc_dev)).nfc_state) as i32)) == ((0 as i32))))) {
        { {
}
_printk(((b"\x013NxpDrv: nfc hw check failed ret %d\n\0".as_ptr()) as *const u8), ret) };
        gpio_free((*(nfc_gpio)).dwl_req);
        gpio_free((*(nfc_gpio)).ven);
        return ret;
    }
    post_init_success = (1 as i32);
    { {
}
_printk(((b"\x016NxpDrv: %s success\n\0".as_ptr()) as *const u8), ((b"nfc_post_init\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_dev_ioctl(mut pfile: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut nfc_dev: *mut nfc_dev = (((*(pfile)).private_data) as *mut nfc_dev);
    if (!(!(nfc_dev).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    (0 as i32);
    match ((cmd) as i128) {
        1074063617 => '__kf_sw_1: {
            ret = nfc_ioctl_power_states(nfc_dev, arg);
            break '__kf_sw_1;
        },
        1074063620 => '__kf_sw_1: {
            if ((arg) == ((((1 as i32)) as u64))) {
                ((*(nfc_dev)).cold_reset).is_nfc_read_pending = ((1 as i32)) != 0;
                (*(nfc_dev)).nfc_state = (((2 as i32)) as u8);
            } else {
                if ((arg) == ((0 as u64))) {
                    ((*(nfc_dev)).cold_reset).is_nfc_read_pending = ((0 as i32)) != 0;
                } else {
                    ret = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        1074063618 => '__kf_sw_1: {
            ret = nfc_ese_pwr(nfc_dev, arg);
            break '__kf_sw_1;
        },
        2147805443 => '__kf_sw_1: {
            ret = nfc_ese_pwr(nfc_dev, (((2 as i32)) as u64));
            break '__kf_sw_1;
        },
        2147805445 => '__kf_sw_1: {
            ret = nfc_gpio_info(nfc_dev, arg);
            break '__kf_sw_1;
        },
        1074063625 => '__kf_sw_1: {
            ret = ((nfc_ioctl_nfcc_info(pfile, arg)) as i32);
            break '__kf_sw_1;
        },
        3222333704 => '__kf_sw_1: {
            (0 as i32);
            ret = ese_cold_reset_ioctl(nfc_dev, arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013NxpDrv: %s: bad cmd %lu\n\0".as_ptr()) as *const u8), ((b"nfc_dev_ioctl\0".as_ptr()) as *const u8), arg) };
            ret = ((515 as i32)).wrapping_neg();
        },
    }
    return ((ret) as i64);
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_dev_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut nfc_dev: *mut nfc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev);
    nfc_dev = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut nfc_dev) };
    if (!(!(nfc_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (!(((((*(get_current())).flags) & ((((32768 as i32)) as u32)))) != 0)) {
        { let __lp = ((&raw mut (*(get_current())).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    }
    mutex_lock((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
    (*(filp)).private_data = ((nfc_dev) as *mut core::ffi::c_void);
    if (((*(nfc_dev)).dev_ref_count) == ((0 as u32))) {
        set_valid_gpio((((((*(nfc_dev)).configs).gpio).dwl_req) as i32), (0 as i32));
        (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
    }
    (*(nfc_dev)).dev_ref_count = (((*(nfc_dev)).dev_ref_count).wrapping_add((((1 as i32)) as u32)));
    mutex_unlock((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_dev_flush(mut pfile: *mut file, mut id: *mut core::ffi::c_void) -> i32 {
    let mut nfc_dev: *mut nfc_dev = (((*(pfile)).private_data) as *mut nfc_dev);
    if (!(!(nfc_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    if (!((mutex_trylock((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex))) != 0)) {
        (*(nfc_dev)).release_read = ((1 as i32)) != 0;
        (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
        __wake_up((((&raw mut (*(nfc_dev)).read_wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        (0 as i32);
        mutex_lock((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
        (*(nfc_dev)).release_read = ((0 as i32)) != 0;
    } else {
        (0 as i32);
    }
    mutex_unlock((((&raw mut (*(nfc_dev)).read_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_dev_close(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut nfc_dev: *mut nfc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nfc_dev);
    nfc_dev = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut nfc_dev) };
    if (!(!(nfc_dev).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    (0 as i32);
    if ((((*(get_current())).flags) & ((((32768 as i32)) as u32)))) != 0 {
        { let __lp = ((&raw mut (*(get_current())).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u32))); *__lp = __nv; __nv };
        (0 as i32);
    }
    mutex_lock((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
    if (((*(nfc_dev)).dev_ref_count) == ((((1 as i32)) as u32))) {
        (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
        set_valid_gpio((((((*(nfc_dev)).configs).gpio).dwl_req) as i32), (0 as i32));
    }
    if (((*(nfc_dev)).dev_ref_count) > ((0 as u32))) {
        (*(nfc_dev)).dev_ref_count = (((*(nfc_dev)).dev_ref_count).wrapping_sub((((1 as i32)) as u32)));
    }
    (*(filp)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    mutex_unlock((((&raw mut (*(nfc_dev)).dev_ref_mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 830
#[unsafe(no_mangle)]
pub unsafe extern "C" fn validate_nfc_state_nci(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut nfc_gpio: *mut platform_gpio = (((&raw mut ((*(nfc_dev)).configs).gpio)) as *mut platform_gpio);
    if (!((*(nfc_dev)).secure_zone)) {
        if (!((gpio_get_value((*(nfc_gpio)).ven)) != 0)) {
            { {
}
_printk(((b"\x013NxpDrv: %s: ven low - nfcc powered off\n\0".as_ptr()) as *const u8), ((b"validate_nfc_state_nci\0".as_ptr()) as *const u8)) };
            return ((19 as i32)).wrapping_neg();
        }
    }
    if ((get_valid_gpio((((*(nfc_gpio)).dwl_req) as i32))) == ((1 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: fw download in-progress\n\0".as_ptr()) as *const u8), ((b"validate_nfc_state_nci\0".as_ptr()) as *const u8)) };
        return ((16 as i32)).wrapping_neg();
    }
    if (((((*(nfc_dev)).nfc_state) as i32)) != ((2 as i32))) {
        { {
}
_printk(((b"\x013NxpDrv: %s: fw download state\n\0".as_ptr()) as *const u8), ((b"validate_nfc_state_nci\0".as_ptr()) as *const u8)) };
        return ((16 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

