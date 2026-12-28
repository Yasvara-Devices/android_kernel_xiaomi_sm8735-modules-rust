// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_operations
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_operations.c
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
    pub static IOCTL_MAGIC_NUMBER: u32 = (((84 as i32)) as u32);
    pub static mut xiaomi_touch: *mut xiaomi_touch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch);
    pub static xiaomitouch_dev_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(xiaomi_touch_dev_open);
__init.read = Some(xiaomi_touch_dev_read);
__init.write = Some(xiaomi_touch_dev_write);
__init.poll = Some(xiaomi_touch_dev_poll);
__init.mmap = Some(xiaomi_touch_dev_mmap);
__init.unlocked_ioctl = Some(xiaomi_touch_dev_ioctl);
__init.compat_ioctl = Some(xiaomi_touch_dev_ioctl);
__init.release = Some(xiaomi_touch_dev_release);
__init } };
    pub static mut misc_dev: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.minor = (255 as i32);
__init.name = ((b"xiaomi-touch\0".as_ptr()) as *const u8);
__init.fops = (((&raw const (xiaomitouch_dev_fops))) as *const file_operations);
__init.parent = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
__init } };
}
use __globals::IOCTL_MAGIC_NUMBER;
use __globals::xiaomi_touch;
use __globals::xiaomitouch_dev_fops;
use __globals::misc_dev;

// source line 19
unsafe extern "C" fn xiaomi_touch_dev_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut client_private_data: *mut private_data = ((kzalloc_retry((136u64), (3 as i32))) as *mut private_data);
    if (!(!(client_private_data).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc private memory failed!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_open\0".as_ptr()) as *const u8), (24 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(xiaomi_touch)).use_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(client_private_data)).touch_id = ((((1 as i32)).wrapping_neg()) as i8);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client_private_data)).poll_wait_queue_head)) as *mut wait_queue_head), ((b"&client_private_data->poll_wait_queue_head\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_cmd)) as *mut wait_queue_head), ((b"&client_private_data->poll_wait_queue_head_for_cmd\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_frame)) as *mut wait_queue_head), ((b"&client_private_data->poll_wait_queue_head_for_frame\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(client_private_data)).poll_wait_queue_head_for_raw)) as *mut wait_queue_head), ((b"&client_private_data->poll_wait_queue_head_for_raw\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(file)).private_data = ((client_private_data) as *mut core::ffi::c_void);
    {
        if ((current_log_level) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: open xiaomi_touch sucess! private data is %p, open count %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_open\0".as_ptr()) as *const u8), (39 as i32), client_private_data, (((*(xiaomi_touch)).use_count) as i32)) };
        }
    }
    return (0 as i32);
}

// source line 43
unsafe extern "C" fn xiaomi_touch_dev_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut client_private_data: *mut private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut private_data);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut id: i8 = 0 as i8;
    '__lbl_release_end: {
        client_private_data = (((*(file)).private_data) as *mut private_data);
        xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
        if (!(!(xiaomi_touch_data).is_null())) {
            break '__lbl_release_end;
        }
        spin_lock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
        list_del_rcu((((&raw mut (*(client_private_data)).node)) as *mut list_head));
        spin_unlock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
        synchronize_rcu();
    } // label: release_end
    { let __lp = ((&raw mut (*(xiaomi_touch)).use_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (((((*(xiaomi_touch)).use_count) as i32)) == ((0 as i32))) {
        {
            id = (0 as i8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; }
                if !(((((id) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                xiaomi_touch_set_finger_qos(id, ((0 as i32)) != 0);
            }
        }
    }
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: close xiaomi_touch sucess! private data is %p, open count %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_release\0".as_ptr()) as *const u8), (67 as i32), client_private_data, (((*(xiaomi_touch)).use_count) as i32)) };
        }
    }
    kzalloc_free(((client_private_data) as *mut core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 72
unsafe extern "C" fn xiaomi_touch_dev_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut client_private_data: *mut private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut private_data);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut copy_size: i32 = 0 as i32;
    '__lbl_read_common_data_end: {
        client_private_data = (((*(file)).private_data) as *mut private_data);
        xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
        copy_size = (0 as i32);
        if (!(!(xiaomi_touch_data).is_null())) {
            return (0 as i64);
        }
        if ((count) != ((1032u64))) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error count %zu to read, need %lu\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (85 as i32), count, (1032u64)) };
                }
            }
            return (0 as i64);
        }
        mutex_lock((((&raw mut (*(xiaomi_touch_data)).common_data_buf_lock)) as *mut mutex));
        {
            if ((current_log_level) >= ((((5 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: index %d, buf index %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (92 as i32), atomic_read((((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t)) as *const atomic_t)), atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) };
            }
        }
        if ((atomic_read((((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t)) as *const atomic_t))) == (atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: empty common data!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (95 as i32)) };
                }
            }
            count = (0 as u64);
            break '__lbl_read_common_data_end;
        }
        {
            if ((current_log_level) >= ((((5 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: start read common data! count = %zu\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (100 as i32), count) };
            }
        }
        copy_size = ((copy_to_user(((buf) as *mut core::ffi::c_void), (((((((((&raw mut (*(xiaomi_touch_data)).common_data_buf)) as *mut common_data)).wrapping_offset((atomic_read((((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t)) as *const atomic_t))) as isize))) as *mut common_data)) as *const core::ffi::c_void), count)) as i32);
        if (copy_size) != 0 {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: read common data hasn't complete! value %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (108 as i32), copy_size) };
                }
            }
            count = ((((1 as i32)).wrapping_neg()) as u64);
            break '__lbl_read_common_data_end;
        }
        atomic_inc((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t));
        if ((atomic_read((((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t)) as *const atomic_t))) >= ((10 as i32))) {
            atomic_set((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t), (0 as i32));
        }
    } // label: read_common_data_end
    {
        if ((current_log_level) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: end read common data! count = %zu\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_read\0".as_ptr()) as *const u8), (120 as i32), count) };
        }
    }
    mutex_unlock((((&raw mut (*(xiaomi_touch_data)).common_data_buf_lock)) as *mut mutex));
    return ((count) as i64);
    0 as i64
}

// source line 125
unsafe extern "C" fn xiaomi_touch_dev_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut copy_size: i32 = (0 as i32);
    static mut temp_buf: [u8; 1024] = [0 as u8; 1024];
    if ((count) >= ((((1024 as i32)) as u64))) {
        return ((count) as i64);
    }
    copy_size = ((copy_from_user((((((&raw mut (temp_buf))) as *mut u8)) as *mut core::ffi::c_void), ((((buf) as *mut core::ffi::c_void)) as *const core::ffi::c_void), count)) as i32);
    if (copy_size) != 0 {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: copy from user failed! copy size %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_write\0".as_ptr()) as *const u8), (136 as i32), copy_size) };
            }
        }
        return ((count) as i64);
    }
    if ((((count) == ((((32 as i32)) as u64)))) && ((!((strncmp(((b"thp_time\0".as_ptr()) as *const u8), (((((&raw mut (temp_buf))) as *mut u8)) as *const u8), (((8 as i32)) as u64))) != 0)))) {
        let mut time: *mut i64 = (((((((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((8 as i32)) as isize))) as *mut u8)) as *mut i64);
        add_input_event_timeline_before_event_time((1 as i32), (((*(time).wrapping_offset(((2 as i32)) as isize))) as u64), (*(time).wrapping_offset(((0 as i32)) as isize)), (*(time).wrapping_offset(((1 as i32)) as isize)));
        return ((count) as i64);
    }
    if ((((((count) == ((((22 as i32)) as u64)))) || (((count) == ((((23 as i32)) as u64)))))) && ((!((strncmp(((b"enable_input_timeline\0".as_ptr()) as *const u8), (((((&raw mut (temp_buf))) as *mut u8)) as *const u8), (((21 as i32)) as u64))) != 0)))) {
        let mut value: i32 = (0 as i32);
        if (((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((21 as i32)) as isize))) as i32)) == ((49 as i32))) {
            value = ((init_input_event_timeline()) as i32);
        } else {
            if (((((*((((&raw mut (temp_buf))) as *mut u8)).wrapping_offset(((21 as i32)) as isize))) as i32)) == ((48 as i32))) {
                release_input_event_timeline();
            }
        }
        add_common_data_to_buf((0 as i8), (0 as u32), (((1090 as i32)) as u32), (1 as i32), (((&raw mut (value))) as *mut i32));
        return ((count) as i64);
    }
    return ((count) as i64);
}

// source line 162
unsafe extern "C" fn xiaomi_touch_dev_poll(mut file: *mut file, mut wait: *mut poll_table_struct) -> u32 {
    static mut poll_event: u32 = (((194 as i32)) as u32);
    let mut wait_event: u32 = (((*(wait))._key) & (poll_event));
    let mut mask: u32 = (0 as u32);
    let mut client_private_data: *mut private_data = (((*(file)).private_data) as *mut private_data);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
    if (((!(!(xiaomi_touch_data).is_null()))) || (((wait_event) == ((0 as u32))))) {
        return (0 as u32);
    }
    if ((wait_event) == ((((2 as i32)) as u32))) {
        poll_wait(file, (((&raw mut (*(client_private_data)).poll_wait_queue_head_for_frame)) as *mut wait_queue_head), wait);
    } else {
        if ((wait_event) == ((((64 as i32)) as u32))) {
            poll_wait(file, (((&raw mut (*(client_private_data)).poll_wait_queue_head_for_cmd)) as *mut wait_queue_head), wait);
        } else {
            if ((wait_event) == ((((128 as i32)) as u32))) {
                poll_wait(file, (((&raw mut (*(client_private_data)).poll_wait_queue_head_for_raw)) as *mut wait_queue_head), wait);
            } else {
                poll_wait(file, (((&raw mut (*(client_private_data)).poll_wait_queue_head)) as *mut wait_queue_head), wait);
            }
        }
    }
    if ((atomic_read((((((&raw mut (*(client_private_data)).common_data_index)) as *mut atomic_t)) as *const atomic_t))) != (atomic_read((((((&raw mut (*(xiaomi_touch_data)).common_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
        { let __old = mask; let __nv = (__old | ((((64 as i32)) as u32))); mask = __nv; __nv };
    }
    if ((atomic_read((((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t)) as *const atomic_t))) != (atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
        { let __old = mask; let __nv = (__old | ((((2 as i32)) as u32))); mask = __nv; __nv };
    }
    if ((atomic_read((((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t)) as *const atomic_t))) != (atomic_read((((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
        { let __old = mask; let __nv = (__old | ((((128 as i32)) as u32))); mask = __nv; __nv };
    }
    {
        if ((current_log_level) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: poll mask is 0x%x\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_poll\0".as_ptr()) as *const u8), (204 as i32), mask) };
        }
    }
    return mask;
}

// source line 208
unsafe extern "C" fn xiaomi_touch_dev_mmap(mut file: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    let mut client_private_data: *mut private_data = (((*(file)).private_data) as *mut private_data);
    let mut start: u64 = (*(vma)).vm_start;
    let mut size: u64 = (((*(vma)).vm_end).wrapping_sub((*(vma)).vm_start));
    let mut offset: u64 = (((*(vma)).vm_pgoff) << (((12 as i32)) as u32));
    let mut page: u64 = 0 as u64;
    let mut pos: u64 = 0 as u64;
    let mut temp_phy_bas: u64 = (0 as u64);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
    if (((!(!(xiaomi_touch_data).is_null()))) && ((((((*(client_private_data)).mmap_area) as i32)) != ((3 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: please select touch id first!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (220 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: select mmap area %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (224 as i32), (((*(client_private_data)).mmap_area) as i32)) };
        }
    }
    if (((((*(client_private_data)).mmap_area) as i32)) == ((1 as i32))) {
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mmap frame data mmap\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (226 as i32)) };
            }
        }
        temp_phy_bas = (*(xiaomi_touch_data)).frame_data_mmap_phy_base;
    } else {
        if (((((*(client_private_data)).mmap_area) as i32)) == ((2 as i32))) {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mmap raw data mmap\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (229 as i32)) };
                }
            }
            temp_phy_bas = (*(xiaomi_touch_data)).raw_data_mmap_phy_base;
        } else {
            if (((((*(client_private_data)).mmap_area) as i32)) == ((3 as i32))) {
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mmap input event buf mmap\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (232 as i32)) };
                    }
                }
                temp_phy_bas = (*(xiaomi_touch)).input_event_time_line_phy_base;
            } else {
                if (((((*(client_private_data)).mmap_area) as i32)) == ((4 as i32))) {
                    {
                        if ((current_log_level) >= ((((3 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: mmap report point buf mmap\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (235 as i32)) };
                        }
                    }
                    temp_phy_bas = get_report_point_info_phy_addr();
                }
            }
        }
    }
    if (!((temp_phy_bas) != 0)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: phy bas is NULL, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (239 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    pos = ((temp_phy_bas).wrapping_add(offset));
    page = ((pos) >> (((12 as i32)) as u32));
    if (remap_pfn_range(vma, start, page, size, { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (29273397577912259 as u64);
__init })) != 0 {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: remap_pfn_range %u, size:%ld failed\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (247 as i32), ((page) as u32), size) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        if ((current_log_level) >= ((((3 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: remap_pfn_range %u, size:%ld, success\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_mmap\0".as_ptr()) as *const u8), (251 as i32), ((page) as u32), size) };
        }
    }
    return (0 as i32);
}

// source line 255
unsafe extern "C" fn xiaomi_touch_dev_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut client_private_data: *mut private_data = (((*(file)).private_data) as *mut private_data);
    let mut xiaomi_touch_data: *mut xiaomi_touch_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_data);
    let mut user_cmd: u32 = ((cmd) & ((((255 as i32)) as u32)));
    let mut user_size: u32 = ((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
    let mut user_magic_number: u32 = ((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)));
    let mut temp_index: u8 = (0 as u8);
    if ((IOCTL_MAGIC_NUMBER) != (user_magic_number)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    {
        if ((current_log_level) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: user cmd %d, user size %d, user magic number %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (268 as i32), user_cmd, user_size, user_magic_number) };
        }
    }
    match ((user_cmd) as i128) {
        5 => '__kf_sw_1: {
            xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
            if (!(!(xiaomi_touch_data).is_null())) {
                return ((((1 as i32)).wrapping_neg()) as i64);
            }
            if ((((((cmd) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)))) == ((1 as u32))) {
                {
                    if ((current_log_level) >= ((((5 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: raw data update, buf index is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (278 as i32), atomic_read((((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
                atomic_inc((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t));
                if ((atomic_read((((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t)) as *const atomic_t))) >= ((((*(xiaomi_touch_data)).raw_data_buf_size) as i32))) {
                    atomic_set((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t), (0 as i32));
                }
                notify_xiaomi_touch(xiaomi_touch_data, (((2 as i32)) as u32));
                return (0 as i64);
            } else {
                if ((((((cmd) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)))) == ((2 as u32))) {
                    temp_index = ((atomic_read((((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t)) as *const atomic_t))) as u8);
                    if ((((temp_index) as i32)) == (atomic_read((((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
                        return ((((1 as i32)).wrapping_neg()) as i64);
                    }
                    atomic_inc((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t));
                    if ((atomic_read((((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t)) as *const atomic_t))) >= ((((*(xiaomi_touch_data)).raw_data_buf_size) as i32))) {
                        atomic_set((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t), (0 as i32));
                    }
                    {
                        if ((current_log_level) >= ((((4 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: get raw data index is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (301 as i32), ((temp_index) as i32)) };
                        }
                    }
                    return ((temp_index) as i64);
                }
            }
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            xiaomi_touch_data = get_xiaomi_touch_data((*(client_private_data)).touch_id);
            if (!(!(xiaomi_touch_data).is_null())) {
                return ((((1 as i32)).wrapping_neg()) as i64);
            }
            temp_index = ((atomic_read((((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t)) as *const atomic_t))) as u8);
            if ((((temp_index) as i32)) == (atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t)))) {
                return ((((1 as i32)).wrapping_neg()) as i64);
            }
            {
                static mut lag_report_count: u32 = 0 as u32;
                let mut size: u8 = (*(xiaomi_touch_data)).frame_data_buf_size;
                let mut lag: i32 = ((atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t))).wrapping_sub(((temp_index) as i32)));
                if ((lag) < ((0 as i32))) {
                    { let __old = lag; let __nv = __old.wrapping_add(((size) as i32)); lag = __nv; __nv };
                }
                if (((((((size) as i32)) != 0) && (((lag) >= (((((size) as i32)).wrapping_sub(((((size) as i32)) >> (((2 as i32)) as u32))))))))) && ((!(((({ let __old = lag_report_count; let __nv = (__old).wrapping_add(1); lag_report_count = __nv; __old }) & ((((63 as i32)) as u32)))) != 0)))) {
                    if ((current_log_level) >= ((((2 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_W][%s:%d]: frame ring lag %d/%u, TouchReport is close to being lapped (%u times)\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (337 as i32), lag, ((size) as i32), lag_report_count) };
                    }
                }
            }
            atomic_inc((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t));
            if ((atomic_read((((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t)) as *const atomic_t))) >= ((((*(xiaomi_touch_data)).frame_data_buf_size) as i32))) {
                atomic_set((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t), (0 as i32));
            }
            {
                if ((current_log_level) >= ((((5 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_V][%s:%d]: get frame data index is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (344 as i32), ((temp_index) as i32)) };
                }
            }
            return ((temp_index) as i64);
        },
        2 => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: select mmap area %lu\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (348 as i32), arg) };
                }
            }
            (*(client_private_data)).mmap_area = ((arg) as u8);
            return (0 as i64);
        },
        6 => '__kf_sw_1: {
            report_touch_event((*(client_private_data)).touch_id, ((arg) as u8));
            return (0 as i64);
        },
        3 => '__kf_sw_1: {
            if (((((*(client_private_data)).touch_id) as i32)) < ((0 as i32))) {
                if ((((arg) < ((0 as u64)))) || (((arg) >= ((((2 as i32)) as u64))))) {
                    {
                        if ((current_log_level) >= ((((3 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: select touch id %lu is out of range, ignore it!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (359 as i32), arg) };
                        }
                    }
                    return ((((1 as i32)).wrapping_neg()) as i64);
                }
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: select touch id %lu\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (362 as i32), arg) };
                    }
                }
                xiaomi_touch_data = get_xiaomi_touch_data(((arg) as i8));
                if (!(!(xiaomi_touch_data).is_null())) {
                    return ((((1 as i32)).wrapping_neg()) as i64);
                }
                (*(client_private_data)).touch_id = ((arg) as i8);
                atomic_set((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t), atomic_read((((((&raw mut (*(xiaomi_touch_data)).frame_data_buf_index)) as *mut atomic_t)) as *const atomic_t)));
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: start frame data buf index is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (373 as i32), atomic_read((((((&raw mut (*(client_private_data)).frame_data_index)) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
                atomic_set((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t), atomic_read((((((&raw mut (*(xiaomi_touch_data)).raw_data_buf_index)) as *mut atomic_t)) as *const atomic_t)));
                {
                    if ((current_log_level) >= ((((3 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: start raw data buf index is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (379 as i32), atomic_read((((((&raw mut (*(client_private_data)).raw_data_index)) as *mut atomic_t)) as *const atomic_t))) };
                    }
                }
                spin_lock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
                list_add_tail_rcu((((&raw mut (*(client_private_data)).node)) as *mut list_head), (((&raw mut (*(xiaomi_touch_data)).private_data_list)) as *mut list_head));
                spin_unlock((((&raw mut (*(xiaomi_touch_data)).private_data_lock)) as *mut spinlock));
            } else {
                {
                    if ((current_log_level) >= ((((2 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_W][%s:%d]: touch id has set, don't select again!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (386 as i32)) };
                    }
                }
            }
            return (0 as i64);
        },
        1 => '__kf_sw_1: {
            if ((((user_size) as u64)) != ((214u64))) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: error get hw param size %d %lu, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (392 as i32), user_size, (214u64)) };
                    }
                }
                return ((((22 as i32)).wrapping_neg()) as i64);
            } else {
                let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = get_xiaomi_touch_driver_param((*(client_private_data)).touch_id);
                if (!(!(xiaomi_touch_driver_param).is_null())) {
                    {
                        if ((current_log_level) >= ((((1 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: get hardware info failed, please select touch id first\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (400 as i32)) };
                        }
                    }
                    return ((((1 as i32)).wrapping_neg()) as i64);
                }
                return ((copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (*(xiaomi_touch_driver_param)).hardware_param)) as *mut hardware_param)) as *const core::ffi::c_void), ((user_size) as u64))) as i64);
            }
            return ((((1 as i32)).wrapping_neg()) as i64);
        },
        0 => '__kf_sw_1: {
            return ((xiaomi_touch_mode(client_private_data, user_size, arg)) as i64);
        },
        _ => '__kf_sw_1: {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: unrecognize user cmd, magic number is %d, cmd is %d, size is %d, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_dev_ioctl\0".as_ptr()) as *const u8), (414 as i32), user_magic_number, user_cmd, user_size) };
                }
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        },
    }
    return ((((22 as i32)).wrapping_neg()) as i64);
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_operation_init(mut temp_xiaomi_touch: *mut xiaomi_touch) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(temp_xiaomi_touch).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: xiaomi touch is NULL, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_operation_init\0".as_ptr()) as *const u8), (446 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    ret = misc_register((((&raw mut (misc_dev))) as *mut miscdevice));
    xiaomi_touch = temp_xiaomi_touch;
    if (ret) != 0 {
        if ((current_log_level) >= ((((1 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: create misc device err:%d\n\0".as_ptr()) as *const u8), ((b"xiaomi_touch_operation_init\0".as_ptr()) as *const u8), (452 as i32), ret) };
        }
    }
    return ret;
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_operation_remove() -> i32 {
    misc_deregister((((&raw mut (misc_dev))) as *mut miscdevice));
    return (0 as i32);
}

