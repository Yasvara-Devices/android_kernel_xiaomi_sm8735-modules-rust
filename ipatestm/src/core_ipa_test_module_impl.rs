// ===========================================================================
// LAYER 1: Module Core Logic — ipa_test_module_impl
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_test_module/ipa_test_module_impl.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_ipatestm_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut p_exception_hdl_data: *mut exception_hdl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut exception_hdl_data);
    pub static mut to_ipa_devs: [*mut channel_dev; 5] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev); 5];
    pub static mut from_ipa_devs: [*mut channel_dev; 5] = [(core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev); 5];
    pub static mut ipa_test: *mut test_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut test_context);
    pub static mut rx_size: u64 = 0 as u64;
    pub static channel_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(channel_open);
__init.write = Some(channel_write);
__init.read = Some(channel_read);
__init } };
    pub static data_path_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(channel_open);
__init.read = Some(set_skb_for_user);
__init.write = Some(get_skb_from_user);
__init } };
    pub static ulso_data_path_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(channel_open);
__init.read = Some(set_skb_for_user);
__init.write = Some(get_ulso_skb_from_user);
__init } };
    #[unsafe(no_mangle)]
    pub static mut p_data_path_ctx: *mut datapath_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut datapath_ctx);
    #[unsafe(no_mangle)]
    pub static mut init_write_done_completion: bool = false;
    pub static exception_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.read = Some(exception_kfifo_read);
__init.write = Some(exception_kfifo_write);
__init } };
    pub static mut ipa_test_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static ipa_test_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.write = Some(ipa_test_write);
__init.read = Some(ipa_test_read);
__init.open = Some(ipa_test_open);
__init.release = Some(ipa_test_release);
__init.unlocked_ioctl = Some(ipa_test_ioctl);
__init } };
}
pub use __globals::p_exception_hdl_data;
use __globals::to_ipa_devs;
use __globals::from_ipa_devs;
use __globals::ipa_test;
use __globals::rx_size;
use __globals::channel_dev_fops;
use __globals::data_path_fops;
use __globals::ulso_data_path_fops;
pub use __globals::p_data_path_ctx;
pub use __globals::init_write_done_completion;
use __globals::exception_fops;
use __globals::ipa_test_class;
use __globals::ipa_test_fops;

core::arch::global_asm!(".globl init_module\n.set init_module, ipa_test_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, ipa_test_exit");

// source line 240
unsafe extern "C" fn test_alloc_mem(mut mem: *mut ipa_mem_buffer) {
    let mut dma_addr: u64 = 0 as u64;
    let mut pdev: *mut device = ipa3_get_pdev();
    if ((pdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))) {
        (*(mem)).base = dma_alloc_coherent(pdev, (((*(mem)).size) as u64), (((&raw mut (dma_addr))) as *mut u64), (3264 as u32));
        (*(mem)).phys_base = dma_addr;
    }
}

// source line 258
unsafe extern "C" fn test_free_mem(mut mem: *mut ipa_mem_buffer) {
    let mut dma_addr: u64 = (*(mem)).phys_base;
    let mut pdev: *mut device = ipa3_get_pdev();
    if (((dma_addr) != 0) && (((pdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))))) {
        dma_free_coherent(pdev, (((*(mem)).size) as u64), (*(mem)).base, dma_addr);
    }
    (*(mem)).phys_base = (0 as u64);
    (*(mem)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 271
#[unsafe(no_mangle)]
pub unsafe extern "C" fn print_buff(mut data: *mut core::ffi::c_void, mut size: u64) {
    let mut bytes_in_line: u8 = (((16 as i32)) as u8);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_lines: i32 = 0 as i32;
    let mut str: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut tmp: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    num_lines = (({ let __a: u64 = size; let __b: u64 = ((bytes_in_line) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    if (({ let __a: u64 = size; let __b: u64 = ((bytes_in_line) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) > ((0 as u64))) {
        { let __old = num_lines; let __nv = (__old).wrapping_add(1); num_lines = __nv; __old };
    }
    {
        (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_lines))) { break '__kf_loop_1; }
            (*((((&raw mut (str))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (0 as u8);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) < (((bytes_in_line) as i32)))) && (((((((((i).wrapping_mul(((bytes_in_line) as i32)))).wrapping_add(j))) as u64)) < (size))))) { break '__kf_loop_2; }
                    snprintf((((&raw mut (tmp))) as *mut u8), (4u64), ((b"%02x \0".as_ptr()) as *const u8), (((*(((data) as *mut u8)).wrapping_offset((((((i).wrapping_mul(((bytes_in_line) as i32)))).wrapping_add(j))) as isize))) as i32));
                    strlcat((((&raw mut (str))) as *mut u8), (((((&raw mut (tmp))) as *mut u8)) as *const u8), (256u64));
                }
            }
            {
                (0 as i32);
            }
        }
    }
}

// source line 296
unsafe extern "C" fn channel_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut channel_dev: *mut channel_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
    channel_dev = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut channel_dev) };
    {
        (0 as i32);
    }
    (*(filp)).private_data = ((channel_dev) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn insert_descriptors_into_rx_endpoints(mut count: u32) -> i32 {
    let mut rx_channel: *mut channel_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut res: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ipa_test)).num_rx_channels))) { break '__kf_loop_1; }
            rx_channel = (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset((i) as isize));
            if (!(((*(rx_channel)).rx_pool_inited) != 0)) {
                res = (0 as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                        let mut gsi_xfer: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
                        memset((((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                        (gsi_xfer).addr = ((((*(rx_channel)).mem).phys_base).wrapping_add(((((((j) as u32)).wrapping_mul(count))) as u64)));
                        { let __lp = ((&raw mut (gsi_xfer).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
                        (gsi_xfer).len = ((count) as u16);
                        (gsi_xfer).r#type = (0 as u32);
                        (gsi_xfer).xfer_user_data = ((((((*(rx_channel)).mem).phys_base).wrapping_add(((((((j) as u32)).wrapping_mul(count))) as u64)))) as *mut core::ffi::c_void);
                        {
                            (0 as i32);
                        }
                        { let __old = res; let __nv = (__old | (gsi_queue_xfer(((*(rx_channel)).ep).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem), ((1 as i32)) != 0))); res = __nv; __nv };
                        if (res) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa_test %s:%d gsi_queue_xfer failed %d\n\0".as_ptr()) as *const u8), ((b"insert_descriptors_into_rx_endpoints\0".as_ptr()) as *const u8), (333 as i32), res) };
                            }
                            return ((14 as i32)).wrapping_neg();
                        }
                    }
                }
                if ((res) == ((0 as i32))) {
                    (*(rx_channel)).rx_pool_inited = (1 as i32);
                }
            }
        }
    }
    return res;
}

// source line 346
unsafe extern "C" fn channel_write_gsi(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut channel_dev: *mut channel_dev = (((*(filp)).private_data) as *mut channel_dev);
    let mut res: i32 = (0 as i32);
    let mut data_address: *mut core::ffi::c_void = (((((*(channel_dev)).mem).base) as *mut u8).wrapping_offset(((((*(channel_dev)).mem_buff_index).wrapping_mul((2048 as i32)))) as isize) as *mut core::ffi::c_void);
    let mut data_phys_addr: u64 = ((((*(channel_dev)).mem).phys_base).wrapping_add((((((*(channel_dev)).mem_buff_index).wrapping_mul((2048 as i32)))) as u64)));
    let mut gsi_xfer: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    if ((count) > ({ let __a: u64 = rx_size; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
        { {
}
_printk(((b"\x013ipa_test %s:%d -----PROBLEM----- count=%zu RX_BUFF_SIZE=%lu\n\0".as_ptr()) as *const u8), ((b"channel_write_gsi\0".as_ptr()) as *const u8), (359 as i32), count, { let __a: u64 = rx_size; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
    }
    res = ((copy_from_user(data_address, ((buf) as *const core::ffi::c_void), count)) as i32);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d copy_from_user() failure.\n\0".as_ptr()) as *const u8), ((b"channel_write_gsi\0".as_ptr()) as *const u8), (364 as i32)) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    print_buff(data_address, count);
    {
        (0 as i32);
    }
    memset((((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (gsi_xfer).addr = data_phys_addr;
    { let __lp = ((&raw mut (gsi_xfer).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
    (gsi_xfer).len = ((count) as u16);
    (gsi_xfer).r#type = (0 as u32);
    {
        (0 as i32);
    }
    res = gsi_queue_xfer(((*(channel_dev)).ep).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d GSI xfer failed %d\n\0".as_ptr()) as *const u8), ((b"channel_write_gsi\0".as_ptr()) as *const u8), (383 as i32), res) };
        }
        return ((res) as i64);
    }
    (*(channel_dev)).mem_buff_index = { let __a: i32 = (((*(channel_dev)).mem_buff_index).wrapping_add((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    return ((count) as i64);
}

// source line 392
unsafe extern "C" fn channel_read_gsi(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut channel_dev: *mut channel_dev = (((*(filp)).private_data) as *mut channel_dev);
    let mut res: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut offset: u64 = (0 as u64);
    let mut xfer_notify: gsi_chan_xfer_notify = core::mem::zeroed::<gsi_chan_xfer_notify>();
    let mut max_retry: i32 = (10 as i32);
    let mut gsi_xfer: gsi_xfer_elem = core::mem::zeroed::<gsi_xfer_elem>();
    {
        (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (max_retry))) { break '__kf_loop_1; }
            res = gsi_poll_channel(((*(channel_dev)).ep).gsi_chan_hdl, (((&raw mut (xfer_notify))) as *mut gsi_chan_xfer_notify));
            if ((((res) != ((0 as i32)))) && (((res) != ((9 as i32))))) {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d gsi_poll_channel failed %d\n\0".as_ptr()) as *const u8), ((b"channel_read_gsi\0".as_ptr()) as *const u8), (409 as i32), res) };
                }
                return ((res) as i64);
            }
            if ((res) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            {
                (0 as i32);
            }
            msleep((((1000 as i32)) as u32));
        }
    }
    if ((i) == (max_retry)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d transfer not completed.\n\0".as_ptr()) as *const u8), ((b"channel_read_gsi\0".as_ptr()) as *const u8), (420 as i32)) };
        }
        return (0 as i64);
    }
    {
        (0 as i32);
    }
    offset = (((((xfer_notify).xfer_user_data) as u64)).wrapping_sub(((*(channel_dev)).mem).phys_base));
    res = ((copy_to_user(((buf) as *mut core::ffi::c_void), (((((((*(channel_dev)).mem).base) as *mut u8).wrapping_offset((offset) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((xfer_notify).bytes_xfered) as u64))) as i32);
    if ((res) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d copy_to_user() failed.\n\0".as_ptr()) as *const u8), ((b"channel_read_gsi\0".as_ptr()) as *const u8), (433 as i32)) };
        }
        return (0 as i64);
    }
    memset((((((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    (gsi_xfer).addr = (((xfer_notify).xfer_user_data) as u64);
    { let __lp = ((&raw mut (gsi_xfer).flags)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u16))); *__lp = __nv; __nv };
    (gsi_xfer).len = (({ let __a: u64 = rx_size; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    (gsi_xfer).r#type = (0 as u32);
    (gsi_xfer).xfer_user_data = (xfer_notify).xfer_user_data;
    {
        (0 as i32);
    }
    res = gsi_queue_xfer(((*(channel_dev)).ep).gsi_chan_hdl, (((1 as i32)) as u16), (((&raw mut (gsi_xfer))) as *mut gsi_xfer_elem), ((1 as i32)) != 0);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_queue_xfer failed %d\n\0".as_ptr()) as *const u8), ((b"channel_read_gsi\0".as_ptr()) as *const u8), (448 as i32), res) };
        }
        return (0 as i64);
    }
    msleep((((20 as i32)) as u32));
    {
        (0 as i32);
    }
    return (((xfer_notify).bytes_xfered) as i64);
}

// source line 458
unsafe extern "C" fn channel_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    return channel_write_gsi(filp, buf, count, f_pos);
}

// source line 464
unsafe extern "C" fn channel_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    return channel_read_gsi(filp, buf, count, f_pos);
}

// source line 512
#[unsafe(no_mangle)]
pub unsafe extern "C" fn create_channel_device_by_type(mut index: i32, mut dev_name: *const u8, mut channel_dev_ptr: *mut *mut channel_dev, mut mem_size: u64, mut r#type: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut name: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut channel_dev: *mut channel_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_create_channel_device_failure: {
        '__lbl_create_class_failure: {
            '__lbl_alloc_chrdev_failure: {
                '__lbl_device_create_failure: {
                    '__lbl_invalid_type_err: {
                        '__lbl_cdev_add_failure: {
                            channel_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
                            scnprintf((((&raw mut (name))) as *mut u8), (20u64), ((b"%s_%d\0".as_ptr()) as *const u8), dev_name, index);
                            {
                                (0 as i32);
                            }
                            (*(channel_dev_ptr)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((512u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((512u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut channel_dev);
                            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev)) == ((*(channel_dev_ptr)))) {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d kzalloc err for channel dev\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (531 as i32)) };
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_create_channel_device_failure;
                            }
                            channel_dev = (*(channel_dev_ptr));
                            sized_strscpy((((&raw mut (*(channel_dev)).name)) as *mut u8), (((((&raw mut (name))) as *mut u8)) as *const u8), (((20 as i32)) as u64));
                            {
                                (0 as i32);
                            }
                            ((*(channel_dev)).mem).size = ((mem_size) as u32);
                            test_alloc_mem((((&raw mut (*(channel_dev)).mem)) as *mut ipa_mem_buffer));
                            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) == (((*(channel_dev)).mem).base)) {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d data fifo alloc fail\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (545 as i32)) };
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_create_channel_device_failure;
                            }
                            {
                                (0 as i32);
                            }
                            memset(((*(channel_dev)).mem).base, (187 as i32), ((((*(channel_dev)).mem).size) as u64));
                            (*(channel_dev)).mem_buff_index = (0 as i32);
                            (*(channel_dev)).test = ipa_test;
                            (*(channel_dev)).class = class_create((((((&raw mut (*(channel_dev)).name)) as *mut u8)) as *const u8));
                            if __kforge_is_err((((*(channel_dev)).class) as *const core::ffi::c_void)) {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d :class_create() err.\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (561 as i32)) };
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_create_class_failure;
                            }
                            ret = alloc_chrdev_region((((&raw mut (*(channel_dev)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), (((((&raw mut (*(channel_dev)).name)) as *mut u8)) as *const u8));
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d alloc_chrdev_region err.\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (568 as i32)) };
                                }
                                ret = ((12 as i32)).wrapping_neg();
                                break '__lbl_alloc_chrdev_failure;
                            }
                            (*(channel_dev)).dev = device_create((((*(channel_dev)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(channel_dev)).dev_num, ((channel_dev) as *mut core::ffi::c_void), (((((&raw mut (*(channel_dev)).name)) as *mut u8)) as *const u8));
                            if __kforge_is_err((((*(channel_dev)).dev) as *const core::ffi::c_void)) {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d device_create err.\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (576 as i32)) };
                                }
                                ret = ((19 as i32)).wrapping_neg();
                                break '__lbl_device_create_failure;
                            }
                            match ((r#type) as i128) {
                                0 => '__kf_sw_1: {
                                    cdev_init((((&raw mut (*(channel_dev)).cdev)) as *mut cdev), (((&raw const (channel_dev_fops))) as *const file_operations));
                                    break '__kf_sw_1;
                                },
                                1 => '__kf_sw_1: {
                                    cdev_init((((&raw mut (*(channel_dev)).cdev)) as *mut cdev), (((&raw const (data_path_fops))) as *const file_operations));
                                    break '__kf_sw_1;
                                },
                                2 => '__kf_sw_1: {
                                    cdev_init((((&raw mut (*(channel_dev)).cdev)) as *mut cdev), (((&raw const (ulso_data_path_fops))) as *const file_operations));
                                    break '__kf_sw_1;
                                },
                                _ => '__kf_sw_1: {
                                    {
                                        { {
}
_printk(((b"\x013ipa_test %s:%d Wrong fops type\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (591 as i32)) };
                                    }
                                    ret = ((22 as i32)).wrapping_neg();
                                    break '__lbl_invalid_type_err;
                                },
                            }
                            ((*(channel_dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                            ret = cdev_add((((&raw mut (*(channel_dev)).cdev)) as *mut cdev), (*(channel_dev)).dev_num, (((1 as i32)) as u32));
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013ipa_test %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (599 as i32), (ret).wrapping_neg()) };
                                }
                                ret = ((19 as i32)).wrapping_neg();
                                break '__lbl_cdev_add_failure;
                            }
                            if (!((ret) != 0)) {
                                (0 as i32);
                            }
                            return (0 as i32);
                        } // label: cdev_add_failure
                        memset((((((&raw mut (*(channel_dev)).cdev)) as *mut cdev)) as *mut core::ffi::c_void), (0 as i32), (104u64));
                    } // label: invalid_type_err
                    device_destroy((((*(channel_dev)).class) as *const class), (*(channel_dev)).dev_num);
                } // label: device_create_failure
                unregister_chrdev_region((*(channel_dev)).dev_num, (((1 as i32)) as u32));
            } // label: alloc_chrdev_failure
            class_destroy((((*(channel_dev)).class) as *const class));
        } // label: create_class_failure
        test_free_mem((((&raw mut (*(channel_dev)).mem)) as *mut ipa_mem_buffer));
    } // label: create_channel_device_failure
    kfree(((channel_dev) as *const core::ffi::c_void));
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device %d, name %s creation FAILED.\n\0".as_ptr()) as *const u8), ((b"create_channel_device_by_type\0".as_ptr()) as *const u8), (623 as i32), index, (((&raw mut (*(channel_dev)).name)) as *mut u8)) };
    }
    return ret;
    0 as i32
}

// source line 628
#[unsafe(no_mangle)]
pub unsafe extern "C" fn create_channel_device(mut index: i32, mut dev_name: *const u8, mut channel_dev_ptr: *mut *mut channel_dev, mut mem_size: u64) -> i32 {
    return create_channel_device_by_type(index, dev_name, channel_dev_ptr, mem_size, (0 as u32));
}

// source line 663
#[unsafe(no_mangle)]
pub unsafe extern "C" fn datapath_ds_init() -> i32 {
    let mut res: i32 = (0 as i32);
    rx_size = (((32768 as i32)) as u64);
    p_data_path_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((112u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut datapath_ctx);
    if (!(!(p_data_path_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kzalloc returned error (%d)\n\0".as_ptr()) as *const u8), ((b"datapath_ds_init\0".as_ptr()) as *const u8), (670 as i32), res) };
        }
        return res;
    }
    {
        (0 as i32);
    }
    res = __kfifo_int_must_check_helper({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_alloc(__kfifo, (((120 as u64)) as u32), (1u64), (3264 as u32)) });
    if (((0 as i32)) != (res)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kfifo_alloc returned error (%d)\n\0".as_ptr()) as *const u8), ((b"datapath_ds_init\0".as_ptr()) as *const u8), (679 as i32), res) };
        }
        kfree(((p_data_path_ctx) as *const core::ffi::c_void));
        return res;
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex), ((b"&p_data_path_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    init_completion((((&raw mut (*(p_data_path_ctx)).ipa_receive_completion)) as *mut completion));
    {
        (0 as i32);
    }
    return res;
}

// source line 692
unsafe extern "C" fn datapath_create_skb(mut buf: *const u8, mut size: u64) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        (0 as i32);
    }
    skb = alloc_skb(((size) as u32), (3264 as u32));
    if core::hint::unlikely((!(!(skb).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    {
        (0 as i32);
    }
    data = ((skb_put(skb, ((size) as u32))) as *mut u8);
    if core::hint::unlikely((!(!(data).is_null()))) {
        kfree_skb(skb);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    {
        (0 as i32);
    }
    (*(skb)).csum = csum_and_copy_from_user(((buf) as *const core::ffi::c_void), ((data) as *mut core::ffi::c_void), ((size) as i32));
    if (!(((*(skb)).csum) != 0)) {
        kfree_skb(skb);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    {
        (0 as i32);
    }
    print_buff((((*(skb)).data) as *mut core::ffi::c_void), size);
    {
        (0 as i32);
    }
    return skb;
}

// source line 728
unsafe extern "C" fn ulso_create_skb(mut buf: *const u8, mut size: u64) -> *mut sk_buff {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        (0 as i32);
    }
    skb = datapath_create_skb(buf, size);
    if core::hint::unlikely((!(!(skb).is_null()))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    }
    skb_increase_gso_size(((skb_end_pointer(((skb) as *const sk_buff))) as *mut skb_shared_info), (((1 as i32)) as u16));
    {
        (0 as i32);
    }
    return skb;
}

// source line 746
unsafe extern "C" fn datapath_read_data(mut element: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
    }
    mutex_lock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
    reinit_completion((((&raw mut (*(p_data_path_ctx)).ipa_receive_completion)) as *mut completion));
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    if ({ let mut __tmpq: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
((((((*(__tmpq)).kfifo).r#in) == (((*(__tmpq)).kfifo).out))) as i32) }) != 0 {
        {
            (0 as i32);
        }
        mutex_unlock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
        {
            (0 as i32);
        }
        res = ((wait_for_completion_timeout((((&raw mut (*(p_data_path_ctx)).ipa_receive_completion)) as *mut completion), msecs_to_jiffies((((2000 as i32)) as u32)))) as i32);
        {
            (0 as i32);
        }
        if (!((res) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d Error in wait_for_ipa_receive_completion\n\0".as_ptr()) as *const u8), ((b"datapath_read_data\0".as_ptr()) as *const u8), (765 as i32)) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
        }
        mutex_lock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
    }
    res = ((__kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
let mut __buf: *mut core::ffi::c_void = element;
let mut __n: u64 = ((size) as u64);
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) })) as i32);
    if ((res) != (size)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d Error in taking out an element\n\0".as_ptr()) as *const u8), ((b"datapath_read_data\0".as_ptr()) as *const u8), (773 as i32)) };
        }
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d unlocking lock\n\0".as_ptr()) as *const u8), ((b"datapath_read_data\0".as_ptr()) as *const u8), (774 as i32)) };
        }
        mutex_unlock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    mutex_unlock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
    return res;
}

// source line 785
unsafe extern "C" fn datapath_write_fifo(mut element: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut res: i32 = 0 as i32;
    {
        (0 as i32);
    }
    mutex_lock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    res = (({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
let mut __buf: *const core::ffi::c_void = (((((&raw mut (element))) as *mut *mut core::ffi::c_void)) as *const core::ffi::c_void);
let mut __n: u64 = ((size) as u64);
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) }) as i32);
    {
        (0 as i32);
    }
    if ((res) != (size)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d Error in saving element\n\0".as_ptr()) as *const u8), ((b"datapath_write_fifo\0".as_ptr()) as *const u8), (798 as i32)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
    }
    complete((((&raw mut (*(p_data_path_ctx)).ipa_receive_completion)) as *mut completion));
    {
        (0 as i32);
    }
    mutex_unlock((((&raw mut (*(p_data_path_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 814
unsafe extern "C" fn get_skb_from_user(mut filp: *mut file, mut buf: *const u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut res: i32 = (0 as i32);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    skb = datapath_create_skb(buf, size);
    if (!(!(skb).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    init_completion((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion));
    {
        (0 as i32);
    }
    res = ipa_tx_dp((((63 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
    {
        (0 as i32);
    }
    res = ((wait_for_completion_timeout((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion), msecs_to_jiffies((((2000 as i32)) as u32)))) as i32);
    {
        (0 as i32);
    }
    if (!((res) != 0)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        (0 as i32);
    }
    return ((size) as i64);
}

// source line 851
unsafe extern "C" fn get_ulso_skb_from_user(mut filp: *mut file, mut buf: *const u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut res: i32 = (0 as i32);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    skb = ulso_create_skb(buf, size);
    if (!(!(skb).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(init_write_done_completion)) {
        init_completion((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion));
        init_write_done_completion = ((1 as i32)) != 0;
    } else {
        reinit_completion((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion));
    }
    {
        (0 as i32);
    }
    res = ipa_tx_dp((((63 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
    {
        (0 as i32);
    }
    res = ((wait_for_completion_timeout((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion), msecs_to_jiffies((((2000 as i32)) as u32)))) as i32);
    {
        (0 as i32);
    }
    if (!((res) != 0)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        (0 as i32);
    }
    return ((size) as i64);
}

// source line 890
unsafe extern "C" fn set_skb_for_user(mut filp: *mut file, mut buf: *mut u8, mut size: u64, mut p_pos: *mut i64) -> i64 {
    let mut res: i32 = 0 as i32;
    let mut p_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    if ((datapath_read_data((((((&raw mut (p_skb))) as *mut *mut sk_buff)) as *mut core::ffi::c_void), (((8u64)) as i32))) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d error in datapath_read_data\n\0".as_ptr()) as *const u8), ((b"set_skb_for_user\0".as_ptr()) as *const u8), (903 as i32)) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    print_buff((((*(p_skb)).data) as *mut core::ffi::c_void), size);
    {
        (0 as i32);
    }
    res = ((copy_to_user(((buf) as *mut core::ffi::c_void), (((*(p_skb)).data) as *const core::ffi::c_void), size)) as i32);
    kfree_skb(p_skb);
    return ((res) as i64);
}

// source line 915
unsafe extern "C" fn datapath_ds_clean() {
    { let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
{ let __lp = ((&raw mut ((*(__tmp)).kfifo).r#in)) as *mut u32; let __v: u32 = { let __lp = ((&raw mut ((*(__tmp)).kfifo).out)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v }; *__lp = __v; __v } };
}

// source line 925
unsafe extern "C" fn datapath_exit() {
    { let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_data_path_ctx)).fifo)) as *mut kfifo_rec_ptr_2);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_free(__kfifo);
 };
    kfree(((p_data_path_ctx) as *const core::ffi::c_void));
    p_data_path_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut datapath_ctx);
}

// source line 938
unsafe extern "C" fn notify_ipa_write_done(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    {
        (0 as i32);
    }
    if ((evt) == ((((1 as i32)) as u32))) {
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        print_buff((((*(((data) as *mut sk_buff))).data) as *mut core::ffi::c_void), (((*(((data) as *mut sk_buff))).len) as u64));
        kfree_skb(((data) as *mut sk_buff));
        complete((((&raw mut (*(p_data_path_ctx)).write_done_completion)) as *mut completion));
    } else {
        {
            (0 as i32);
        }
    }
}

// source line 965
unsafe extern "C" fn notify_ipa_received(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut p_skb: *mut sk_buff = ((data) as *mut sk_buff);
    {
        (0 as i32);
    }
    if ((evt) == ((0 as u32))) {
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        print_buff((((*(p_skb)).data) as *mut core::ffi::c_void), (((*(p_skb)).len) as u64));
        datapath_write_fifo(((p_skb) as *mut core::ffi::c_void), (((8u64)) as i32));
    } else {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d Error: wrong event %d\0".as_ptr()) as *const u8), ((b"notify_ipa_received\0".as_ptr()) as *const u8), (980 as i32), evt) };
        }
    }
}

// source line 984
unsafe extern "C" fn ipa_test_gsi_evt_ring_err_cb(mut notify: *mut gsi_evt_err_notify) {
    if !(notify).is_null() {
        match (((*(notify)).evt_id) as i128) {
            0 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_EVT_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (989 as i32)) };
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_EVT_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (992 as i32)) };
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_EVT_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (995 as i32)) };
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_EVT_EVT_RING_EMPTY_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (998 as i32)) };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Unexpected err evt: %d\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_evt_ring_err_cb\0".as_ptr()) as *const u8), (1001 as i32), (*(notify)).evt_id) };
                }
            },
        }
    }
    return;
}

// source line 1007
unsafe extern "C" fn ipa_test_gsi_chan_err_cb(mut notify: *mut gsi_chan_err_notify) {
    if !(notify).is_null() {
        match (((*(notify)).evt_id) as i128) {
            0 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_INVALID_TRE_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1012 as i32)) };
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_NON_ALLOCATED_EVT_ACCESS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1015 as i32)) };
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_OUT_OF_BUFFERS_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1018 as i32)) };
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_OUT_OF_RESOURCES_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1021 as i32)) };
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_UNSUPPORTED_INTER_EE_OP_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1024 as i32)) };
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Received GSI_CHAN_HWO_1_ERR\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1027 as i32)) };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Unexpected err ch: %d\n\0".as_ptr()) as *const u8), ((b"ipa_test_gsi_chan_err_cb\0".as_ptr()) as *const u8), (1030 as i32), (*(notify)).evt_id) };
                }
            },
        }
    }
    return;
}

// source line 1036
unsafe extern "C" fn ipa_test_gsi_irq_notify_cb(mut notify: *mut gsi_chan_xfer_notify) {
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
}

// source line 1043
#[unsafe(no_mangle)]
pub unsafe extern "C" fn connect_ipa_to_apps(mut rx_ep: *mut test_endpoint_sys, mut client: u32, mut pipe_index: u32, mut ipa_gsi_hdl: u64) -> i32 {
    let mut res: i32 = (0 as i32);
    let mut dma_addr: u64 = 0 as u64;
    let mut gsi_ep_config: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut pdev: *mut device = ipa3_get_pdev();
    if (!(!(pdev).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d IPA module not initialized\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1056 as i32)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(rx_ep)).gsi_evt_ring_props)) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    ((*(rx_ep)).gsi_evt_ring_props).intf = (((2 as i32)) as u32);
    ((*(rx_ep)).gsi_evt_ring_props).intr = (((1 as i32)) as u32);
    ((*(rx_ep)).gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
    ((*(rx_ep)).gsi_evt_ring_props).ring_len = (((4096 as i32)) as u32);
    ((*(rx_ep)).gsi_evt_ring_props).ring_base_vaddr = dma_alloc_coherent(pdev, (((4096 as i32)) as u64), (((&raw mut (dma_addr))) as *mut u64), (0 as u32));
    ((*(rx_ep)).gsi_evt_ring_props).ring_base_addr = dma_addr;
    ((*(rx_ep)).gsi_evt_ring_props).int_modt = (((3200 as i32)) as u16);
    ((*(rx_ep)).gsi_evt_ring_props).int_modc = (((1 as i32)) as u8);
    ((*(rx_ep)).gsi_evt_ring_props).rp_update_addr = (0 as u64);
    ((*(rx_ep)).gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
    ((*(rx_ep)).gsi_evt_ring_props).err_cb = Some(ipa_test_gsi_evt_ring_err_cb);
    ((*(rx_ep)).gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    res = gsi_alloc_evt_ring((((&raw mut (*(rx_ep)).gsi_evt_ring_props)) as *mut gsi_evt_ring_props), ipa_gsi_hdl, (((&raw mut (*(rx_ep)).gsi_evt_ring_hdl)) as *mut u64));
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1082 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(rx_ep)).gsi_channel_props)) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    ((*(rx_ep)).gsi_channel_props).prot = (((2 as i32)) as u32);
    ((*(rx_ep)).gsi_channel_props).dir = (0 as u32);
    gsi_ep_config = ipa_get_gsi_ep_info(client);
    if (!(!(gsi_ep_config).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d invalid gsi_ep_config\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1092 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    ((*(rx_ep)).gsi_channel_props).ch_id = (((*(gsi_ep_config)).ipa_gsi_chan_num) as u8);
    ((*(rx_ep)).gsi_channel_props).evt_ring_hdl = (*(rx_ep)).gsi_evt_ring_hdl;
    ((*(rx_ep)).gsi_channel_props).re_size = (((16 as i32)) as u32);
    ((*(rx_ep)).gsi_channel_props).ring_len = (((4096 as i32)) as u32);
    ((*(rx_ep)).gsi_channel_props).ring_base_vaddr = dma_alloc_coherent(pdev, (((4096 as i32)) as u64), (((&raw mut (dma_addr))) as *mut u64), (0 as u32));
    if (!(!(((*(rx_ep)).gsi_channel_props).ring_base_vaddr).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d connect_ipa_to_apps: falied to alloc GSI ring\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1105 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    ((*(rx_ep)).gsi_channel_props).ring_base_addr = dma_addr;
    ((*(rx_ep)).gsi_channel_props).use_db_eng = (0 as u32);
    ((*(rx_ep)).gsi_channel_props).max_prefetch = (0 as u32);
    ((*(rx_ep)).gsi_channel_props).low_weight = (((1 as i32)) as u8);
    ((*(rx_ep)).gsi_channel_props).chan_user_data = ((rx_ep) as *mut core::ffi::c_void);
    if ((ipa_get_hw_type()) >= ((((19 as i32)) as u32))) {
        ((*(rx_ep)).gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
    }
    ((*(rx_ep)).gsi_channel_props).err_cb = Some(ipa_test_gsi_chan_err_cb);
    ((*(rx_ep)).gsi_channel_props).xfer_cb = Some(ipa_test_gsi_irq_notify_cb);
    res = gsi_alloc_channel((((&raw mut (*(rx_ep)).gsi_channel_props)) as *mut gsi_chan_props), ipa_gsi_hdl, (((&raw mut (*(rx_ep)).gsi_chan_hdl)) as *mut u64));
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1122 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(rx_ep)).gsi_valid = ((1 as i32)) != 0;
    res = ipa3_sys_update_gsi_hdls(pipe_index, (*(rx_ep)).gsi_chan_hdl, (*(rx_ep)).gsi_evt_ring_hdl);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_sys_update_gsi_hdls failed %d\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1129 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    res = gsi_start_channel((*(rx_ep)).gsi_chan_hdl);
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1135 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
    }
    res = gsi_config_channel_mode((*(rx_ep)).gsi_chan_hdl, (((1 as i32)) as u32));
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_config_channel_mode failed %d\n\0".as_ptr()) as *const u8), ((b"connect_ipa_to_apps\0".as_ptr()) as *const u8), (1142 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn connect_apps_to_ipa(mut tx_ep: *mut test_endpoint_sys, mut client: u32, mut pipe_index: u32, mut desc_fifo: *mut ipa_mem_buffer, mut ipa_gsi_hdl: u64) -> i32 {
    let mut res: i32 = (0 as i32);
    let mut dma_addr: u64 = 0 as u64;
    let mut gsi_ep_config: *const ipa_gsi_ep_config = (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_gsi_ep_config);
    let mut pdev: *mut device = ipa3_get_pdev();
    if (!(!(pdev).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d IPA module not initialized\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1162 as i32)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(tx_ep)).gsi_evt_ring_props)) as *mut gsi_evt_ring_props)) as *mut core::ffi::c_void), (0 as i32), (128u64));
    ((*(tx_ep)).gsi_evt_ring_props).intf = (((2 as i32)) as u32);
    ((*(tx_ep)).gsi_evt_ring_props).intr = (((1 as i32)) as u32);
    ((*(tx_ep)).gsi_evt_ring_props).re_size = (((16 as i32)) as u32);
    ((*(tx_ep)).gsi_evt_ring_props).ring_len = (((4096 as i32)) as u32);
    ((*(tx_ep)).gsi_evt_ring_props).ring_base_vaddr = dma_alloc_coherent(pdev, (((4096 as i32)) as u64), (((&raw mut (dma_addr))) as *mut u64), (0 as u32));
    ((*(tx_ep)).gsi_evt_ring_props).ring_base_addr = dma_addr;
    ((*(tx_ep)).gsi_evt_ring_props).int_modt = (((3200 as i32)) as u16);
    ((*(tx_ep)).gsi_evt_ring_props).int_modc = (((1 as i32)) as u8);
    ((*(tx_ep)).gsi_evt_ring_props).rp_update_addr = (0 as u64);
    ((*(tx_ep)).gsi_evt_ring_props).exclusive = ((1 as i32)) != 0;
    ((*(tx_ep)).gsi_evt_ring_props).err_cb = Some(ipa_test_gsi_evt_ring_err_cb);
    ((*(tx_ep)).gsi_evt_ring_props).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    res = gsi_alloc_evt_ring((((&raw mut (*(tx_ep)).gsi_evt_ring_props)) as *mut gsi_evt_ring_props), ipa_gsi_hdl, (((&raw mut (*(tx_ep)).gsi_evt_ring_hdl)) as *mut u64));
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_alloc_evt_ring failed %d\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1188 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(tx_ep)).gsi_channel_props)) as *mut gsi_chan_props)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    ((*(tx_ep)).gsi_channel_props).prot = (((2 as i32)) as u32);
    ((*(tx_ep)).gsi_channel_props).dir = (((1 as i32)) as u32);
    gsi_ep_config = ipa_get_gsi_ep_info(client);
    if (!(!(gsi_ep_config).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d invalid gsi_ep_config\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1197 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    ((*(tx_ep)).gsi_channel_props).ch_id = (((*(gsi_ep_config)).ipa_gsi_chan_num) as u8);
    ((*(tx_ep)).gsi_channel_props).evt_ring_hdl = (*(tx_ep)).gsi_evt_ring_hdl;
    ((*(tx_ep)).gsi_channel_props).re_size = (((16 as i32)) as u32);
    ((*(tx_ep)).gsi_channel_props).ring_len = (((4096 as i32)) as u32);
    ((*(tx_ep)).gsi_channel_props).ring_base_vaddr = dma_alloc_coherent(pdev, (((4096 as i32)) as u64), (((&raw mut (dma_addr))) as *mut u64), (0 as u32));
    if (!(!(((*(tx_ep)).gsi_channel_props).ring_base_vaddr).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d connect_apps_to_ipa: falied to alloc GSI ring\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1210 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    ((*(tx_ep)).gsi_channel_props).ring_base_addr = dma_addr;
    ((*(tx_ep)).gsi_channel_props).use_db_eng = (0 as u32);
    ((*(tx_ep)).gsi_channel_props).max_prefetch = (0 as u32);
    ((*(tx_ep)).gsi_channel_props).low_weight = (((1 as i32)) as u8);
    ((*(tx_ep)).gsi_channel_props).chan_user_data = ((tx_ep) as *mut core::ffi::c_void);
    if ((ipa_get_hw_type()) >= ((((19 as i32)) as u32))) {
        ((*(tx_ep)).gsi_channel_props).db_in_bytes = (((1 as i32)) as u8);
    }
    ((*(tx_ep)).gsi_channel_props).err_cb = Some(ipa_test_gsi_chan_err_cb);
    ((*(tx_ep)).gsi_channel_props).xfer_cb = Some(ipa_test_gsi_irq_notify_cb);
    res = gsi_alloc_channel((((&raw mut (*(tx_ep)).gsi_channel_props)) as *mut gsi_chan_props), ipa_gsi_hdl, (((&raw mut (*(tx_ep)).gsi_chan_hdl)) as *mut u64));
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_alloc_channel failed %d\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1227 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(tx_ep)).gsi_valid = ((1 as i32)) != 0;
    res = ipa3_sys_update_gsi_hdls(pipe_index, (*(tx_ep)).gsi_chan_hdl, (*(tx_ep)).gsi_evt_ring_hdl);
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_sys_update_gsi_hdls failed %d\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1234 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    res = gsi_start_channel((*(tx_ep)).gsi_chan_hdl);
    if ((res) != ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_start_channel failed %d\n\0".as_ptr()) as *const u8), ((b"connect_apps_to_ipa\0".as_ptr()) as *const u8), (1240 as i32), res) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1247
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_ipa_endpoint(mut ipa_ep_cfg: *mut ipa_ep_cfg, mut mode: u32) -> i32 {
    let mut DEFAULT_ROUTING_TABLE_NAME: *const u8 = ((b"LAN\0".as_ptr()) as *const u8);
    let mut DEFAULT_CLIENT: u32 = (((71 as i32)) as u32);
    let mut rt_rule: *mut ipa_ioc_add_rt_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule);
    let mut rt_rule_entry: *mut ipa_rt_rule_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_rt_rule_add);
    let mut rt_lookup: ipa_ioc_get_rt_tbl = core::mem::zeroed::<ipa_ioc_get_rt_tbl>();
    memset(((ipa_ep_cfg) as *mut core::ffi::c_void), (0 as i32), (192u64));
    ((*(ipa_ep_cfg)).mode).mode = mode;
    rt_rule = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((224 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((224 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_rt_rule);
    if (!(!(rt_rule).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d Allocation failure.\n\0".as_ptr()) as *const u8), ((b"configure_ipa_endpoint\0".as_ptr()) as *const u8), (1263 as i32)) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(rt_rule)).commit = (((1 as i32)) as u8);
    (*(rt_rule)).num_rules = (((1 as i32)) as u8);
    (*(rt_rule)).ip = (0 as u32);
    sized_strscpy((((&raw mut (*(rt_rule)).rt_tbl_name)) as *mut u8), DEFAULT_ROUTING_TABLE_NAME, (((32 as i32)) as u64));
    rt_rule_entry = (((((((&raw mut (*(rt_rule)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_rt_rule_add);
    (*(rt_rule_entry)).at_rear = (((1 as i32)) as u8);
    ((*(rt_rule_entry)).rule).dst = DEFAULT_CLIENT;
    if (ipa_add_rt_rule(rt_rule)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_add_rt_rule() failure.\n\0".as_ptr()) as *const u8), ((b"configure_ipa_endpoint\0".as_ptr()) as *const u8), (1280 as i32)) };
        }
    }
    {
        (0 as i32);
    }
    memset((((((&raw mut (rt_lookup))) as *mut ipa_ioc_get_rt_tbl)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    (rt_lookup).ip = (0 as u32);
    sized_strscpy((((&raw mut (rt_lookup).name)) as *mut u8), DEFAULT_ROUTING_TABLE_NAME, (((32 as i32)) as u64));
    if (ipa3_get_rt_tbl((((&raw mut (rt_lookup))) as *mut ipa_ioc_get_rt_tbl))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_get_rt_tbl() failure.\n\0".as_ptr()) as *const u8), ((b"configure_ipa_endpoint\0".as_ptr()) as *const u8), (1297 as i32)) };
        }
    }
    ((*(ipa_ep_cfg)).route).rt_tbl_hdl = (rt_lookup).hdl;
    if (ipa_put_rt_tbl((rt_lookup).hdl)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_put_rt_tbl() failure.\n\0".as_ptr()) as *const u8), ((b"configure_ipa_endpoint\0".as_ptr()) as *const u8), (1305 as i32)) };
        }
    }
    return (0 as i32);
}

// source line 1320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_1() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        {
            (0 as i32);
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 1376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_2() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((71 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((71 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).hdr).hdr_len = (((14 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_5() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).hdr).hdr_len = (((6 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_additional_const_len = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).hdr).hdr_len = (((22 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_additional_const_len = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((11 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).hdr).hdr_len = (((22 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_additional_const_len = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((11 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((71 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((71 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 1678
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_6() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 1738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_8() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        {
            (0 as i32);
        }
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((4 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((5 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).src_pipe_index = (((6 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).dest_pipe_index = (((7 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).src_pipe_index = (((8 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).dest_pipe_index = (((9 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).dma_ep).src_pipe_index = (((10 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).dma_ep).dest_pipe_index = (((11 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((14 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((15 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).src_pipe_index = (((16 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).dest_pipe_index = (((17 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).src_pipe_index = (((18 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).dest_pipe_index = (((19 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (((30 as i32)) as u32);
        if ((ipa_get_hw_type()) >= ((((16 as i32)) as u32))) {
            { let __lp = ((&raw mut ((ipa_ep_cfg).aggr).aggr_time_limit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((68 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((68 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((69 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((2 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((2 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((67 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((70 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((70 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 1933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_9() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut mode: u32 = 0 as u32;
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        mode = (0 as u32);
        res = ipa_set_aggr_mode(mode);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = ipa_set_single_ndp_per_mbim(((1 as i32)) != 0);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        {
            (0 as i32);
        }
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((4 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((5 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).src_pipe_index = (((6 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).dest_pipe_index = (((7 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).src_pipe_index = (((8 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).dest_pipe_index = (((9 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).dma_ep).src_pipe_index = (((10 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).dma_ep).dest_pipe_index = (((11 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((14 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((15 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).src_pipe_index = (((16 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).dma_ep).dest_pipe_index = (((17 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).src_pipe_index = (((18 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).dma_ep).dest_pipe_index = (((19 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (((30 as i32)) as u32);
        if ((ipa_get_hw_type()) >= ((((16 as i32)) as u32))) {
            { let __lp = ((&raw mut ((ipa_ep_cfg).aggr).aggr_time_limit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
        }
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((68 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((68 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((69 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((67 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((70 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((70 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_10() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut mode: u32 = 0 as u32;
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        mode = (0 as u32);
        res = ipa_set_aggr_mode(mode);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = ipa_set_single_ndp_per_mbim(((0 as i32)) != 0);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        {
            (0 as i32);
        }
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((4 as i32)) as u32);
        ((*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((5 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).src_pipe_index = (((6 as i32)) as u32);
        ((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).dma_ep).dest_pipe_index = (((7 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
        ((ipa_ep_cfg).mode).dst = (((63 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_12() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut mode: u32 = 0 as u32;
    let mut qcncm_sig: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        mode = (((1 as i32)) as u32);
        res = ipa_set_aggr_mode(mode);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = ipa_set_single_ndp_per_mbim(((0 as i32)) != 0);
        if (res) != 0 {
            break '__lbl_fail;
        }
        (*((((&raw mut (qcncm_sig))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
        (*((((&raw mut (qcncm_sig))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((78 as i32)) as u8);
        (*((((&raw mut (qcncm_sig))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((68 as i32)) as u8);
        res = ipa_set_qcncm_ndp_sig((((&raw mut (qcncm_sig))) as *mut u8));
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (((30 as i32)) as u32);
        if ((ipa_get_hw_type()) >= ((((16 as i32)) as u32))) {
            { let __lp = ((&raw mut ((ipa_ep_cfg).aggr).aggr_time_limit)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
        }
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (0 as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((1 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((71 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((3 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((71 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (0 as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn suspend_handler(mut interrupt: u32, mut private_data: *mut core::ffi::c_void, mut interrupt_data: *mut core::ffi::c_void) {
    let mut suspend_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut clnt_hdl: u32 = 0 as u32;
    let mut gsi_chan_hdl: u32 = 0 as u32;
    let mut ipa_to_usb_ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    suspend_data = (((&raw mut (*(((interrupt_data) as *mut ipa_tx_suspend_irq_data))).endpoints)) as *mut u32);
    clnt_hdl = (*(((private_data) as *mut ipa_tx_suspend_private_data))).clnt_hdl;
    gsi_chan_hdl = (*(((private_data) as *mut ipa_tx_suspend_private_data))).gsi_chan_hdl;
    {
        (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            (0 as i32);
        }
    }
    {
        (0 as i32);
    }
    memset((((((&raw mut (ipa_to_usb_ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
    (ipa_to_usb_ep_cfg_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
    if ((ipa_get_hw_type()) >= ((((14 as i32)) as u32))) {
        res = gsi_start_channel(((gsi_chan_hdl) as u64));
    } else {
        res = ipa_cfg_ep_ctrl(clnt_hdl, (((((&raw mut (ipa_to_usb_ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
    }
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa_test %s:%d failed enabling back data path for IPA_CLIENT_USB_CONS\n\0".as_ptr()) as *const u8), ((b"suspend_handler\0".as_ptr()) as *const u8), (2406 as i32)) };
    }
}

// source line 2418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_19() -> i32 {
    let mut ipa_to_usb_ep_cfg_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut res: i32 = 0 as i32;
    '__lbl_fail: {
        res = configure_system_1();
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d configure system (19) failed\n\0".as_ptr()) as *const u8), ((b"configure_system_19\0".as_ptr()) as *const u8), (2425 as i32)) };
            }
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_to_usb_ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *mut core::ffi::c_void), (0 as i32), (2u64));
        (ipa_to_usb_ep_cfg_ctrl).ipa_ep_suspend = ((1 as i32)) != 0;
        if ((ipa_get_hw_type()) >= ((((14 as i32)) as u32))) {
            res = ipa_stop_gsi_channel((((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl) as u32));
        } else {
            res = ipa_cfg_ep_ctrl((((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl) as u32), (((((&raw mut (ipa_to_usb_ep_cfg_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
        }
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d end-point ctrl register configuration failed\n\0".as_ptr()) as *const u8), ((b"configure_system_19\0".as_ptr()) as *const u8), (2438 as i32)) };
            }
            break '__lbl_fail;
        }
        {
            (0 as i32);
        }
        return (0 as i32);
    } // label: fail
    return res;
    0 as i32
}

// source line 2450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_18() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        datapath_ds_clean();
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((63 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        (sys_in).notify = Some(notify_ipa_write_done);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((63 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        (sys_in).notify = Some(notify_ipa_received);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2527
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exception_kfifo_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut p_pos: *mut i64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut data_len: u64 = (0 as u64);
    let mut copied: u32 = 0 as u32;
    if ({ let mut __tmpq: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
((((((*(__tmpq)).kfifo).r#in) == (((*(__tmpq)).kfifo).out))) as i32) }) != 0 {
        {
            (0 as i32);
        }
        msleep((((200 as i32)) as u32));
        {
            (0 as i32);
        }
        if ({ let mut __tmpq: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
((((((*(__tmpq)).kfifo).r#in) == (((*(__tmpq)).kfifo).out))) as i32) }) != 0 {
            {
                (0 as i32);
            }
            return (0 as i64);
        }
    }
    data_len = ((__kfifo_uint_must_check_helper((({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (!((__recsize) != 0)) { (({ let mut __tmpl: *mut kfifo_rec_ptr_2 = __tmp;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) as u64) } else { ((__kfifo_len_r(__kfifo, __recsize)) as u64) }) }) as u32))) as u64);
    if ((data_len) > (count)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d buffer(%zu) too small (%zu) required\n\0".as_ptr()) as *const u8), ((b"exception_kfifo_read\0".as_ptr()) as *const u8), (2553 as i32), data_len, count) };
        }
        return ((((28 as i32)).wrapping_neg()) as i64);
    }
    ret = __kfifo_int_must_check_helper({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __to: *mut core::ffi::c_void = ((buf) as *mut core::ffi::c_void);
let mut __len: u32 = ((data_len) as u32);
let mut __copied: *mut u32 = (((&raw mut (copied))) as *mut u32);
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_to_user_r(__kfifo, __to, ((__len) as u64), __copied, __recsize) } else { __kfifo_to_user(__kfifo, __to, ((__len) as u64), __copied) }) });
    {
        let mut i: i32 = (0 as i32);
        {
            (0 as i32);
        }
        if ((((data_len).wrapping_sub((((3 as i32)) as u64)))) > ((0 as u64))) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
                    if !(((((i) as u64)) < (((data_len).wrapping_sub((((4 as i32)) as u64)))))) { break '__kf_loop_1; }
                    {
                        (0 as i32);
                    }
                }
            }
        }
    }
    return (((if (ret) != 0 { ((ret) as u32) } else { copied })) as i64);
}

// source line 2586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exception_kfifo_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut copied: u32 = 0 as u32;
    ret = ((__kfifo_uint_must_check_helper((({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __from: *const core::ffi::c_void = ((buf) as *const core::ffi::c_void);
let mut __len: u32 = ((count) as u32);
let mut __copied: *mut u32 = (((&raw mut (copied))) as *mut u32);
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_from_user_r(__kfifo, __from, ((__len) as u64), __copied, __recsize) } else { __kfifo_from_user(__kfifo, __from, ((__len) as u64), __copied) }) }) as u32))) as i32);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d (%d/%zu) Bytes were written to kfifo.\n\0".as_ptr()) as *const u8), ((b"exception_kfifo_write\0".as_ptr()) as *const u8), (2597 as i32), copied, count) };
        }
    }
    return (((if (ret) != 0 { ((ret) as u32) } else { copied })) as i64);
}

// source line 2608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn notify_upon_exception(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut i: i32 = (0 as i32);
    let mut data_len: u64 = 0 as u64;
    let mut res: i32 = (0 as i32);
    let mut p_data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p_sk_buff: *mut sk_buff = ((data) as *mut sk_buff);
    let mut p_notify_cb_data: *mut notify_cb_data_st = ((r#priv) as *mut notify_cb_data_st);
    {
        (0 as i32);
    }
    if (((0 as u32)) != (evt)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d unexpected value of evt == %d\n\0".as_ptr()) as *const u8), ((b"notify_upon_exception\0".as_ptr()) as *const u8), (2624 as i32), evt) };
        }
        return;
    }
    data_len = (((*(p_sk_buff)).len) as u64);
    p_data = (*(p_sk_buff)).data;
    {
        (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((4 as i32)); i = __nv; __nv }; }
            if !(((((i) as u64)) < (((data_len).wrapping_sub((((4 as i32)) as u64)))))) { break '__kf_loop_1; }
            {
                (0 as i32);
            }
        }
    }
    res = (({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_notify_cb_data)).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __buf: *const core::ffi::c_void = ((p_data) as *const core::ffi::c_void);
let mut __n: u64 = data_len;
let mut __recsize: u64 = (2u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) }) as i32);
    if ((((res) as u64)) != (data_len)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kfifo_in copied %d Bytes instead of %zu\n\0".as_ptr()) as *const u8), ((b"notify_upon_exception\0".as_ptr()) as *const u8), (2645 as i32), res, data_len) };
        }
        return;
    }
}

// source line 2652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exception_hdl_init() -> i32 {
    let mut res: i32 = (0 as i32);
    let mut p_notify_cb_data: *mut notify_cb_data_st = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notify_cb_data_st);
    {
        (0 as i32);
    }
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut exception_hdl_data)) != (p_exception_hdl_data)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d p_exception_hdl_data is initialized?=(0x%px)\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2661 as i32), p_exception_hdl_data) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    p_exception_hdl_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut exception_hdl_data);
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut exception_hdl_data)) == (p_exception_hdl_data)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kzalloc return NULL, can't alloc %zu Bytes\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2668 as i32), (56u64)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
    }
    p_notify_cb_data = (((&raw mut (*(p_exception_hdl_data)).notify_cb_data)) as *mut notify_cb_data_st);
    res = __kfifo_int_must_check_helper({ let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut (*(p_notify_cb_data)).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_alloc(__kfifo, (((16384 as u64)) as u32), (1u64), (3264 as u32)) });
    if (((0 as i32)) != (res)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kfifo_alloc returned error (%d)\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2679 as i32), res) };
        }
        return res;
    }
    res = alloc_chrdev_region((((&raw mut (*(p_exception_hdl_data)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_exception_pipe\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (res)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d alloc_chrdev_region failed (%d)\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2685 as i32), res) };
        }
        return res;
    }
    (*(p_exception_hdl_data)).class = class_create(((b"ipa_exception_pipe\0".as_ptr()) as *const u8));
    (*(p_exception_hdl_data)).dev = device_create((((*(p_exception_hdl_data)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(p_exception_hdl_data)).dev_num, ((ipa_test) as *mut core::ffi::c_void), ((b"ipa_exception_pipe\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(p_exception_hdl_data)).dev) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d device_create returned error\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2697 as i32)) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    (*(p_exception_hdl_data)).p_cdev = cdev_alloc();
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev)) == ((*(p_exception_hdl_data)).p_cdev)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d cdev_alloc() returned NULL (0x%px)\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2703 as i32), (*(p_exception_hdl_data)).p_cdev) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    cdev_init((*(p_exception_hdl_data)).p_cdev, (((&raw const (exception_fops))) as *const file_operations));
    (*((*(p_exception_hdl_data)).p_cdev)).owner = (((&raw mut (__this_module))) as *mut module);
    res = cdev_add((*(p_exception_hdl_data)).p_cdev, (*(p_exception_hdl_data)).dev_num, (((1 as i32)) as u32));
    if (((0 as i32)) != (res)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d cdev_add failed (%d)\n\0".as_ptr()) as *const u8), ((b"exception_hdl_init\0".as_ptr()) as *const u8), (2711 as i32), res) };
        }
        return res;
    }
    {
        (0 as i32);
    }
    return res;
}

// source line 2721
#[unsafe(no_mangle)]
pub unsafe extern "C" fn exception_hdl_exit() {
    unregister_chrdev_region((*(p_exception_hdl_data)).dev_num, (((1 as i32)) as u32));
    { let mut __tmp: *mut kfifo_rec_ptr_2 = (((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_free(__kfifo);
 };
    memset((((((&raw mut ((*(p_exception_hdl_data)).notify_cb_data).exception_kfifo)) as *mut kfifo_rec_ptr_2)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    kfree(((p_exception_hdl_data) as *const core::ffi::c_void));
    p_exception_hdl_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut exception_hdl_data);
}

// source line 2738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_7() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((71 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((71 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        (sys_in).notify = Some(notify_upon_exception);
        (sys_in).r#priv = (((((&raw mut (*(p_exception_hdl_data)).notify_cb_data)) as *mut notify_cb_data_st)) as *mut core::ffi::c_void);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn destroy_channel_device(mut channel_dev: *mut channel_dev) {
    let mut res: i32 = (0 as i32);
    let mut pdev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    pdev = ipa3_get_pdev();
    if (((((((*(channel_dev)).ep).gsi_valid) as i32)) != 0) && (((pdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut device))))) {
        {
            (0 as i32);
        }
        res = ipa_stop_gsi_channel((((*(channel_dev)).ipa_client_hdl) as u32));
        if ((res) != ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa_stop_gsi_channel failed %d\n\n\0".as_ptr()) as *const u8), ((b"destroy_channel_device\0".as_ptr()) as *const u8), (2842 as i32), res) };
        }
        {
            (0 as i32);
        }
        res = gsi_reset_channel(((*(channel_dev)).ep).gsi_chan_hdl);
        if ((res) != ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_reset_channel failed %d\n\n\0".as_ptr()) as *const u8), ((b"destroy_channel_device\0".as_ptr()) as *const u8), (2847 as i32), res) };
        }
        {
            (0 as i32);
        }
        res = gsi_dealloc_channel(((*(channel_dev)).ep).gsi_chan_hdl);
        if ((res) != ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_dealloc_channel failed %d\n\n\0".as_ptr()) as *const u8), ((b"destroy_channel_device\0".as_ptr()) as *const u8), (2852 as i32), res) };
        }
        dma_free_coherent(pdev, (((((*(channel_dev)).ep).gsi_channel_props).ring_len) as u64), (((*(channel_dev)).ep).gsi_channel_props).ring_base_vaddr, (((*(channel_dev)).ep).gsi_channel_props).ring_base_addr);
        {
            (0 as i32);
        }
        res = gsi_dealloc_evt_ring(((*(channel_dev)).ep).gsi_evt_ring_hdl);
        if ((res) != ((0 as i32))) {
            { {
}
_printk(((b"\x013ipa_test %s:%d gsi_dealloc_evt_ring failed %d\n\n\0".as_ptr()) as *const u8), ((b"destroy_channel_device\0".as_ptr()) as *const u8), (2859 as i32), res) };
        }
        dma_free_coherent(pdev, (((((*(channel_dev)).ep).gsi_evt_ring_props).ring_len) as u64), (((*(channel_dev)).ep).gsi_evt_ring_props).ring_base_vaddr, (((*(channel_dev)).ep).gsi_evt_ring_props).ring_base_addr);
        res = ipa3_sys_teardown((((*(channel_dev)).ipa_client_hdl) as u32));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d Failure on ipa_sys_teardown(), channel_dev = 0x%px, res = %d.\n\0".as_ptr()) as *const u8), ((b"destroy_channel_device\0".as_ptr()) as *const u8), (2866 as i32), channel_dev, res) };
            }
        }
    }
    cdev_del((((&raw mut (*(channel_dev)).cdev)) as *mut cdev));
    memset((((((&raw mut (*(channel_dev)).cdev)) as *mut cdev)) as *mut core::ffi::c_void), (0 as i32), (104u64));
    device_destroy((((*(channel_dev)).class) as *const class), (*(channel_dev)).dev_num);
    unregister_chrdev_region((*(channel_dev)).dev_num, (((1 as i32)) as u32));
    class_destroy((((*(channel_dev)).class) as *const class));
    test_free_mem((((&raw mut (*(channel_dev)).mem)) as *mut ipa_mem_buffer));
    memset(((channel_dev) as *mut core::ffi::c_void), (0 as i32), (512u64));
    kfree(((channel_dev) as *const core::ffi::c_void));
}

// source line 2881
#[unsafe(no_mangle)]
pub unsafe extern "C" fn destroy_channel_devices() {
    {
        (0 as i32);
    }
    '__kf_loop_1: while (((*(ipa_test)).num_tx_channels) > ((0 as i32))) {
        {
            (0 as i32);
        }
        destroy_channel_device((*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as isize)));
        (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(((*(ipa_test)).num_tx_channels) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
    }
    '__kf_loop_2: while (((*(ipa_test)).num_rx_channels) > ((0 as i32))) {
        {
            (0 as i32);
        }
        destroy_channel_device((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as isize)));
        (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((*(ipa_test)).num_rx_channels) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_dev);
    }
}

// source line 2897
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_lan_interface() -> i32 {
    let mut rx_intf: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_intf: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut tx_prop: ipa_ioc_tx_intf_prop = core::mem::zeroed::<ipa_ioc_tx_intf_prop>();
    let mut rx_prop: ipa_ioc_rx_intf_prop = core::mem::zeroed::<ipa_ioc_rx_intf_prop>();
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut res: i32 = 0 as i32;
    '__lbl_fail: {
        name = ((b"rmnet1\0".as_ptr()) as *mut u8);
        {
            (0 as i32);
        }
        memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (200u64));
        (tx_prop).ip = (((1 as i32)) as u32);
        (tx_prop).dst_pipe = (((63 as i32)) as u32);
        memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (164u64));
        (rx_prop).ip = (((1 as i32)) as u32);
        (rx_prop).src_pipe = (((62 as i32)) as u32);
        memset((((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (rx_intf).num_props = (((1 as i32)) as u32);
        (rx_intf).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
        memset((((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (tx_intf).num_props = (((1 as i32)) as u32);
        (tx_intf).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
        res = ipa_register_intf(((name) as *const u8), (((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *const ipa_rx_intf));
        if ((res) != ((0 as i32))) {
            break '__lbl_fail;
        }
        {
            (0 as i32);
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 2936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn add_wlan_header() -> i32 {
    let mut hdr: [u8; 35] = core::mem::zeroed::<[u8; 35]>();
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut ipa_to_wlan_header_partial: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut ipa_to_wlan_header: ipa_hdr_add = core::mem::zeroed::<ipa_hdr_add>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        hdr = { let mut __init: [u8; 35] = core::mem::zeroed();
__init[0] = (0 as u8);
__init[1] = (0 as u8);
__init[2] = (0 as u8);
__init[3] = (0 as u8);
__init[4] = (0 as u8);
__init[5] = (0 as u8);
__init[6] = (0 as u8);
__init[7] = (0 as u8);
__init[8] = (0 as u8);
__init[9] = (0 as u8);
__init[10] = (0 as u8);
__init[11] = (0 as u8);
__init[12] = (0 as u8);
__init[13] = (((3 as i32)) as u8);
__init[14] = (((127 as i32)) as u8);
__init[15] = (((68 as i32)) as u8);
__init[16] = (((51 as i32)) as u8);
__init[17] = (((137 as i32)) as u8);
__init[18] = (0 as u8);
__init[19] = (((3 as i32)) as u8);
__init[20] = (((127 as i32)) as u8);
__init[21] = (((23 as i32)) as u8);
__init[22] = (((18 as i32)) as u8);
__init[23] = (((105 as i32)) as u8);
__init[24] = (0 as u8);
__init[25] = (0 as u8);
__init[26] = (((170 as i32)) as u8);
__init[27] = (((170 as i32)) as u8);
__init[28] = (((3 as i32)) as u8);
__init[29] = (0 as u8);
__init[30] = (0 as u8);
__init[31] = (0 as u8);
__init[32] = (((8 as i32)) as u8);
__init[33] = (0 as u8);
__init };
        ret = (0 as i32);
        len = (0 as i32);
        memset((((((&raw mut (ipa_to_wlan_header))) as *mut ipa_hdr_add)) as *mut core::ffi::c_void), (0 as i32), (308u64));
        memcpy((((((&raw mut (ipa_to_wlan_header).name)) as *mut u8)) as *mut core::ffi::c_void), ((b"wlan0\0".as_ptr()) as *const core::ffi::c_void), (6u64));
        (ipa_to_wlan_header).hdr_len = (((34 as i32)) as u8);
        (ipa_to_wlan_header).is_partial = (((1 as i32)) as u8);
        (ipa_to_wlan_header).hdr_hdl = (0 as u32);
        (ipa_to_wlan_header).status = ((1 as i32)).wrapping_neg();
        memcpy((((((&raw mut (ipa_to_wlan_header).hdr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (hdr))) as *mut u8)) as *const core::ffi::c_void), (((34 as i32)) as u64));
        len = (((312 as u64)) as i32);
        ipa_to_wlan_header_partial = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
        if (!(!(ipa_to_wlan_header_partial).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d Memory allocation failure\0".as_ptr()) as *const u8), ((b"add_wlan_header\0".as_ptr()) as *const u8), (2993 as i32)) };
            }
            return (0 as i32);
        }
        (*(ipa_to_wlan_header_partial)).commit = (((1 as i32)) as u8);
        (*(ipa_to_wlan_header_partial)).num_hdrs = (((1 as i32)) as u8);
        memcpy((((((((((&raw mut (*(ipa_to_wlan_header_partial)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add)) as *mut core::ffi::c_void), (((((&raw mut (ipa_to_wlan_header))) as *mut ipa_hdr_add)) as *const core::ffi::c_void), (308u64));
        ret = ipa_add_hdr(ipa_to_wlan_header_partial);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d unable to add wlan header %d\0".as_ptr()) as *const u8), ((b"add_wlan_header\0".as_ptr()) as *const u8), (3004 as i32), ret) };
            }
            break '__lbl_fail;
        } else {
            if (((*((((&raw mut (*(ipa_to_wlan_header_partial)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).status) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d unable to add wlan header %d\0".as_ptr()) as *const u8), ((b"add_wlan_header\0".as_ptr()) as *const u8), (3007 as i32), ret) };
                }
                break '__lbl_fail;
            }
        }
        {
            (0 as i32);
        }
    } // label: fail
    kfree(((ipa_to_wlan_header_partial) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 3020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_wlan_interface() -> i32 {
    let mut rx_intf: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_intf: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut tx_prop: [ipa_ioc_tx_intf_prop; 4] = core::mem::zeroed::<[ipa_ioc_tx_intf_prop; 4]>();
    let mut rx_prop: ipa_ioc_rx_intf_prop = core::mem::zeroed::<ipa_ioc_rx_intf_prop>();
    let mut name: *mut u8 = ((b"eth0\0".as_ptr()) as *mut u8);
    let mut res: i32 = 0 as i32;
    let mut index: i32 = (0 as i32);
    res = add_wlan_header();
    if (res) != 0 {
        return res;
    }
    memset((((((&raw mut (tx_prop))) as *mut [ipa_ioc_tx_intf_prop; 4])) as *mut core::ffi::c_void), (0 as i32), (800 as u64));
    index = (0 as i32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).dst_pipe = (((65 as i32)) as u32);
    memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"wlan0\0".as_ptr()) as *const core::ffi::c_void), (6u64));
    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).dst_pipe = (((67 as i32)) as u32);
    memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"wlan0\0".as_ptr()) as *const core::ffi::c_void), (6u64));
    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).dst_pipe = (((69 as i32)) as u32);
    memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"wlan0\0".as_ptr()) as *const core::ffi::c_void), (6u64));
    { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).ip = (((1 as i32)) as u32);
    ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).dst_pipe = (((71 as i32)) as u32);
    memcpy((((((&raw mut ((*((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)).wrapping_offset((index) as isize))).hdr_name)) as *mut u8)) as *mut core::ffi::c_void), ((b"wlan0\0".as_ptr()) as *const core::ffi::c_void), (6u64));
    memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (164u64));
    (rx_prop).ip = (((1 as i32)) as u32);
    (rx_prop).src_pipe = (((64 as i32)) as u32);
    memset((((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (rx_intf).num_props = (((1 as i32)) as u32);
    (rx_intf).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
    memset((((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
    (tx_intf).num_props = (((4 as i32)) as u32);
    (tx_intf).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
    res = ipa_register_intf(((name) as *const u8), (((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *const ipa_rx_intf));
    if (res) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d Unable to register interface %s, %d\n\0".as_ptr()) as *const u8), ((b"register_wlan_interface\0".as_ptr()) as *const u8), (3074 as i32), name, res) };
        }
        return res;
    }
    {
        (0 as i32);
    }
    return res;
}

// source line 3083
#[unsafe(no_mangle)]
pub unsafe extern "C" fn register_wan_interface() -> i32 {
    let mut rx_intf: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_intf: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut tx_prop: ipa_ioc_tx_intf_prop = core::mem::zeroed::<ipa_ioc_tx_intf_prop>();
    let mut rx_prop: ipa_ioc_rx_intf_prop = core::mem::zeroed::<ipa_ioc_rx_intf_prop>();
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut res: i32 = 0 as i32;
    '__lbl_fail: {
        name = ((b"rmnet0\0".as_ptr()) as *mut u8);
        memset((((((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (200u64));
        (tx_prop).ip = (((1 as i32)) as u32);
        (tx_prop).dst_pipe = (((69 as i32)) as u32);
        memset((((((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (0 as i32), (164u64));
        (rx_prop).ip = (((1 as i32)) as u32);
        (rx_prop).src_pipe = (((68 as i32)) as u32);
        memset((((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (rx_intf).num_props = (((1 as i32)) as u32);
        (rx_intf).prop = (((&raw mut (rx_prop))) as *mut ipa_ioc_rx_intf_prop);
        memset((((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (tx_intf).num_props = (((1 as i32)) as u32);
        (tx_intf).prop = (((&raw mut (tx_prop))) as *mut ipa_ioc_tx_intf_prop);
        res = ipa_register_intf(((name) as *const u8), (((((&raw mut (tx_intf))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx_intf))) as *mut ipa_rx_intf)) as *const ipa_rx_intf));
        if ((res) != ((0 as i32))) {
            break '__lbl_fail;
        }
        {
            (0 as i32);
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 3124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn configure_system_20() -> i32 {
    let mut res: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut ipa_ep_cfg: ipa_ep_cfg = core::mem::zeroed::<ipa_ep_cfg>();
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    '__lbl_fail: {
        res = (0 as i32);
        index = (0 as i32);
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).hdr).hdr_len = (((18 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((67 as i32)) as u32);
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ep)) as *mut test_endpoint_sys), (((67 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        memset((((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        ((ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_byte_limit = (((1 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr_time_limit = (0 as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((12 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_additional_const_len = (((14 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((58 as i32)) as u32);
        ((ipa_ep_cfg).hdr_ext).hdr_little_endian = ((1 as i32)) != 0;
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (((4 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((69 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ep)) as *mut test_endpoint_sys), (((69 as i32)) as u32), ipa_pipe_num, ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
        ((ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
        ((ipa_ep_cfg).deaggr).deaggr_hdr_len = (((44 as i32)) as u32);
        ((ipa_ep_cfg).deaggr).packet_offset_valid = ((1 as i32)) != 0;
        ((ipa_ep_cfg).deaggr).packet_offset_location = (((8 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_len = (((14 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((12 as i32)) as u32);
        ((ipa_ep_cfg).hdr).hdr_remove_additional = (0 as u32);
        ((ipa_ep_cfg).hdr_ext).hdr_little_endian = ((1 as i32)) != 0;
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (((1 as i32)) as u32);
        ((ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((0 as i32)) != 0;
        ((ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (((4 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((62 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((62 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((0 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).hdr).hdr_len = (((18 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((66 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((66 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((1 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
        res = configure_ipa_endpoint((((&raw mut (ipa_ep_cfg))) as *mut ipa_ep_cfg), (0 as u32));
        if (res) != 0 {
            break '__lbl_fail;
        }
        ((ipa_ep_cfg).hdr).hdr_len = (((14 as i32)) as u32);
        memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
        (sys_in).client = (((68 as i32)) as u32);
        (sys_in).ipa_ep_cfg = ipa_ep_cfg;
        if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
            break '__lbl_fail;
        }
        res = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).ep)) as *mut test_endpoint_sys), (((68 as i32)) as u32), ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((2 as i32)) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
        if (res) != 0 {
            break '__lbl_fail;
        }
    } // label: fail
    return res;
    0 as i32
}

// source line 3291
unsafe extern "C" fn str_split(mut str: *mut u8, mut delim: *const u8) -> *mut *mut u8 {
    let mut res: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    let mut tmp: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut n_spaces: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        res = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
        tmp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
        p = strsep((((&raw mut (str))) as *mut *mut u8), delim);
        n_spaces = (0 as i32);
        '__kf_loop_1: while !(p).is_null() {
            tmp = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof(((res) as *const core::ffi::c_void), (((8u64)).wrapping_mul((({ let __old = n_spaces; let __nv = (__old).wrapping_add(1); n_spaces = __nv; __nv }) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof(((res) as *const core::ffi::c_void), (((8u64)).wrapping_mul((({ let __old = n_spaces; let __nv = (__old).wrapping_add(1); n_spaces = __nv; __nv }) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut *mut u8);
            if ((tmp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8))) {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d krealloc failed\n\0".as_ptr()) as *const u8), ((b"str_split\0".as_ptr()) as *const u8), (3303 as i32)) };
                }
                break '__lbl_fail;
            }
            res = tmp;
            (*(res).wrapping_offset((((n_spaces).wrapping_sub((1 as i32)))) as isize)) = p;
            p = strsep((((&raw mut (str))) as *mut *mut u8), delim);
        }
        tmp = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = krealloc_node_align_noprof(((res) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((((n_spaces).wrapping_add((1 as i32)))) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = krealloc_node_align_noprof(((res) as *const core::ffi::c_void), (((8u64)).wrapping_mul(((((n_spaces).wrapping_add((1 as i32)))) as u64))), (((1 as i32)) as u64), (3264 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } }) as *mut *mut u8);
        if ((tmp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8))) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d krealloc failed\n\0".as_ptr()) as *const u8), ((b"str_split\0".as_ptr()) as *const u8), (3314 as i32)) };
            }
            break '__lbl_fail;
        }
        res = tmp;
        (*(res).wrapping_offset((n_spaces) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        return res;
    } // label: fail
    kfree(((res) as *const core::ffi::c_void));
    return res;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8)
}

// source line 3331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_test_write(mut filp: *mut file, mut buf: *const u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut missing: u64 = 0 as u64;
    let mut str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut params: *mut *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail: {
        ret = (0 as i32);
        str = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((size).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((str) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3343 as i32)) };
            }
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        missing = copy_from_user(((str) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), size);
        if (missing) != 0 {
            kfree(((str) as *const core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        {
            (0 as i32);
        }
        (*(str).wrapping_offset((size) as isize)) = (0 as u8);
        params = str_split(str, ((b" \0".as_ptr()) as *const u8));
        if ((params) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8))) {
            kfree(((str) as *const core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        ret = kstrtos32((((*(params).wrapping_offset(((0 as i32)) as isize))) as *const u8), (((10 as i32)) as u32), (((&raw mut (*(ipa_test)).configuration_idx)) as *mut i32));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d kstrtoul() failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3363 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            (0 as i32);
        }
        match (((*(ipa_test)).configuration_idx) as i128) {
            -1 => '__kf_sw_1: {
                destroy_channel_devices();
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3385 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3395 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3407 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3417 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3429 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_2();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3438 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3450 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3462 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3475 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3488 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_5();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3498 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3510 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3522 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_6();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3532 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3544 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3556 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3569 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3582 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_7();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3592 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3604 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3617 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3630 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3643 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3656 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3669 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3682 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_8();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3692 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            9 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3704 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3717 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3730 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3743 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3756 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3769 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3782 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_9();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3792 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3804 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3817 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_10();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3827 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            12 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3839 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3852 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3865 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3878 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3891 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3904 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_12();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3914 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            18 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3925 as i32)) };
                    }
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device_by_type(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64), (((1 as i32)) as u32));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3937 as i32)) };
                    }
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3948 as i32)) };
                    }
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_18();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3957 as i32)) };
                    }
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3969 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3983 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_19();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (3994 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                index = (0 as i32);
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4008 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4023 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4037 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                index = (0 as i32);
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4051 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                ret = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d Channel device creation error.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4065 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
                ret = configure_system_20();
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d System configuration failed.\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4075 as i32)) };
                    }
                    ret = ((19 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d Unsupported configuration index.\n\0".as_ptr()) as *const u8), ((b"ipa_test_write\0".as_ptr()) as *const u8), (4082 as i32)) };
                }
                break '__kf_sw_1;
            },
        }
        ret = insert_descriptors_into_rx_endpoints((({ let __a: u64 = rx_size; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
        if (ret) != 0 {
            {
                (0 as i32);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            (0 as i32);
        }
        (*(ipa_test)).current_configuration_idx = (*(ipa_test)).configuration_idx;
        ret = ((size) as i32);
    } // label: bail
    kfree(((params) as *const core::ffi::c_void));
    kfree(((str) as *const core::ffi::c_void));
    return ((ret) as i64);
    0 as i64
}

// source line 4109
unsafe extern "C" fn ipa_test_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut res: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut str: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    if (((0 as i64)) != ((*(f_pos)))) {
        (*(f_pos)) = (0 as i64);
        return (0 as i64);
    }
    len = snprintf((((&raw mut (str))) as *mut u8), (((10 as i32)) as u64), ((b"%d\0".as_ptr()) as *const u8), (*(ipa_test)).current_configuration_idx);
    {
        (0 as i32);
    }
    res = ((copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (str))) as *mut u8)) as *const core::ffi::c_void), ((((len).wrapping_add((1 as i32)))) as u64))) as i32);
    if ((res) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d copy_to_user() failed.\n\0".as_ptr()) as *const u8), ((b"ipa_test_read\0".as_ptr()) as *const u8), (4130 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (f_pos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((((len).wrapping_add((1 as i32)))) as i64);
}

// source line 4144
unsafe extern "C" fn configure_app_to_ipa_path(mut to_ipa_user: *mut ipa_channel_config, mut isUlso: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut to_ipa_channel_config: ipa_channel_config = { let mut __init: ipa_channel_config = core::mem::zeroed();
__init.head_marker = (0 as u8);
__init };
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    let mut index: i32 = 0 as i32;
    {
        (0 as i32);
    }
    retval = ((copy_from_user((((((&raw mut (to_ipa_channel_config))) as *mut ipa_channel_config)) as *mut core::ffi::c_void), ((to_ipa_user) as *const core::ffi::c_void), (40u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to copy from user - to_ipa_user\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4162 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    index = (to_ipa_channel_config).index;
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    if (((((to_ipa_channel_config).head_marker) as i32)) != ((131 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad head_marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4183 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((to_ipa_channel_config).tail_marker) as i32)) != ((131 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad tail_marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4188 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((to_ipa_channel_config).config_size) != ((192u64))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad config size (%zu.vs.%zu) update test struct?\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4195 as i32), (to_ipa_channel_config).config_size, (192u64)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    if isUlso {
        retval = create_channel_device_by_type(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64), (((2 as i32)) as u32));
    } else {
        retval = create_channel_device(index, ((b"to_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), (((32768 as i32)) as u64));
    }
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d channel device creation error\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4207 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ipa_test)).tx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_tx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
    if isUlso {
        return (0 as i32);
    }
    memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    (sys_in).client = (to_ipa_channel_config).client;
    (sys_in).notify = Some(notify_upon_exception);
    (sys_in).r#priv = (((((&raw mut (*(p_exception_hdl_data)).notify_cb_data)) as *mut notify_cb_data_st)) as *mut core::ffi::c_void);
    {
        (0 as i32);
    }
    retval = ((copy_from_user((((((&raw mut (sys_in).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((to_ipa_channel_config).cfg) as *const core::ffi::c_void), (to_ipa_channel_config).config_size)) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to copy cfg - from_ipa_user\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4222 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), ((0 as i32)) != 0)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d setup sys pipe failed\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4226 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    retval = connect_apps_to_ipa((((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ep)) as *mut test_endpoint_sys), (to_ipa_channel_config).client, ipa_pipe_num, (((&raw mut (*((*((((&raw mut (to_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).mem)) as *mut ipa_mem_buffer), ipa_gsi_hdl);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to connect ipa to apps\n\0".as_ptr()) as *const u8), ((b"configure_app_to_ipa_path\0".as_ptr()) as *const u8), (4234 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4241
unsafe extern "C" fn configure_app_from_ipa_path(mut from_ipa_user: *mut ipa_channel_config, mut isUlso: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut from_ipa_channel_config: ipa_channel_config = { let mut __init: ipa_channel_config = core::mem::zeroed();
__init.head_marker = (0 as u8);
__init };
    let mut sys_in: ipa_sys_connect_params = core::mem::zeroed::<ipa_sys_connect_params>();
    let mut ipa_gsi_hdl: u64 = 0 as u64;
    let mut ipa_pipe_num: u32 = 0 as u32;
    let mut index: i32 = 0 as i32;
    {
        (0 as i32);
    }
    retval = ((copy_from_user((((((&raw mut (from_ipa_channel_config))) as *mut ipa_channel_config)) as *mut core::ffi::c_void), ((from_ipa_user) as *const core::ffi::c_void), (40u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to copy from user - from_ipa_user (%d.vs.%zu)\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4259 as i32), retval, (8u64)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    index = (from_ipa_channel_config).index;
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    {
        (0 as i32);
    }
    if (((((from_ipa_channel_config).head_marker) as i32)) != ((131 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad head_marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4282 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((from_ipa_channel_config).tail_marker) as i32)) != ((131 as i32))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad tail_marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4288 as i32)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((from_ipa_channel_config).config_size) != ((192u64))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d bad config size (%zu.vs.%zu) update test struct?\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4295 as i32), (from_ipa_channel_config).config_size, (192u64)) };
        }
        return ((14 as i32)).wrapping_neg();
    }
    retval = create_channel_device(index, ((b"from_ipa\0".as_ptr()) as *const u8), (((((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize))) as *mut *mut channel_dev), rx_size);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d channel device creation error\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4303 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    (*((((&raw mut (*(ipa_test)).rx_channels)) as *mut *mut channel_dev)).wrapping_offset(({ let __lp = ((&raw mut (*(ipa_test)).num_rx_channels)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = (*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize));
    {
        (0 as i32);
    }
    memset((((((&raw mut (sys_in))) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    if isUlso {
        (sys_in).notify = Some(notify_ipa_write_done);
    }
    (sys_in).client = (from_ipa_channel_config).client;
    retval = ((copy_from_user((((((&raw mut (sys_in).ipa_ep_cfg)) as *mut ipa_ep_cfg)) as *mut core::ffi::c_void), (((from_ipa_channel_config).cfg) as *const core::ffi::c_void), (from_ipa_channel_config).config_size)) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to copy cfg - from_ipa_user\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4321 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (ipa3_sys_setup((((&raw mut (sys_in))) as *mut ipa_sys_connect_params), (((&raw mut (ipa_gsi_hdl))) as *mut u64), (((&raw mut (ipa_pipe_num))) as *mut u32), (((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ipa_client_hdl)) as *mut i32)) as *mut u32), (from_ipa_channel_config).en_status)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d setup sys pipe failed\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4327 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    retval = connect_ipa_to_apps((((&raw mut (*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset((index) as isize)))).ep)) as *mut test_endpoint_sys), (from_ipa_channel_config).client, ipa_pipe_num, ipa_gsi_hdl);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d fail to connect ipa to apps\n\0".as_ptr()) as *const u8), ((b"configure_app_from_ipa_path\0".as_ptr()) as *const u8), (4336 as i32)) };
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4343
unsafe extern "C" fn configure_test_scenario(mut ipa_test_config_header: *mut ipa_test_config_header, mut from_ipa_channel_config_array: *mut *mut ipa_channel_config, mut to_ipa_channel_config_array: *mut *mut ipa_channel_config, mut isUlso: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_fail: {
        if (((((*(ipa_test)).num_tx_channels) > ((0 as i32)))) || ((((*(ipa_test)).num_rx_channels) > ((0 as i32))))) {
            {
                (0 as i32);
            }
            destroy_channel_devices();
        } else {
            {
                (0 as i32);
            }
        }
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        {
            (0 as i32);
        }
        if (((((*(ipa_test_config_header)).head_marker) as i32)) != ((87 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d bad header marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_test_scenario\0".as_ptr()) as *const u8), (4374 as i32)) };
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (((((*(ipa_test_config_header)).tail_marker) as i32)) != ((87 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d bad tail marker - possible memory corruption\n\0".as_ptr()) as *const u8), ((b"configure_test_scenario\0".as_ptr()) as *const u8), (4379 as i32)) };
            }
            return ((14 as i32)).wrapping_neg();
        }
        if isUlso {
            rx_size = (((262144 as i32)) as u64);
        } else {
            rx_size = (((32768 as i32)) as u64);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ipa_test_config_header)).from_ipa_channels_num))) { break '__kf_loop_1; }
                {
                    (0 as i32);
                }
                retval = configure_app_from_ipa_path((*(from_ipa_channel_config_array).wrapping_offset((i) as isize)), isUlso);
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d fail to configure from_ipa_%d\0".as_ptr()) as *const u8), ((b"configure_test_scenario\0".as_ptr()) as *const u8), (4393 as i32), i) };
                    }
                    break '__lbl_fail;
                }
            }
        }
        retval = insert_descriptors_into_rx_endpoints((({ let __a: u64 = rx_size; let __b: u64 = (((16 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32));
        if (retval) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d RX descriptors failed\n\0".as_ptr()) as *const u8), ((b"configure_test_scenario\0".as_ptr()) as *const u8), (4400 as i32)) };
            }
            break '__lbl_fail;
        }
        {
            (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ipa_test_config_header)).to_ipa_channels_num))) { break '__kf_loop_2; }
                retval = configure_app_to_ipa_path((*(to_ipa_channel_config_array).wrapping_offset((i) as isize)), isUlso);
                if (retval) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d fail to configure to_ipa_%d\0".as_ptr()) as *const u8), ((b"configure_test_scenario\0".as_ptr()) as *const u8), (4408 as i32), i) };
                    }
                    break '__lbl_fail;
                }
            }
        }
        (*(ipa_test)).current_configuration_idx = (37788239 as i32);
        {
            (0 as i32);
        }
        return (0 as i32);
    } // label: fail
    destroy_channel_devices();
    return retval;
    0 as i32
}

// source line 4428
unsafe extern "C" fn handle_add_hdr_hpc(mut ioctl_arg: u64) -> i32 {
    let mut hdrs: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut hdr: *mut ipa_hdr_add = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_hdr_add);
    let mut retval: i32 = 0 as i32;
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d copying from 0x%px\n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4434 as i32), ((ioctl_arg) as *mut u8)) };
    }
    hdrs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((312 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((312 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_add_hdr);
    if (!(!(hdrs).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    retval = ((copy_from_user(((hdrs) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (312 as u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d failing copying header from user\n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4441 as i32)) };
        }
        kfree(((hdrs) as *const core::ffi::c_void));
        return retval;
    }
    retval = ipa3_add_hdr_hpc(hdrs);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa3_add_hdr_hpc failed\n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4447 as i32)) };
        }
        kfree(((hdrs) as *const core::ffi::c_void));
        return retval;
    }
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d ELIAD: \n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4451 as i32)) };
    }
    hdr = (((((((&raw mut (*(hdrs)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa_hdr_add);
    if ((*(hdr)).status) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d ipa3_add_hdr_hpc failed\n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4454 as i32)) };
        }
        return (*(hdr)).status;
    }
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d ELIAD: \n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4457 as i32)) };
    }
    if (copy_to_user(((ioctl_arg) as *mut core::ffi::c_void), ((hdrs) as *const core::ffi::c_void), (312 as u64))) != 0 {
        retval = ((14 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d ELIAD: \n\0".as_ptr()) as *const u8), ((b"handle_add_hdr_hpc\0".as_ptr()) as *const u8), (4462 as i32)) };
    }
    kfree(((hdrs) as *const core::ffi::c_void));
    return (0 as i32);
}

// source line 4468
unsafe extern "C" fn handle_pkt_init_ex_set_hdr_ofst_ioctl(mut ioctl_arg: u64) -> i32 {
    let mut hdr_ofst: ipa_pkt_init_ex_hdr_ofst_set = core::mem::zeroed::<ipa_pkt_init_ex_hdr_ofst_set>();
    let mut retval: i32 = 0 as i32;
    {
        (0 as i32);
    }
    retval = ((copy_from_user((((((&raw mut (hdr_ofst))) as *mut ipa_pkt_init_ex_hdr_ofst_set)) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (36u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d failing copying header from user\n\0".as_ptr()) as *const u8), ((b"handle_pkt_init_ex_set_hdr_ofst_ioctl\0".as_ptr()) as *const u8), (4476 as i32)) };
        }
        return retval;
    }
    return ipa_set_pkt_init_ex_hdr_ofst((((&raw mut (hdr_ofst))) as *mut ipa_pkt_init_ex_hdr_ofst_set), ((1 as i32)) != 0);
}

// source line 4483
unsafe extern "C" fn handle_configuration_ioctl(mut ioctl_arg: u64, mut isUlso: bool) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut needed_bytes: i32 = 0 as i32;
    let mut test_header: ipa_test_config_header = core::mem::zeroed::<ipa_test_config_header>();
    let mut from_ipa_channel_config_array: *mut *mut ipa_channel_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa_channel_config);
    let mut to_ipa_channel_config_array: *mut *mut ipa_channel_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipa_channel_config);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_from_alloc: {
        '__lbl_fail_copy_from: {
            '__lbl_fail_to_alloc: {
                '__lbl_fail_copy_to: {
                    {
                        (0 as i32);
                    }
                    retval = ((copy_from_user((((((&raw mut (test_header))) as *mut ipa_test_config_header)) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (40u64))) as i32);
                    if (retval) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_test %s:%d failing copying header from user\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4498 as i32)) };
                        }
                        return retval;
                    }
                    needed_bytes = (((((((test_header).from_ipa_channels_num) as u64)).wrapping_mul((8u64)))) as i32);
                    from_ipa_channel_config_array = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((needed_bytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((needed_bytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut ipa_channel_config);
                    if (!(!(from_ipa_channel_config_array).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_test %s:%d fail mem alloc for from_ipa\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4508 as i32)) };
                        }
                        retval = ((12 as i32)).wrapping_neg();
                        break '__lbl_fail_from_alloc;
                    }
                    {
                        (0 as i32);
                    }
                    retval = ((copy_from_user(((from_ipa_channel_config_array) as *mut core::ffi::c_void), (((test_header).from_ipa_channel_config) as *const core::ffi::c_void), ((needed_bytes) as u64))) as i32);
                    if (retval) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_test %s:%d failing copying to_ipa from user\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4519 as i32)) };
                        }
                        break '__lbl_fail_copy_from;
                    }
                    needed_bytes = (((((((test_header).to_ipa_channels_num) as u64)).wrapping_mul((8u64)))) as i32);
                    to_ipa_channel_config_array = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((needed_bytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((needed_bytes) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut ipa_channel_config);
                    if (!(!(to_ipa_channel_config_array).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa_test %s:%d fail mem alloc for to_ipa\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4529 as i32)) };
                        }
                        break '__lbl_fail_to_alloc;
                    }
                    {
                        (0 as i32);
                    }
                    retval = ((copy_from_user(((to_ipa_channel_config_array) as *mut core::ffi::c_void), (((test_header).to_ipa_channel_config) as *const core::ffi::c_void), ((needed_bytes) as u64))) as i32);
                    if (retval) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_test %s:%d failing copying to_ipa from user\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4539 as i32)) };
                        }
                        break '__lbl_fail_copy_to;
                    }
                    retval = configure_test_scenario((((&raw mut (test_header))) as *mut ipa_test_config_header), from_ipa_channel_config_array, to_ipa_channel_config_array, isUlso);
                    if (retval) != 0 {
                        { {
}
_printk(((b"\x013ipa_test %s:%d fail to configure the system\n\0".as_ptr()) as *const u8), ((b"handle_configuration_ioctl\0".as_ptr()) as *const u8), (4548 as i32)) };
                    }
                } // label: fail_copy_to
                kfree(((to_ipa_channel_config_array) as *const core::ffi::c_void));
            } // label: fail_to_alloc
        } // label: fail_copy_from
        kfree(((from_ipa_channel_config_array) as *const core::ffi::c_void));
    } // label: fail_from_alloc
    return retval;
    0 as i32
}

// source line 4560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn handle_clean_ioctl() -> i32 {
    {
        (0 as i32);
    }
    destroy_channel_devices();
    return (0 as i32);
}

// source line 4568
unsafe extern "C" fn handle_ep_ctrl_ioctl(mut ioctl_arg: u64) -> i32 {
    let mut retval: i32 = (0 as i32);
    let mut ep_ctrl: ipa_ep_cfg_ctrl = core::mem::zeroed::<ipa_ep_cfg_ctrl>();
    let mut test_ep_ctrl: ipa_test_ep_ctrl = core::mem::zeroed::<ipa_test_ep_ctrl>();
    retval = ((copy_from_user((((((&raw mut (test_ep_ctrl))) as *mut ipa_test_ep_ctrl)) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (8u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d failed copying ep_ctrl data from user\n\0".as_ptr()) as *const u8), ((b"handle_ep_ctrl_ioctl\0".as_ptr()) as *const u8), (4578 as i32)) };
        }
        return retval;
    }
    (ep_ctrl).ipa_ep_delay = (test_ep_ctrl).ipa_ep_delay;
    (ep_ctrl).ipa_ep_suspend = (test_ep_ctrl).ipa_ep_suspend;
    if ((ipa_get_hw_type()) >= ((((14 as i32)) as u32))) {
        if (ep_ctrl).ipa_ep_suspend {
            retval = ipa_stop_gsi_channel((((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((test_ep_ctrl).from_dev_num) as isize)))).ipa_client_hdl) as u32));
        } else {
            retval = gsi_start_channel(((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((test_ep_ctrl).from_dev_num) as isize)))).ep).gsi_chan_hdl);
        }
        if (retval) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d failed closing/opening the GSI channel\n\0".as_ptr()) as *const u8), ((b"handle_ep_ctrl_ioctl\0".as_ptr()) as *const u8), (4593 as i32)) };
            }
            return retval;
        }
        (ep_ctrl).ipa_ep_suspend = ((0 as i32)) != 0;
    }
    {
        (0 as i32);
    }
    return ipa_cfg_ep_ctrl((((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((test_ep_ctrl).from_dev_num) as isize)))).ipa_client_hdl) as u32), (((((&raw mut (ep_ctrl))) as *mut ipa_ep_cfg_ctrl)) as *const ipa_ep_cfg_ctrl));
}

// source line 4605
unsafe extern "C" fn handle_reg_suspend_handler(mut ioctl_arg: u64) -> i32 {
    let mut res: i32 = 0 as i32;
    let mut suspend_priv_data: *mut ipa_tx_suspend_private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_suspend_private_data);
    let mut reg_data: ipa_test_reg_suspend_handler = core::mem::zeroed::<ipa_test_reg_suspend_handler>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_allocated: {
        '__lbl_fail: {
            res = (0 as i32);
            suspend_priv_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_suspend_private_data);
            res = ((copy_from_user((((((&raw mut (reg_data))) as *mut ipa_test_reg_suspend_handler)) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (8u64))) as i32);
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_test %s:%d failed copying ep_ctrl data from user\n\0".as_ptr()) as *const u8), ((b"handle_reg_suspend_handler\0".as_ptr()) as *const u8), (4615 as i32)) };
                }
                return res;
            }
            if (reg_data).reg {
                if (((reg_data).DevNum) >= ((5 as i32))) {
                    res = ((6 as i32)).wrapping_neg();
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d DevNum is incorrect %d\n\0".as_ptr()) as *const u8), ((b"handle_reg_suspend_handler\0".as_ptr()) as *const u8), (4623 as i32), (reg_data).DevNum) };
                    }
                    break '__lbl_fail;
                }
                suspend_priv_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_tx_suspend_private_data);
                if (!(!(suspend_priv_data).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d failed allocating suspend_priv_data\n\0".as_ptr()) as *const u8), ((b"handle_reg_suspend_handler\0".as_ptr()) as *const u8), (4630 as i32)) };
                    }
                    res = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                (*(suspend_priv_data)).clnt_hdl = (((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((reg_data).DevNum) as isize)))).ipa_client_hdl) as u32);
                (*(suspend_priv_data)).gsi_chan_hdl = ((((*((*((((&raw mut (from_ipa_devs))) as *mut *mut channel_dev)).wrapping_offset(((reg_data).DevNum) as isize)))).ep).gsi_chan_hdl) as u32);
                {
                    (0 as i32);
                }
                res = ipa_add_interrupt_handler((((13 as i32)) as u32), Some(suspend_handler), (reg_data).deferred_flag, ((suspend_priv_data) as *mut core::ffi::c_void));
                if (res) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa_test %s:%d register handler for suspend interrupt failed\n\0".as_ptr()) as *const u8), ((b"handle_reg_suspend_handler\0".as_ptr()) as *const u8), (4641 as i32)) };
                    }
                    break '__lbl_fail_allocated;
                }
            } else {
                res = ipa_restore_suspend_handler();
            }
        } // label: fail
        return res;
    } // label: fail_allocated
    kfree(((suspend_priv_data) as *const core::ffi::c_void));
    return res;
    0 as i32
}

// source line 4655
unsafe extern "C" fn handle_holb_config_ioctl(mut ioctl_arg: u64) -> i32 {
    let mut retval: i32 = (0 as i32);
    let mut clnt_hdl: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = { let mut __init: ipa_ep_cfg_holb = core::mem::zeroed();
__init.tmr_val = (0 as u32);
__init };
    let mut test_holb_config: ipa_test_holb_config = core::mem::zeroed::<ipa_test_holb_config>();
    retval = ((copy_from_user((((((&raw mut (test_holb_config))) as *mut ipa_test_holb_config)) as *mut core::ffi::c_void), ((((ioctl_arg) as *mut u8)) as *const core::ffi::c_void), (12u64))) as i32);
    if (retval) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d failed copying holb_config data from user\n\0".as_ptr()) as *const u8), ((b"handle_holb_config_ioctl\0".as_ptr()) as *const u8), (4666 as i32)) };
        }
        return retval;
    }
    clnt_hdl = ipa_get_ep_mapping((test_holb_config).client);
    {
        { {
}
_printk(((b"\x013ipa_test %s:%d Sending clnt_hdl %d\0".as_ptr()) as *const u8), ((b"handle_holb_config_ioctl\0".as_ptr()) as *const u8), (4672 as i32), clnt_hdl) };
    }
    (holb_cfg).en = (test_holb_config).en;
    (holb_cfg).tmr_val = (test_holb_config).tmr_val;
    return ipa3_cfg_ep_holb(((clnt_hdl) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
}

// source line 4680
unsafe extern "C" fn ipa_test_get_mem_part(mut ioctl_arg: u64) -> i32 {
    let mut result: u64 = 0 as u64;
    {
        {
        }
    }
    result = copy_to_user(((((ioctl_arg) as *mut u8)) as *mut core::ffi::c_void), (((*((*(ipa3_ctx)).ctrl)).mem_partition) as *const core::ffi::c_void), (376u64));
    if ((result) != ((0 as u64))) {
        return ((13 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4696
unsafe extern "C" fn ipa_test_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut retval: i32 = 0 as i32;
    {
        (0 as i32);
    }
    if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((165 as i32)) as u32))) {
        return ((((25 as i32)).wrapping_neg()) as i64);
    }
    match ((cmd) as i128) {
        3221792002 => '__kf_sw_1: {
            retval = handle_configuration_ioctl(arg, ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        42243 => '__kf_sw_1: {
            retval = handle_clean_ioctl();
            break '__kf_sw_1;
        },
        42241 => '__kf_sw_1: {
            retval = ((ipa_get_hw_type()) as i32);
            break '__kf_sw_1;
        },
        3221792004 => '__kf_sw_1: {
            retval = handle_ep_ctrl_ioctl(arg);
            break '__kf_sw_1;
        },
        3221792005 => '__kf_sw_1: {
            retval = handle_reg_suspend_handler(arg);
            break '__kf_sw_1;
        },
        3221792006 => '__kf_sw_1: {
            retval = handle_holb_config_ioctl(arg);
            break '__kf_sw_1;
        },
        42247 => '__kf_sw_1: {
            retval = ((ipa_is_test_prod_flt_in_sram_internal(((arg) as u32))) as i32);
            break '__kf_sw_1;
        },
        3221792008 => '__kf_sw_1: {
            retval = ipa_test_get_mem_part(arg);
            break '__kf_sw_1;
        },
        3221792009 => '__kf_sw_1: {
            retval = handle_configuration_ioctl(arg, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        3221792010 => '__kf_sw_1: {
            retval = handle_add_hdr_hpc(arg);
            break '__kf_sw_1;
        },
        3221792011 => '__kf_sw_1: {
            retval = handle_pkt_init_ex_set_hdr_ofst_ioctl(arg);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_test %s:%d ioctl is not supported (%d)\n\0".as_ptr()) as *const u8), ((b"ipa_test_ioctl\0".as_ptr()) as *const u8), (4742 as i32), cmd) };
            }
            return ((((25 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((retval) as i64);
}

// source line 4749
unsafe extern "C" fn ipa_test_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 4755
unsafe extern "C" fn ipa_test_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 4774
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn ipa_test_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
    }
    ipa_test = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((128u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut test_context);
    if ((ipa_test) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut test_context))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d kzalloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_test_init\0".as_ptr()) as *const u8), (4782 as i32)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    (*(ipa_test)).signature = (4207856382 as u32);
    (*(ipa_test)).current_configuration_idx = ((1 as i32)).wrapping_neg();
    ipa_test_class = class_create(((b"ipa_test\0".as_ptr()) as *const u8));
    ret = alloc_chrdev_region((((&raw mut (*(ipa_test)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_test\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d alloc_chrdev_region err.\n\0".as_ptr()) as *const u8), ((b"ipa_test_init\0".as_ptr()) as *const u8), (4792 as i32)) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    (*(ipa_test)).dev = device_create(((ipa_test_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(ipa_test)).dev_num, ((ipa_test) as *mut core::ffi::c_void), ((b"ipa_test\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(ipa_test)).dev) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d device_create err.\n\0".as_ptr()) as *const u8), ((b"ipa_test_init\0".as_ptr()) as *const u8), (4800 as i32)) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    (*(ipa_test)).cdev = cdev_alloc();
    if (((*(ipa_test)).cdev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev))) {
        {
            { {
}
_printk(((b"\x013ipa_test %s:%d cdev_alloc err.\n\0".as_ptr()) as *const u8), ((b"ipa_test_init\0".as_ptr()) as *const u8), (4806 as i32)) };
        }
        return ((19 as i32)).wrapping_neg();
    }
    cdev_init((*(ipa_test)).cdev, (((&raw const (ipa_test_fops))) as *const file_operations));
    (*((*(ipa_test)).cdev)).owner = (((&raw mut (__this_module))) as *mut module);
    ret = cdev_add((*(ipa_test)).cdev, (*(ipa_test)).dev_num, (((1 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013ipa_test %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_test_init\0".as_ptr()) as *const u8), (4815 as i32), (ret).wrapping_neg()) };
    }
    if ((ret) == ((0 as i32))) {
        (0 as i32);
    } else {
        (0 as i32);
    }
    ret = datapath_ds_init();
    if ((ret) != ((0 as i32))) {
        (0 as i32);
    }
    ret = exception_hdl_init();
    if ((ret) != ((0 as i32))) {
        (0 as i32);
    }
    return ret;
}

// source line 4836
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn ipa_test_exit() {
    {
        (0 as i32);
    }
    exception_hdl_exit();
    datapath_exit();
    destroy_channel_devices();
    cdev_del((*(ipa_test)).cdev);
    device_destroy(((ipa_test_class) as *const class), (*(ipa_test)).dev_num);
    class_destroy(((ipa_test_class) as *const class));
    unregister_chrdev_region((*(ipa_test)).dev_num, (((1 as i32)) as u32));
    kfree(((ipa_test) as *const core::ffi::c_void));
    {
        (0 as i32);
    }
}

