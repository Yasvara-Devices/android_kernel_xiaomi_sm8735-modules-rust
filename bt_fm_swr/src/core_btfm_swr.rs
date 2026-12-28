// ===========================================================================
// LAYER 1: Module Core Logic — btfm_swr
// Source: qcom/opensource/bt-kernel/soundwire/btfm_swr.c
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
    pub static mut btfm_swr_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut btfm_swr_major: i32 = 0 as i32;
    #[unsafe(no_mangle)]
    pub static mut pbtfmswr: *mut btfmswr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut btfmswr);
    pub static mut btfm_num_ports_open: i32 = 0 as i32;
    pub static bt_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.unlocked_ioctl = Some(btfm_swr_ioctl);
__init.compat_ioctl = Some(btfm_swr_ioctl);
__init } };
    pub static btfm_swr_id: [swr_device_id; 2] = unsafe { { let mut __init: [swr_device_id; 2] = core::mem::zeroed();
__init[0].name[0] = 98u8;
__init[0].name[1] = 116u8;
__init[0].name[2] = 102u8;
__init[0].name[3] = 109u8;
__init[0].name[4] = 115u8;
__init[0].name[5] = 119u8;
__init[0].name[6] = 114u8;
__init[0].name[7] = 95u8;
__init[0].name[8] = 115u8;
__init[0].name[9] = 108u8;
__init[0].name[10] = 97u8;
__init[0].name[11] = 118u8;
__init[0].name[12] = 101u8;
__init[0].driver_data = (0 as u64);
__init } };
    pub static btfm_swr_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 98u8;
__init[0].compatible[6] = 116u8;
__init[0].compatible[7] = 102u8;
__init[0].compatible[8] = 109u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 119u8;
__init[0].compatible[11] = 114u8;
__init[0].compatible[12] = 95u8;
__init[0].compatible[13] = 115u8;
__init[0].compatible[14] = 108u8;
__init[0].compatible[15] = 97u8;
__init[0].compatible[16] = 118u8;
__init[0].compatible[17] = 101u8;
__init } };
    pub static mut btfm_swr_driver: swr_driver = unsafe { { let mut __init: swr_driver = core::mem::zeroed();
__init.driver.name = ((b"btfmswr-driver\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (btfm_swr_dt_match))) as *const of_device_id);
__init.probe = Some(btfm_swr_probe);
__init.id_table = (((&raw const (btfm_swr_id))) as *const swr_device_id);
__init } };
}
pub use __globals::btfm_swr_class;
use __globals::btfm_swr_major;
pub use __globals::pbtfmswr;
use __globals::btfm_num_ports_open;
use __globals::bt_dev_fops;
use __globals::btfm_swr_id;
use __globals::btfm_swr_dt_match;
use __globals::btfm_swr_driver;

core::arch::global_asm!(".globl init_module\n.set init_module, btfm_swr_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, btfm_swr_exit");

// source line 40
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_get_bt_soc_index(mut chipset_ver: i32) -> i32 {
    match ((chipset_ver) as i128) {
        1075904768 | 1075905024 | 1076240640 | 1076437248 => '__kf_sw_1: {
            return (1 as i32);
        },
        1075839232 | 1075839233 | 1075839234 | 1075839235 | 1075839236 | 1075839237 | 1075839488 => '__kf_sw_1: {
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: no BT SOC id defined, returning GANGES\n\0".as_ptr()) as *const u8), ((b"btfm_get_bt_soc_index\0".as_ptr()) as *const u8)) };
            return (1 as i32);
        },
    }
    0 as i32
}

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_hw_init() -> i32 {
    let mut dev_num: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut chipset_ver: i32 = 0 as i32;
    let mut retry: u8 = 0 as u8;
    let mut reg_val: u8 = 0 as u8;
    '__lbl_err: {
        dev_num = (0 as u8);
        ret = (0 as i32);
        retry = (0 as u8);
        reg_val = (0 as u8);
        (0 as i32);
        if (*(pbtfmswr)).initialized {
            { {
}
_printk(((b"\x016%s: Already initialized\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8)) };
        }
        chipset_ver = btpower_get_chipset_version();
        (*(pbtfmswr)).soc_index = btfm_get_bt_soc_index(chipset_ver);
        { {
}
_printk(((b"\x016%s: chipset soc version:%x, soc index: %x\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8), chipset_ver, (*(pbtfmswr)).soc_index) };
        (*(pbtfmswr)).p_dai_port = (((((((&raw mut (slave_port))) as *mut soc_port_mapping)).wrapping_offset(((*(pbtfmswr)).soc_index) as isize))) as *mut soc_port_mapping);
        {
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                if !(((((retry) as i32)) < ((15 as i32)))) { break '__kf_loop_1; }
                ret = swr_get_logical_dev_num((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).p_dai_port)).ea, (((&raw mut (dev_num))) as *mut u8));
                if ((ret) == ((0 as i32))) {
                    break '__kf_loop_1;
                }
                usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
            }
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: error getting logical device num after retry %u\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8), ((retry) as i32)) };
            break '__lbl_err;
        }
        if ((btfm_num_ports_open) == ((0 as i32))) {
            { {
}
_printk(((b"\x016%s: Doing %d msec sleep before slave reset\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8), (10 as i32)) };
            msleep((((10 as i32)) as u32));
            { {
}
_printk(((b"\x016%s: Doing slave reset\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8)) };
            reg_val = (((128 as i32)) as u8);
            swr_write((*(pbtfmswr)).swr_slave, dev_num, (((68 as i32)) as u16), (((((&raw mut (reg_val))) as *mut u8)) as *const core::ffi::c_void));
            msleep((((20 as i32)) as u32));
            { {
}
_printk(((b"\x016%s: Done writing %x to SWR slave register\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8), ((reg_val) as i32)) };
            {
                retry = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = retry; let __nv = (__old).wrapping_add(1); retry = __nv; __old }; }
                    if !(((((retry) as i32)) < ((15 as i32)))) { break '__kf_loop_2; }
                    ret = swr_get_logical_dev_num((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).p_dai_port)).ea, (((&raw mut (dev_num))) as *mut u8));
                    if ((ret) == ((0 as i32))) {
                        break '__kf_loop_2;
                    }
                    usleep_range((((2000 as i32)) as u64), (((2100 as i32)) as u64));
                }
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: error getting logical dev num after slave reset retry %u\n\0".as_ptr()) as *const u8), ((b"btfm_swr_hw_init\0".as_ptr()) as *const u8), ((retry) as i32)) };
                break '__lbl_err;
            }
        }
        (*((*(pbtfmswr)).swr_slave)).dev_num = dev_num;
        (*(pbtfmswr)).initialized = ((1 as i32)) != 0;
    } // label: err
    return ret;
    0 as i32
}

// source line 141
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_enable_port(mut port_num: u8, mut ch_count: u8, mut sample_rate: u32, mut usecase: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut port_id: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut num_ch: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut ch_mask: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut ch_rate: [u32; 1] = core::mem::zeroed::<[u32; 1]>();
    let mut port_type: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut reg_val: i32 = (0 as i32);
    (*((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((port_num) as i32)).wrapping_sub((1 as i32)))) as u8);
    (*((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ch_count;
    (*((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((if ((((ch_count) as i32)) == ((2 as i32))) { (3 as i32) } else { (1 as i32) })) as u8);
    (*((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = sample_rate;
    (*((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = usecase;
    { {
}
_printk(((b"\x016%s: enabling port : %d, with num channels %d\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8), ((port_num) as i32), ((ch_count) as i32)) };
    if ((btfm_num_ports_open) == ((0 as i32))) {
        { {
}
_printk(((b"\x016%s: reading SWRS_SCP_STATUS\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8)) };
        swr_read((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).swr_slave)).dev_num, (((68 as i32)) as u16), (((((&raw mut (reg_val))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        { {
}
_printk(((b"\x016%s: read %d from SWRS_SCP_STATUS\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8), reg_val) };
    }
    ret = swr_connect_port((*(pbtfmswr)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (ch_rate))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), (((((((&raw mut (num_ch))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: swr_connect_port failed, error %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    { {
}
_printk(((b"\x016%s: calling swr_slvdev_datapath_control\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8)) };
    ret = swr_slvdev_datapath_control((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).swr_slave)).dev_num, ((1 as i32)) != 0);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: swr_slvdev_datapath_control failed\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8)) };
    }
    if ((ret) == ((0 as i32))) {
        { let __old = btfm_num_ports_open; let __nv = (__old).wrapping_add(1); btfm_num_ports_open = __nv; __old };
    }
    { {
}
_printk(((b"\x016%s: btfm_num_ports_open: %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_enable_port\0".as_ptr()) as *const u8), btfm_num_ports_open) };
    return ret;
}

// source line 192
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfm_swr_disable_port(mut port_num: u8, mut ch_count: u8, mut usecase: u8) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut port_id: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut ch_mask: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut port_type: [u8; 1] = core::mem::zeroed::<[u8; 1]>();
    let mut num_port: u8 = (((1 as i32)) as u8);
    let mut reg_val: i32 = (0 as i32);
    (*((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((((port_num) as i32)).wrapping_sub((1 as i32)))) as u8);
    (*((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((if ((((ch_count) as i32)) == ((2 as i32))) { (3 as i32) } else { (1 as i32) })) as u8);
    (*((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = usecase;
    { {
}
_printk(((b"\x016%s: reading SWRS_SCP_STATUS before disabling the port\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8)) };
    swr_read((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).swr_slave)).dev_num, (((68 as i32)) as u16), (((((&raw mut (reg_val))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
    { {
}
_printk(((b"\x016%s: read %d from SWRS_SCP_STATUS\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8), reg_val) };
    { {
}
_printk(((b"\x016%s: disabling port : %d\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8), ((port_num) as i32)) };
    ret = swr_disconnect_port((*(pbtfmswr)).swr_slave, (((((((&raw mut (port_id))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), num_port, (((((((&raw mut (ch_mask))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (((((((&raw mut (port_type))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: swr_disconnect_port port failed, error %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8), ret) };
    }
    { {
}
_printk(((b"\x016%s: calling swr_slvdev_datapath_control\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8)) };
    ret = swr_slvdev_datapath_control((*(pbtfmswr)).swr_slave, (*((*(pbtfmswr)).swr_slave)).dev_num, ((0 as i32)) != 0);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: swr_slvdev_datapath_control failed\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8)) };
    }
    if ((btfm_num_ports_open) > ((0 as i32))) {
        { let __old = btfm_num_ports_open; let __nv = (__old).wrapping_sub(1); btfm_num_ports_open = __nv; __old };
    }
    { {
}
_printk(((b"\x016%s: btfm_num_ports_open: %d\n\0".as_ptr()) as *const u8), ((b"btfm_swr_disable_port\0".as_ptr()) as *const u8), btfm_num_ports_open) };
    return ret;
}

// source line 233
unsafe extern "C" fn btfm_swr_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_swr_ioctl\0".as_ptr()) as *const u8)) };
    match ((cmd) as i128) {
        49068 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016%s: cmd BT_CMD_SLIM_TEST, call btfm_swr_hw_init\n\0".as_ptr()) as *const u8), ((b"btfm_swr_ioctl\0".as_ptr()) as *const u8)) };
            ret = btfm_swr_hw_init();
            break '__kf_sw_1;
        },
        _ => {}
    }
    return ((ret) as i64);
}

// source line 252
unsafe extern "C" fn btfm_swr_probe(mut pdev: *mut swr_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_dealloc: {
        '__lbl_register_err: {
            '__lbl_class_err: {
                '__lbl_device_err: {
                    ret = (0 as i32);
                    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                    pbtfmswr = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (48u64), (3264 as u32))) as *mut btfmswr);
                    if (!(!(pbtfmswr).is_null())) {
                        { {
}
_printk(((b"\x013%s: memory allocation to driver failed\n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                        return ((12 as i32)).wrapping_neg();
                    }
                    swr_set_dev_data(pdev, ((pbtfmswr) as *mut core::ffi::c_void));
                    (*(pbtfmswr)).swr_slave = pdev;
                    (*(pbtfmswr)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                    (*(pbtfmswr)).initialized = ((0 as i32)) != 0;
                    ret = btfm_swr_register_hw_ep(pbtfmswr);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: registration with ALSA failed, returning\n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                        break '__lbl_dealloc;
                    }
                    btfm_swr_major = register_chrdev((0 as u32), ((b"btfm_swr\0".as_ptr()) as *const u8), (((&raw const (bt_dev_fops))) as *const file_operations));
                    if ((btfm_swr_major) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013%s: %s: failed to allocate char dev\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_register_err;
                    }
                    btfm_swr_class = class_create(((b"btfmswr-dev\0".as_ptr()) as *const u8));
                    if __kforge_is_err(((btfm_swr_class) as *const core::ffi::c_void)) {
                        { {
}
_printk(((b"\x013%s: %s: coudn't create class\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_class_err;
                    }
                    if ((device_create(((btfm_swr_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((((btfm_swr_major) as u32)) << (((20 as i32)) as u32)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"btfmswr\0".as_ptr()) as *const u8))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
                        { {
}
_printk(((b"\x013%s: %s: failed to allocate char dev\n\n\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8), ((b"btfm_swr_probe\0".as_ptr()) as *const u8)) };
                        ret = ((1 as i32)).wrapping_neg();
                        break '__lbl_device_err;
                    }
                    return ret;
                } // label: device_err
                class_destroy(((btfm_swr_class) as *const class));
            } // label: class_err
            unregister_chrdev(((btfm_swr_major) as u32), ((b"btfm_swr\0".as_ptr()) as *const u8));
        } // label: register_err
        btfm_swr_unregister_hwep();
    } // label: dealloc
    kfree(((pbtfmswr) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 334
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn btfm_swr_init() -> i32 {
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_swr_init\0".as_ptr()) as *const u8)) };
    return swr_driver_register((((&raw mut (btfm_swr_driver))) as *mut swr_driver));
}

// source line 340
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn btfm_swr_exit() {
    { {
}
_printk(((b"\x016%s: \n\0".as_ptr()) as *const u8), ((b"btfm_swr_exit\0".as_ptr()) as *const u8)) };
    swr_driver_unregister((((&raw mut (btfm_swr_driver))) as *mut swr_driver));
}

