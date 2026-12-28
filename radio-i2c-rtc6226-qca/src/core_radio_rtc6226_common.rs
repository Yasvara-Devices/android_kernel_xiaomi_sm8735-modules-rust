// ===========================================================================
// LAYER 1: Module Core Logic — radio_rtc6226_common
// Source: qcom/opensource/bt-kernel/rtc6226/radio-rtc6226-common.c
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
    pub static mut de: u16 = 0 as u16;
    #[unsafe(no_mangle)]
    pub static mut rtc6226_wq: wait_queue_head = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut rtc6226_wq_flag: i32 = (2 as i32);
    pub static rtc6226_fops: v4l2_file_operations = unsafe { { let mut __init: v4l2_file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(video_ioctl2);
__init.read = Some(rtc6226_fops_read);
__init.poll = Some(rtc6226_fops_poll);
__init.open = Some(rtc6226_fops_open);
__init.release = Some(rtc6226_fops_release);
__init } };
    #[unsafe(no_mangle)]
    pub static rtc6226_ioctl_ops: v4l2_ioctl_ops = unsafe { { let mut __init: v4l2_ioctl_ops = core::mem::zeroed();
__init.vidioc_querycap = Some(rtc6226_vidioc_querycap);
__init.vidioc_g_audio = Some(rtc6226_vidioc_g_audio);
__init.vidioc_g_tuner = Some(rtc6226_vidioc_g_tuner);
__init.vidioc_s_tuner = Some(rtc6226_vidioc_s_tuner);
__init.vidioc_g_frequency = Some(rtc6226_vidioc_g_frequency);
__init.vidioc_s_frequency = Some(rtc6226_vidioc_s_frequency);
__init.vidioc_s_hw_freq_seek = Some(rtc6226_vidioc_s_hw_freq_seek);
__init.vidioc_dqbuf = Some(rtc6226_vidioc_dqbuf);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rtc6226_viddev_template: video_device = unsafe { { let mut __init: video_device = core::mem::zeroed();
__init.fops = (((&raw const (rtc6226_fops))) as *const v4l2_file_operations);
__init.name[0] = 114u8;
__init.name[1] = 116u8;
__init.name[2] = 99u8;
__init.name[3] = 54u8;
__init.name[4] = 50u8;
__init.name[5] = 50u8;
__init.name[6] = 54u8;
__init.name[7] = 45u8;
__init.name[8] = 102u8;
__init.name[9] = 109u8;
__init.name[10] = 116u8;
__init.name[11] = 117u8;
__init.name[12] = 110u8;
__init.name[13] = 101u8;
__init.name[14] = 114u8;
__init.release = Some(video_device_release_empty);
__init.ioctl_ops = (((&raw const (rtc6226_ioctl_ops))) as *const v4l2_ioctl_ops);
__init } };
}
use __globals::de;
pub use __globals::rtc6226_wq;
pub use __globals::rtc6226_wq_flag;
use __globals::rtc6226_fops;
pub use __globals::rtc6226_ioctl_ops;
pub use __globals::rtc6226_viddev_template;

core::arch::global_asm!(".globl init_module\n.set init_module, rtc6226_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, rtc6226_exit");

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_q_event(mut radio: *mut rtc6226_device, mut event: u32) {
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut evt: u8 = ((event) as u8);
    data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((1 as i32)) as isize))) as *mut kfifo);
    (0 as i32);
    if ({ let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = (((((&raw mut (evt))) as *mut u8)) as *const core::ffi::c_void);
let mut __n: u64 = (((1 as i32)) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock), __flags);
__ret }) != 0 {
        __wake_up((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 156
unsafe extern "C" fn rtc6226_set_chan(mut radio: *mut rtc6226_device, mut chan: u16) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut current_chan: u16 = 0 as u16;
    '__lbl_done: {
        current_chan = (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((32767 as i32)))) as u16);
        (0 as i32);
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32767 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((32768 as i32)) | (((chan) as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (3 as i32));
        if ((retval) < ((0 as i32))) {
            (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = current_chan;
            break '__lbl_done;
        }
    } // label: done
    (0 as i32);
    return retval;
    0 as i32
}

// source line 182
unsafe extern "C" fn rtc6226_get_freq(mut radio: *mut rtc6226_device, mut freq: *mut u32) -> i32 {
    let mut chan: u16 = 0 as u16;
    let mut rssi: u16 = 0 as u16;
    let mut retval: i32 = 0 as i32;
    '__lbl_end: {
        rssi = (0 as u16);
        (0 as i32);
        retval = rtc6226_get_register(radio, (30 as i32));
        if ((retval) < ((0 as i32))) {
            (0 as i32);
            break '__lbl_end;
        }
        chan = (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((30 as i32)) as isize))) as i32)) & ((32767 as i32)))) as u16);
        retval = rtc6226_get_register(radio, (11 as i32));
        rssi = (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((255 as i32)))) as u16);
        (0 as i32);
        (*(freq)) = ((((((chan) as i32)).wrapping_mul((10 as i32)))) as u32);
        (0 as i32);
        if ((((rssi) as i32)) < ((((*(radio)).rssi_th) as i32))) {
            rtc6226_q_event(radio, (((8 as i32)) as u32));
        } else {
            rtc6226_q_event(radio, (((9 as i32)) as u32));
        }
    } // label: end
    return retval;
    0 as i32
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_set_freq(mut radio: *mut rtc6226_device, mut freq: u32) -> i32 {
    let mut band_bottom: u32 = 0 as u32;
    let mut chan: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut retval: i32 = 0 as i32;
    '__lbl_end: {
        retval = (0 as i32);
        (0 as i32);
        band_bottom = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize))) as i32)) & ((32767 as i32)))).wrapping_mul((10 as i32)))) as u32);
        if ((freq) < (band_bottom)) {
            freq = band_bottom;
        }
        chan = (({ let __a: u32 = freq; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        (0 as i32);
        retval = rtc6226_set_chan(radio, chan);
        if ((retval) < ((0 as i32))) {
            (0 as i32);
            break '__lbl_end;
        }
        {
            i = (((18 as i32)) as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
                retval = rtc6226_get_register(radio, ((i) as i32));
                if ((retval) < ((0 as i32))) {
                    (0 as i32);
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    return retval;
    0 as i32
}

// source line 258
unsafe extern "C" fn rtc6226_set_seek(mut radio: *mut rtc6226_device, mut seek_up: u32, mut seek_wrap: u32) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut seekcfg1_val: u16 = 0 as u16;
    '__lbl_done: {
        retval = (0 as i32);
        seekcfg1_val = (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize));
        (0 as i32);
        if (seek_wrap) != 0 {
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((8192 as i32)))) as u16))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u16))); *__lp = __nv; __nv };
        }
        if (seek_up) != 0 {
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
        } else {
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16384 as i32)))) as u16))); *__lp = __nv; __nv };
        }
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (5 as i32));
        if ((retval) < ((0 as i32))) {
            (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = seekcfg1_val;
            break '__lbl_done;
        }
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (5 as i32));
        if ((retval) < ((0 as i32))) {
            (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize)) = seekcfg1_val;
            break '__lbl_done;
        }
    } // label: done
    (0 as i32);
    return retval;
    0 as i32
}

// source line 296
unsafe extern "C" fn rtc6226_update_search_list(mut radio: *mut rtc6226_device, mut freq: i32) {
    let mut temp_freq: i32 = freq;
    let mut index: i32 = ((core::ptr::read_unaligned(((&raw mut ((*(radio)).srch_list).num_stations_found)) as *const u8)) as i32);
    temp_freq = ((temp_freq).wrapping_sub(((((((*(radio)).recv_conf).band_low_limit) as i32)).wrapping_mul((10 as i32)))));
    temp_freq = { let __a: i32 = temp_freq; let __b: i32 = (50 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(radio)).srch_list).rel_freq)) as *mut rtc6226_rel_freq)).wrapping_offset((index) as isize))).rel_freq_lsb)) as *mut u8, ((((temp_freq) & ((255 as i32)))) as u8));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut ((*(radio)).srch_list).rel_freq)) as *mut rtc6226_rel_freq)).wrapping_offset((index) as isize))).rel_freq_msb)) as *mut u8, ((((((temp_freq) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8));
    { let __up = ((&raw mut ((*(radio)).srch_list).num_stations_found)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_scan(mut work: *mut work_struct) {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut current_freq_khz: i32 = 0 as i32;
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut len: i32 = 0 as i32;
    let mut next_freq_khz: u32 = 0 as u32;
    let mut retval: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rssi: i32 = 0 as i32;
    let mut __flags: u64 = 0 as u64;
    let mut __ret: u32 = 0 as u32;
    let mut __tmp: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __buf: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    let mut __n: u64 = 0 as u64;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    '__lbl_seek_cancelled: {
        '__lbl_seek_tune_fail: {
            current_freq_khz = (0 as i32);
            len = (0 as i32);
            retval = (0 as i32);
            (0 as i32);
            radio = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((2248 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rtc6226_device) };
            retval = rtc6226_get_freq(radio, (((((&raw mut (current_freq_khz))) as *mut i32)) as *mut u32));
            if ((retval) < ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s fail to get freq\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                break '__lbl_seek_tune_fail;
            }
            (0 as i32);
            (*(radio)).seek_tune_status = (((3 as i32)) as u8);
            retval = rtc6226_set_freq(radio, ((((((((*(radio)).recv_conf).band_low_limit) as i32)).wrapping_mul((10 as i32)))) as u32));
            if ((retval) < ((0 as i32))) {
                break '__lbl_seek_tune_fail;
            }
            if (!((wait_for_completion_timeout((((&raw mut (*(radio)).completion)) as *mut completion), msecs_to_jiffies((((3000 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x013rtc6226: In %s, didn't receive STC for tune\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                rtc6226_q_event(radio, (((7 as i32)) as u32));
                return;
            }
            '__kf_loop_1: while ((1 as i32)) != 0 {
                if (*(radio)).is_search_cancelled {
                    { {
}
_printk(((b"\x013rtc6226: %s: scan cancelled\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    if (((((*(radio)).g_search_mode) as i32)) == ((2 as i32))) {
                        break '__lbl_seek_tune_fail;
                    } else {
                        break '__lbl_seek_cancelled;
                    }
                    break '__lbl_seek_cancelled;
                } else {
                    if (((*(radio)).mode) != ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013rtc6226: %s: FM is not in proper state\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                        rtc6226_q_event(radio, (((7 as i32)) as u32));
                        return;
                    }
                }
                retval = rtc6226_set_seek(radio, (((1 as i32)) as u32), (0 as u32));
                if ((retval) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s seek fail %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8), retval) };
                    break '__lbl_seek_tune_fail;
                }
                if (!((wait_for_completion_timeout((((&raw mut (*(radio)).completion)) as *mut completion), msecs_to_jiffies((((15000 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x013rtc6226: %s:timeout didn't receive STC for seek\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    rtc6226_get_all_registers(radio);
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                            (0 as i32);
                        }
                    }
                    rtc6226_q_event(radio, (((7 as i32)) as u32));
                    return;
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s: received STC for seek\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                }
                retval = rtc6226_get_freq(radio, (((&raw mut (next_freq_khz))) as *mut u32));
                if ((retval) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s fail to get freq\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    break '__lbl_seek_tune_fail;
                }
                (0 as i32);
                retval = rtc6226_get_register(radio, (11 as i32));
                if ((retval) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s read fail to RSSI\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    break '__lbl_seek_tune_fail;
                }
                rssi = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((255 as i32)));
                (0 as i32);
                if (((((((*(radio)).g_search_mode) as i32)) == ((1 as i32)))) && (((rssi) >= ((((*(radio)).rssi_th) as i32))))) {
                    rtc6226_q_event(radio, (((1 as i32)) as u32));
                }
                if (*(radio)).is_search_cancelled {
                    { {
}
_printk(((b"\x013rtc6226: %s: scan cancelled\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    if (((((*(radio)).g_search_mode) as i32)) == ((2 as i32))) {
                        break '__lbl_seek_tune_fail;
                    } else {
                        break '__lbl_seek_cancelled;
                    }
                    break '__lbl_seek_cancelled;
                } else {
                    if (((*(radio)).mode) != ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x013rtc6226: %s: FM is not in proper state\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                        rtc6226_q_event(radio, (((7 as i32)) as u32));
                        return;
                    }
                }
                (0 as i32);
                if (((((((*(radio)).g_search_mode) as i32)) == ((1 as i32)))) && (((rssi) >= ((((*(radio)).rssi_th) as i32))))) {
                    msleep((((((*(radio)).dwell_time_sec).wrapping_mul((1000 as i32)))) as u32));
                    (0 as i32);
                    rtc6226_q_event(radio, (((3 as i32)) as u32));
                } else {
                    if (((((((*(radio)).g_search_mode) as i32)) == ((2 as i32)))) && (((rssi) >= ((((*(radio)).rssi_th) as i32))))) {
                        rtc6226_update_search_list(radio, ((next_freq_khz) as i32));
                    }
                }
                (0 as i32);
                if ((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32)) & ((8192 as i32)))) != 0) || (((((((((((*(radio)).recv_conf).band_high_limit) as i32)).wrapping_mul((10 as i32)))) as u32)) == (next_freq_khz)))) {
                    { {
}
_printk(((b"\x013rtc6226: %s Seek one more time if lower freq is valid\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                    retval = rtc6226_set_seek(radio, (((1 as i32)) as u32), (((1 as i32)) as u32));
                    if ((retval) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013rtc6226: %s seek fail %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8), retval) };
                        break '__lbl_seek_tune_fail;
                    }
                    if (!((wait_for_completion_timeout((((&raw mut (*(radio)).completion)) as *mut completion), msecs_to_jiffies((((15000 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x013rtc6226: timeout didn't receive STC for seek\n\0".as_ptr()) as *const u8)) };
                        rtc6226_q_event(radio, (((7 as i32)) as u32));
                        return;
                    } else {
                        { {
}
_printk(((b"\x013rtc6226: %s: received STC for seek\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                        retval = rtc6226_get_freq(radio, (((&raw mut (next_freq_khz))) as *mut u32));
                        if ((retval) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013rtc6226: %s getFreq failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                            break '__lbl_seek_tune_fail;
                        }
                        retval = rtc6226_get_register(radio, (11 as i32));
                        if ((retval) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013rtc6226: %s read fail to RSSI\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
                            break '__lbl_seek_tune_fail;
                        }
                        rssi = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((255 as i32)));
                        (0 as i32);
                        if ((((((((((((*(radio)).recv_conf).band_low_limit) as i32)).wrapping_mul((10 as i32)))) as u32)) == (next_freq_khz))) && (((rssi) >= ((((*(radio)).rssi_th) as i32))))) {
                            { {
}
_printk(((b"\x013rtc6226: lower band freq is valid\n\0".as_ptr()) as *const u8)) };
                            rtc6226_q_event(radio, (((1 as i32)) as u32));
                            msleep((((((*(radio)).dwell_time_sec).wrapping_mul((1000 as i32)))) as u32));
                            rtc6226_q_event(radio, (((3 as i32)) as u32));
                        }
                    }
                    break '__kf_loop_1;
                }
            }
        } // label: seek_tune_fail
        if (((((*(radio)).g_search_mode) as i32)) == ((2 as i32))) {
            len = ((((((((((core::ptr::read_unaligned(((&raw mut ((*(radio)).srch_list).num_stations_found)) as *const u8)) as i32)).wrapping_mul((2 as i32)))) as u64)).wrapping_add((1u64)))) as i32);
            data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((0 as i32)) as isize))) as *mut kfifo);
            { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = (((((&raw mut (*(radio)).srch_list)) as *mut rtc6226_srch_list_compl)) as *const core::ffi::c_void);
let mut __n: u64 = ((len) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock), __flags);
__ret };
            rtc6226_q_event(radio, (((14 as i32)) as u32));
        }
    } // label: seek_cancelled
    retval = rtc6226_set_freq(radio, ((current_freq_khz) as u32));
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: %s: Tune to orig freq failed with error %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8), retval) };
    } else {
        if (!((wait_for_completion_timeout((((&raw mut (*(radio)).completion)) as *mut completion), msecs_to_jiffies((((3000 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x013rtc6226: %s: didn't receive STD for tune\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
        } else {
            { {
}
_printk(((b"\x013rtc6226: %s: received STD for tune\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8)) };
        }
    }
    rtc6226_rds_on(radio);
    rtc6226_q_event(radio, (((2 as i32)) as u32));
    rtc6226_q_event(radio, (((1 as i32)) as u32));
    (*(radio)).seek_tune_status = (0 as u8);
    { {
}
_printk(((b"\x013rtc6226: %s seek cancelled %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_scan\0".as_ptr()) as *const u8), retval) };
    return;
}

// source line 508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_cancel_seek(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = (0 as i32);
    (0 as i32);
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
    retval = rtc6226_set_register(radio, (5 as i32));
    complete((((&raw mut (*(radio)).completion)) as *mut completion));
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    (*(radio)).is_search_cancelled = ((1 as i32)) != 0;
    if (((((*(radio)).g_search_mode) as i32)) == ((0 as i32))) {
        rtc6226_q_event(radio, (((2 as i32)) as u32));
    }
    return retval;
}

// source line 529
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_search(mut radio: *mut rtc6226_device, mut on: bool) {
    let mut current_freq_khz: i32 = (*(radio)).tuned_freq_khz;
    if on {
        (0 as i32);
        queue_delayed_work((*(radio)).wqueue_scan, (((&raw mut (*(radio)).work_scan)) as *mut delayed_work), msecs_to_jiffies((((10 as i32)) as u32)));
    } else {
        rtc6226_cancel_seek(radio);
    }
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_start(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    let mut i2c_error: u8 = 0 as u8;
    let mut initbuf: [u16; 1] = core::mem::zeroed::<[u16; 1]>();
    '__lbl_done: {
        initbuf = { let mut __init: [u16; 1] = core::mem::zeroed();
__init[0] = (0 as u16);
__init };
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((8 as i32)) as isize)) = (0 as u16);
        i2c_error = (0 as u8);
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((5802 as i32)) as u16);
        retval = rtc6226_set_register(radio, (0 as i32));
        '__kf_loop_1: while ((((retval) < ((0 as i32)))) && (((((i2c_error) as i32)) < ((10 as i32))))) {
            retval = rtc6226_set_register(radio, (0 as i32));
            { let __old = i2c_error; let __nv = (__old).wrapping_add(1); i2c_error = __nv; __old };
        }
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s set to fail retval = %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_start\0".as_ptr()) as *const u8), retval) };
        }
        msleep((((30 as i32)) as u32));
        i2c_error = (0 as u8);
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((38570 as i32)) as u16);
        retval = rtc6226_set_register(radio, (0 as i32));
        '__kf_loop_2: while ((((retval) < ((0 as i32)))) && (((((i2c_error) as i32)) < ((10 as i32))))) {
            retval = rtc6226_set_register(radio, (0 as i32));
            { let __old = i2c_error; let __nv = (__old).wrapping_add(1); i2c_error = __nv; __old };
        }
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s set to fail 0x96AA %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_start\0".as_ptr()) as *const u8), retval) };
        }
        msleep((((30 as i32)) as u32));
        rtc6226_get_register(radio, (0 as i32));
        rtc6226_get_register(radio, (1 as i32));
        (0 as i32);
        retval = rtc6226_get_all_registers(radio);
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (*((((&raw mut (initbuf))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((56 as i32)) as u16);
        retval = rtc6226_set_serial_registers(radio, (((&raw mut (initbuf))) as *mut u16), (64 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        (*((((&raw mut (initbuf))) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((49408 as i32)) as u16);
        retval = rtc6226_set_serial_registers(radio, (((&raw mut (initbuf))) as *mut u16), (142 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
    } // label: done
    return retval;
    0 as i32
}

// source line 640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_stop(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_done: {
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16384 as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (4 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16384 as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (2 as i32));
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((6 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (6 as i32));
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (((5802 as i32)) as u16);
        retval = rtc6226_set_register(radio, (0 as i32));
    } // label: done
    return retval;
    0 as i32
}

// source line 669
unsafe extern "C" fn rtc6226_get_rds(mut radio: *mut rtc6226_device) {
    let mut retval: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    retval = rtc6226_get_all_registers(radio);
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: %s read fail%d\n\0".as_ptr()) as *const u8), ((b"rtc6226_get_rds\0".as_ptr()) as *const u8), retval) };
        mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
        return;
    }
    (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((12 as i32)) as isize));
    (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((13 as i32)) as isize));
    (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((14 as i32)) as isize));
    (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((15 as i32)) as isize));
    (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((49152 as i32)))) >> (((14 as i32)) as u32))) as u8);
    (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((12288 as i32)))) >> (((12 as i32)) as u32))) as u8);
    (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((3072 as i32)))) >> (((10 as i32)) as u32))) as u8);
    (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((768 as i32)))) >> (((8 as i32)) as u32))) as u8);
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
}

// source line 693
unsafe extern "C" fn rtc6226_pi_check(mut radio: *mut rtc6226_device, mut current_pi: u16) {
    if (((((*(radio)).pi) as i32)) != (((current_pi) as i32))) {
        (0 as i32);
        (*(radio)).pi = current_pi;
    } else {
        (0 as i32);
    }
}

// source line 704
unsafe extern "C" fn rtc6226_pty_check(mut radio: *mut rtc6226_device, mut current_pty: u8) {
    if (((((*(radio)).pty) as i32)) != (((current_pty) as i32))) {
        (0 as i32);
        (*(radio)).pty = current_pty;
    } else {
        (0 as i32);
    }
}

// source line 715
unsafe extern "C" fn is_new_freq(mut radio: *mut rtc6226_device, mut freq: u32) -> bool {
    let mut i: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(radio)).af_info2).size) as i32)))) { break '__kf_loop_1; }
            if ((freq) == ((*((((&raw mut ((*(radio)).af_info2).af_list)) as *mut u32)).wrapping_offset((i) as isize)))) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 727
unsafe extern "C" fn is_different_af_list(mut radio: *mut rtc6226_device) -> bool {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut freq: u32 = 0 as u32;
    if ((((*(radio)).af_info1).orig_freq_khz) != (((*(radio)).af_info2).orig_freq_khz)) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(radio)).af_info1).size) as i32)))) { break '__kf_loop_1; }
            freq = (*((((&raw mut ((*(radio)).af_info1).af_list)) as *mut u32)).wrapping_offset((i) as isize));
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((((*(radio)).af_info2).size) as i32)))) { break '__kf_loop_2; }
                    if ((freq) == ((*((((&raw mut ((*(radio)).af_info2).af_list)) as *mut u32)).wrapping_offset((j) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) == (((((*(radio)).af_info2).size) as i32))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 751
unsafe extern "C" fn is_valid_freq(mut radio: *mut rtc6226_device, mut freq: u32) -> bool {
    let mut band_low_limit: u32 = 0 as u32;
    let mut band_high_limit: u32 = 0 as u32;
    let mut spacing: u8 = (0 as u8);
    band_low_limit = ((((((((*(radio)).recv_conf).band_low_limit) as i32)).wrapping_mul((10 as i32)))) as u32);
    band_high_limit = ((((((((*(radio)).recv_conf).band_high_limit) as i32)).wrapping_mul((10 as i32)))) as u32);
    if (((*(radio)).space) == ((0 as i32))) {
        spacing = (((200 as i32)) as u8);
    } else {
        if (((*(radio)).space) == ((1 as i32))) {
            spacing = (((100 as i32)) as u8);
        } else {
            if (((*(radio)).space) == ((2 as i32))) {
                spacing = (((50 as i32)) as u8);
            } else {
                return ((0 as i32)) != 0;
            }
        }
    }
    if ((((((freq) >= (band_low_limit))) && (((freq) <= (band_high_limit))))) && ((({ let __a: u32 = ((freq).wrapping_sub(band_low_limit)); let __b: u32 = ((spacing) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 777
unsafe extern "C" fn rtc6226_update_af_list(mut radio: *mut rtc6226_device) {
    let mut retval: bool = false;
    let mut i: u8 = (0 as u8);
    let mut af_data: u8 = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8);
    let mut af_freq_khz: u32 = 0 as u32;
    let mut tuned_freq_khz: u32 = 0 as u32;
    let mut buff: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut ev: af_list_ev = core::mem::zeroed::<af_list_ev>();
    let mut lock: spinlock = (*((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((5 as i32)) as isize));
    rtc6226_get_freq(radio, (((&raw mut (tuned_freq_khz))) as *mut u32));
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: u8 = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8); af_data = __v; __v } }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if ((((((af_data) as i32)) >= ((225 as i32)))) && (((((af_data) as i32)) <= ((249 as i32))))) {
                (0 as i32);
                ((*(radio)).af_info2).inval_freq_cnt = (0 as u8);
                ((*(radio)).af_info2).cnt = (0 as u8);
                ((*(radio)).af_info2).orig_freq_khz = (0 as u32);
                ((*(radio)).af_info2).cnt = ((((((af_data) as i32)).wrapping_sub((224 as i32)))) as u8);
                ((*(radio)).af_info2).orig_freq_khz = tuned_freq_khz;
                ((*(radio)).af_info2).pi = (*(radio)).pi;
                (0 as i32);
            } else {
                if ((((((((((af_data) as i32)) >= ((1 as i32)))) && (((((af_data) as i32)) <= ((204 as i32)))))) && (((((*(radio)).af_info2).orig_freq_khz) != ((0 as u32)))))) && (((((((*(radio)).af_info2).size) as i32)) < ((25 as i32))))) {
                    af_freq_khz = (((((87500 as i32)).wrapping_add(((((af_data) as i32)).wrapping_mul((100 as i32)))))) as u32);
                    retval = is_valid_freq(radio, af_freq_khz);
                    if (!(retval)) {
                        (0 as i32);
                        { let __lp = ((&raw mut ((*(radio)).af_info2).inval_freq_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        continue '__kf_loop_1;
                    }
                    retval = is_new_freq(radio, af_freq_khz);
                    if (!(retval)) {
                        (0 as i32);
                        { let __lp = ((&raw mut ((*(radio)).af_info2).inval_freq_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        continue '__kf_loop_1;
                    }
                    (*((((&raw mut ((*(radio)).af_info2).af_list)) as *mut u32)).wrapping_offset(({ let __lp = ((&raw mut ((*(radio)).af_info2).size)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = af_freq_khz;
                    (0 as i32);
                    if ((((((((((*(radio)).af_info2).size) as i32)).wrapping_add(((((*(radio)).af_info2).inval_freq_cnt) as i32)))) == (((((*(radio)).af_info2).cnt) as i32)))) && ((((is_different_af_list(radio)) as i32)) != 0)) {
                        ((*(radio)).af_info1).cnt = ((*(radio)).af_info2).cnt;
                        ((*(radio)).af_info1).size = ((*(radio)).af_info2).size;
                        ((*(radio)).af_info1).pi = ((*(radio)).af_info2).pi;
                        ((*(radio)).af_info1).orig_freq_khz = ((*(radio)).af_info2).orig_freq_khz;
                        memset((((((&raw mut ((*(radio)).af_info1).af_list)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (100u64));
                        memcpy((((((&raw mut ((*(radio)).af_info1).af_list)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut ((*(radio)).af_info2).af_list)) as *mut u32)) as *const core::ffi::c_void), (100u64));
                        memset((((((&raw mut (ev))) as *mut af_list_ev)) as *mut core::ffi::c_void), (0 as i32), (107u64));
                        core::ptr::write_unaligned(((&raw mut (ev).tune_freq_khz)) as *mut u32, ((*(radio)).af_info1).orig_freq_khz);
                        core::ptr::write_unaligned(((&raw mut (ev).pi_code)) as *mut u16, (*(radio)).pi);
                        core::ptr::write_unaligned(((&raw mut (ev).af_size)) as *mut u8, ((*(radio)).af_info1).size);
                        memcpy((((((((((&raw mut (ev).af_list)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(radio)).af_info1).af_list)) as *mut u32)) as *const core::ffi::c_void), ((((((core::ptr::read_unaligned(((&raw mut (ev).af_size)) as *const u8)) as i32)).wrapping_mul((4 as i32)))) as u64));
                        buff = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((5 as i32)) as isize))) as *mut kfifo);
                        { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (lock))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = buff;
let mut __buf: *const core::ffi::c_void = (((((((&raw mut (ev))) as *mut af_list_ev)) as *mut u8)) as *const core::ffi::c_void);
let mut __n: u64 = (((((7 as i32)).wrapping_add(((((core::ptr::read_unaligned(((&raw mut (ev).af_size)) as *const u8)) as i32)).wrapping_mul((4 as i32)))))) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((&raw mut (lock))) as *mut spinlock), __flags);
__ret };
                        (0 as i32);
                        rtc6226_q_event(radio, (((15 as i32)) as u32));
                    }
                }
            }
        }
    }
}

// source line 878
unsafe extern "C" fn rtc6226_update_ps(mut radio: *mut rtc6226_device, mut addr: u8, mut ps: u8) {
    let mut i: u8 = 0 as u8;
    let mut ps_txt_chg: bool = ((0 as i32)) != 0;
    let mut ps_cmplt: bool = ((1 as i32)) != 0;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    (0 as i32);
    if (((((*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((addr) as isize))) as i32)) == (((ps) as i32))) {
        if (((((*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize))) as i32)) < ((2 as i32))) {
            { let __lp = ((((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            (*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize)) = (((2 as i32)) as u8);
            (*((((&raw mut (*(radio)).ps_tmp1)) as *mut u8)).wrapping_offset((addr) as isize)) = ps;
        }
    } else {
        if (((((*((((&raw mut (*(radio)).ps_tmp1)) as *mut u8)).wrapping_offset((addr) as isize))) as i32)) == (((ps) as i32))) {
            if (((((*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize))) as i32)) >= ((2 as i32))) {
                ps_txt_chg = ((1 as i32)) != 0;
                (*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize)) = (((3 as i32)) as u8);
            } else {
                (*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize)) = (((2 as i32)) as u8);
            }
            (*((((&raw mut (*(radio)).ps_tmp1)) as *mut u8)).wrapping_offset((addr) as isize)) = (*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((addr) as isize));
            (*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((addr) as isize)) = ps;
        } else {
            if (!(((*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize))) != 0)) {
                (*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((addr) as isize)) = ps;
                (*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((addr) as isize)) = (((1 as i32)) as u8);
            } else {
                (*((((&raw mut (*(radio)).ps_tmp1)) as *mut u8)).wrapping_offset((addr) as isize)) = ps;
            }
        }
    }
    if ps_txt_chg {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) > ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
            if (((((*((((&raw mut (*(radio)).ps_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) < ((2 as i32))) {
                (0 as i32);
                ps_cmplt = ((0 as i32)) != 0;
                return;
            }
        }
    }
    if ps_cmplt {
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < ((8 as i32)))) && ((((((*((((&raw mut (*(radio)).ps_display)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((i) as isize))) as i32)))))) { break '__kf_loop_3; }
            }
        }
        if ((((i) as i32)) == ((8 as i32))) {
            (0 as i32);
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_4; }
                (*((((&raw mut (*(radio)).ps_display)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((13 as i32)) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((13 as i32)) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            (*(data).wrapping_offset(((0 as i32)) as isize)) = (((1 as i32)) as u8);
            (*(data).wrapping_offset(((1 as i32)) as isize)) = (*(radio)).pty;
            (*(data).wrapping_offset(((2 as i32)) as isize)) = (((((((((*(radio)).pi) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
            (*(data).wrapping_offset(((3 as i32)) as isize)) = (((((((*(radio)).pi) as i32)) & ((255 as i32)))) as u8);
            (*(data).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
            memcpy((((data).wrapping_offset(((5 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)) as *const core::ffi::c_void), (((8 as i32)) as u64));
            data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((3 as i32)) as isize))) as *mut kfifo);
            { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((3 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = ((data) as *const core::ffi::c_void);
let mut __n: u64 = (((13 as i32)) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((3 as i32)) as isize))) as *mut spinlock), __flags);
__ret };
            (0 as i32);
            rtc6226_q_event(radio, (((6 as i32)) as u32));
            kfree(((data) as *const core::ffi::c_void));
        } else {
            { {
}
_printk(((b"\x013rtc6226: %s Memory allocation failed for PTY\n\0".as_ptr()) as *const u8), ((b"rtc6226_update_ps\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 961
unsafe extern "C" fn display_rt(mut radio: *mut rtc6226_device) {
    let mut len: u8 = (0 as u8);
    let mut i: u8 = (0 as u8);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut rt_cmplt: bool = ((1 as i32)) != 0;
    (0 as i32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) < ((2 as i32))) {
                (0 as i32);
                rt_cmplt = ((0 as i32)) != 0;
                return;
            }
            if (((((*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((13 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if rt_cmplt {
        '__kf_loop_2: while ((((((len) as i32)) < ((64 as i32)))) && ((((((*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((len) as isize))) as i32)) != ((13 as i32))))) {
            { let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old };
        }
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((((i) as i32)) < (((len) as i32)))) && ((((((*((((&raw mut (*(radio)).rt_display)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) == ((((*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((i) as isize))) as i32)))))) { break '__kf_loop_3; }
            }
        }
        if ((((i) as i32)) == (((len) as i32))) {
            (0 as i32);
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((len) as i32)))) { break '__kf_loop_4; }
                (*((((&raw mut (*(radio)).rt_display)) as *mut u8)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((i) as isize));
            }
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((((((len) as i32)).wrapping_add((5 as i32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((((((len) as i32)).wrapping_add((5 as i32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            (*(data).wrapping_offset(((0 as i32)) as isize)) = len;
            (*(data).wrapping_offset(((1 as i32)) as isize)) = (*(radio)).pty;
            (*(data).wrapping_offset(((2 as i32)) as isize)) = (((((((((*(radio)).pi) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
            (*(data).wrapping_offset(((3 as i32)) as isize)) = (((((((*(radio)).pi) as i32)) & ((255 as i32)))) as u8);
            (*(data).wrapping_offset(((4 as i32)) as isize)) = (*(radio)).rt_flag;
            memcpy((((data).wrapping_offset(((5 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(radio)).rt_display)) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
            data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((2 as i32)) as isize))) as *mut kfifo);
            { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((2 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = ((data) as *const core::ffi::c_void);
let mut __n: u64 = (((((5 as i32)).wrapping_add(((len) as i32)))) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((2 as i32)) as isize))) as *mut spinlock), __flags);
__ret };
            (0 as i32);
            rtc6226_q_event(radio, (((5 as i32)) as u32));
            kfree(((data) as *const core::ffi::c_void));
        } else {
            { {
}
_printk(((b"\x013rtc6226: %s Memory allocation failed for PTY\n\0".as_ptr()) as *const u8), ((b"display_rt\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 1013
unsafe extern "C" fn rt_handler(mut radio: *mut rtc6226_device, mut ab_flg: u8, mut cnt: u8, mut addr: u8, mut rt: *mut u8) {
    let mut i: u8 = 0 as u8;
    let mut errcnt: u8 = 0 as u8;
    let mut blermax: u8 = 0 as u8;
    let mut rt_txt_chg: bool = ((0 as i32)) != 0;
    (0 as i32);
    if ((((((ab_flg) as i32)) != ((((*(radio)).rt_flag) as i32)))) && (((((*(radio)).valid_rt_flg) as i32)) != 0)) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((64u64)))) { break '__kf_loop_1; }
                if (!(((*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((i) as isize))) != 0)) {
                    (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((i) as isize)) = (((32 as i32)) as u8);
                    { let __lp = ((((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
        }
        memset((((((&raw mut (*(radio)).rt_cnt)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        memset((((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
        memset((((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    }
    (*(radio)).rt_flag = ab_flg;
    (*(radio)).valid_rt_flg = ((1 as i32)) != 0;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((cnt) as i32)))) { break '__kf_loop_2; }
            if ((((((i) as i32)) < ((2 as i32)))) && (((((cnt) as i32)) > ((2 as i32))))) {
                errcnt = (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
                blermax = (((2 as i32)) as u8);
            } else {
                errcnt = (*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((3 as i32)) as isize));
                blermax = (((2 as i32)) as u8);
            }
            if ((((errcnt) as i32)) <= (((blermax) as i32))) {
                if (!(((*(rt).wrapping_offset((i) as isize))) != 0)) {
                    (*(rt).wrapping_offset((i) as isize)) = (((32 as i32)) as u8);
                }
                if (((((*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) as i32)) == ((((*(rt).wrapping_offset((i) as isize))) as i32))) {
                    if (((((*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) as i32)) < ((2 as i32))) {
                        { let __lp = ((((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        (*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (((2 as i32)) as u8);
                        (*((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (*(rt).wrapping_offset((i) as isize));
                    }
                } else {
                    if (((((*((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) as i32)) == ((((*(rt).wrapping_offset((i) as isize))) as i32))) {
                        if (((((*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) as i32)) >= ((2 as i32))) {
                            rt_txt_chg = ((1 as i32)) != 0;
                            (*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (((3 as i32)) as u8);
                        } else {
                            (*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (((2 as i32)) as u8);
                        }
                        (*((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize));
                        (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (*(rt).wrapping_offset((i) as isize));
                    } else {
                        if (!(((*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize))) != 0)) {
                            (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (*(rt).wrapping_offset((i) as isize));
                            (*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (((1 as i32)) as u8);
                        } else {
                            (*((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)).wrapping_offset((((((addr) as i32)).wrapping_add(((i) as i32)))) as isize)) = (*(rt).wrapping_offset((i) as isize));
                        }
                    }
                }
            }
        }
    }
    if rt_txt_chg {
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_3; }
                if (((((*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) > ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
            }
        }
    }
    display_rt(radio);
}

// source line 1085
unsafe extern "C" fn rtc6226_raw_rds(mut radio: *mut rtc6226_device) {
    let mut aid: u16 = 0 as u16;
    let mut app_grp_typ: u16 = 0 as u16;
    aid = (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize));
    app_grp_typ = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((31 as i32)))) as u16);
    (0 as i32);
    (0 as i32);
    match ((((aid) as i32)) as i128) {
        25938 => '__kf_sw_1: {
            (*(radio)).utf_8_flag = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((1 as i32)))) as u8);
            (*(radio)).formatting_dir = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))) & ((1 as i32)))) as u8);
            if (((((*(radio)).ert_carrier) as i32)) != (((app_grp_typ) as i32))) {
                rtc6226_q_event(radio, (((19 as i32)) as u32));
                (*(radio)).ert_carrier = ((app_grp_typ) as u8);
            }
            break '__kf_sw_1;
        },
        19415 => '__kf_sw_1: {
            (*(radio)).rt_ert_flag = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((13 as i32)) as u32))) & ((1 as i32)))) as u8);
            if (((((*(radio)).rt_plus_carrier) as i32)) != (((app_grp_typ) as i32))) {
                rtc6226_q_event(radio, (((19 as i32)) as u32));
                (*(radio)).rt_plus_carrier = ((app_grp_typ) as u8);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
    }
}

// source line 1119
unsafe extern "C" fn rtc6226_ev_ert(mut radio: *mut rtc6226_device) {
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    if (((((*(radio)).ert_len) as i32)) <= ((0 as i32))) {
        return;
    }
    (0 as i32);
    data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((((((((*(radio)).ert_len) as i32)).wrapping_add((3 as i32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((((((((*(radio)).ert_len) as i32)).wrapping_add((3 as i32)))) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        (*(data).wrapping_offset(((0 as i32)) as isize)) = (*(radio)).ert_len;
        (*(data).wrapping_offset(((1 as i32)) as isize)) = (*(radio)).utf_8_flag;
        (*(data).wrapping_offset(((2 as i32)) as isize)) = (*(radio)).formatting_dir;
        memcpy((((data).wrapping_offset(((3 as i32)) as isize)) as *mut core::ffi::c_void), (((((&raw mut (*(radio)).ert_buf)) as *mut u8)) as *const core::ffi::c_void), (((*(radio)).ert_len) as u64));
        data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((12 as i32)) as isize))) as *mut kfifo);
        { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((12 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = ((data) as *const core::ffi::c_void);
let mut __n: u64 = (((((((*(radio)).ert_len) as i32)).wrapping_add((3 as i32)))) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((12 as i32)) as isize))) as *mut spinlock), __flags);
__ret };
        rtc6226_q_event(radio, (((21 as i32)) as u32));
        kfree(((data) as *const core::ffi::c_void));
    }
}

// source line 1142
unsafe extern "C" fn rtc6226_buff_ert(mut radio: *mut rtc6226_device) {
    let mut i: i32 = 0 as i32;
    let mut info_byte: u16 = (0 as u16);
    let mut byte_pair_index: u8 = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((31 as i32)))) as u8);
    if ((((byte_pair_index) as i32)) == ((0 as i32))) {
        (*(radio)).c_byt_pair_index = (0 as u8);
        (*(radio)).ert_len = (0 as u8);
    }
    if (((((*(radio)).c_byt_pair_index) as i32)) == (((byte_pair_index) as i32))) {
        {
            i = (2 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((3 as i32)))) { break '__kf_loop_1; }
                info_byte = (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset((i) as isize));
                (0 as i32);
                (0 as i32);
                if (((((*(radio)).ert_len) as i32)) > ((254 as i32))) {
                    return;
                }
                (*((((&raw mut (*(radio)).ert_buf)) as *mut u8)).wrapping_offset(((*(radio)).ert_len) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8);
                (*((((&raw mut (*(radio)).ert_buf)) as *mut u8)).wrapping_offset(((((((*(radio)).ert_len) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) & ((255 as i32)))) as u8);
                { let __lp = ((&raw mut (*(radio)).ert_len)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((2 as i32)) as u8)); *__lp = __nv; __nv };
                (0 as i32);
                if (((((((*(radio)).utf_8_flag) as i32)) == ((0 as i32)))) && (((((info_byte) as i32)) == ((13 as i32))))) {
                    { let __lp = ((&raw mut (*(radio)).ert_len)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); *__lp = __nv; __nv };
                    break '__kf_loop_1;
                } else {
                    if (((((((*(radio)).utf_8_flag) as i32)) == ((1 as i32)))) && ((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) >> (((8 as i32)) as u32))) == ((13 as i32))))) {
                        info_byte = (((13 as i32)) as u16);
                        { let __lp = ((&raw mut (*(radio)).ert_len)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((2 as i32)) as u8)); *__lp = __nv; __nv };
                        break '__kf_loop_1;
                    } else {
                        if (((((((*(radio)).utf_8_flag) as i32)) == ((1 as i32)))) && ((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) & ((255 as i32)))) == ((13 as i32))))) {
                            info_byte = (((13 as i32)) as u16);
                            { let __lp = ((&raw mut (*(radio)).ert_len)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            break '__kf_loop_1;
                        }
                    }
                }
            }
        }
        if ((((((byte_pair_index) as i32)) == ((31 as i32)))) || (((((info_byte) as i32)) == ((13 as i32))))) {
            rtc6226_ev_ert(radio);
            (*(radio)).c_byt_pair_index = (0 as u8);
            (*(radio)).ert_len = (0 as u8);
        }
        { let __lp = ((&raw mut (*(radio)).c_byt_pair_index)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        (*(radio)).ert_len = (0 as u8);
        (*(radio)).c_byt_pair_index = (0 as u8);
    }
}

// source line 1196
unsafe extern "C" fn rtc6226_rt_plus(mut radio: *mut rtc6226_device) {
    let mut tag_type1: u8 = 0 as u8;
    let mut tag_type2: u8 = 0 as u8;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = (0 as i32);
    let mut grp_typ: u16 = 0 as u16;
    let mut data_b: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    grp_typ = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((31 as i32)))) as u16);
    tag_type1 = ((((((((((grp_typ) as i32)) & ((7 as i32)))) << (((3 as i32)) as u32))) | ((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((13 as i32)) as u32))))) as u8);
    tag_type2 = (((((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((9 as i32)))) << (((5 as i32)) as u32))) | ((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((11 as i32)) as u32))))) as u8);
    if ((((tag_type1) as i32)) != ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add((3 as i32)); len = __nv; __nv };
    }
    if ((((tag_type2) as i32)) != ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add((3 as i32)); len = __nv; __nv };
    }
    if ((len) != ((0 as i32))) {
        { let __old = len; let __nv = __old.wrapping_add((2 as i32)); len = __nv; __nv };
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((len) as u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    } else {
        { {
}
_printk(((b"\x013rtc6226: %s:Len is zero\n\0".as_ptr()) as *const u8), ((b"rtc6226_rt_plus\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((data) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        (*(data).wrapping_offset(((0 as i32)) as isize)) = ((len) as u8);
        len = (1 as i32);
        (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (*(radio)).rt_ert_flag;
        if ((((tag_type1) as i32)) != ((0 as i32))) {
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = tag_type1;
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((7 as i32)) as u32))) & ((63 as i32)))) as u8);
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((1 as i32)) as u32))) & ((63 as i32)))) as u8);
        }
        if ((((tag_type2) as i32)) != ((0 as i32))) {
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = tag_type2;
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> (((5 as i32)) as u32))) & ((63 as i32)))) as u8);
            (*(data).wrapping_offset(({ let __old = len; let __nv = (__old).wrapping_add(1); len = __nv; __old }) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((31 as i32)))) as u8);
        }
        data_b = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset(((11 as i32)) as isize))) as *mut kfifo);
        { let mut __flags: u64 = 0 as u64;
let mut __ret: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((11 as i32)) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret = { let mut __tmp: *mut kfifo = data_b;
let mut __buf: *const core::ffi::c_void = ((data) as *const core::ffi::c_void);
let mut __n: u64 = ((len) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) };
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset(((11 as i32)) as isize))) as *mut spinlock), __flags);
__ret };
        rtc6226_q_event(radio, (((20 as i32)) as u32));
        kfree(((data) as *const core::ffi::c_void));
    } else {
        { {
}
_printk(((b"\x013rtc6226: %s:memory allocation failed\n\0".as_ptr()) as *const u8), ((b"rtc6226_rt_plus\0".as_ptr()) as *const u8)) };
    }
}

// source line 1276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_rds_handler(mut worker: *mut work_struct) {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut rt_blks: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut grp_type: u8 = 0 as u8;
    let mut addr: u8 = 0 as u8;
    let mut ab_flg: u8 = 0 as u8;
    radio = { {
}
(((((((worker) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1904 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rtc6226_device) };
    if (!(!(radio).is_null())) {
        { {
}
_printk(((b"\x013rtc6226: %s:radio is null\n\0".as_ptr()) as *const u8), ((b"rtc6226_rds_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    rtc6226_get_rds(radio);
    if (((((*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) < ((2 as i32))) {
        rtc6226_pi_check(radio, (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((0 as i32)) as isize)));
    }
    if (((((*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) < ((1 as i32))) {
        grp_type = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((11 as i32)) as u32))) as u8);
        (0 as i32);
    } else {
        return;
    }
    if (((((grp_type) as i32)) & ((1 as i32)))) != 0 {
        rtc6226_pi_check(radio, (*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)));
    }
    rtc6226_pty_check(radio, (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) >> (((5 as i32)) as u32))) & ((31 as i32)))) as u8));
    let __kf_sw_s_1: usize = match ((((grp_type) as i32)) as i128) {
        0 => 0,
        1 => 1,
        4 => 2,
        5 => 3,
        6 => 4,
        _ => 5,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            if (((((*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) <= ((2 as i32))) {
                rtc6226_update_af_list(radio);
            }
        }
        if __kf_sw_s_1 <= 1 {
            addr = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((3 as i32)))).wrapping_mul((2 as i32)))) as u8);
            (0 as i32);
            if (((((*((((&raw mut (*(radio)).bler)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) <= ((2 as i32))) {
                rtc6226_update_ps(radio, ((((addr) as i32)) as u8), (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8));
                rtc6226_update_ps(radio, ((((((addr) as i32)).wrapping_add((1 as i32)))) as u8), (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            (0 as i32);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8);
            addr = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((15 as i32)))).wrapping_mul((4 as i32)))) as u8);
            ab_flg = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((16 as i32)))) >> (((4 as i32)) as u32))) as u8);
            rt_handler(radio, ab_flg, (((4 as i32)) as u8), addr, (((&raw mut (rt_blks))) as *mut u8));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            (0 as i32);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) >> (((8 as i32)) as u32))) as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((3 as i32)) as isize))) as i32)) & ((255 as i32)))) as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
            (*((((&raw mut (rt_blks))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
            addr = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((15 as i32)))).wrapping_mul((2 as i32)))) as u8);
            ab_flg = (((((((((*((((&raw mut (*(radio)).block)) as *mut u16)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((16 as i32)))) >> (((4 as i32)) as u32))) as u8);
            (*((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)).wrapping_offset(((32 as i32)) as isize)) = (((13 as i32)) as u8);
            (*((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)).wrapping_offset(((32 as i32)) as isize)) = (((13 as i32)) as u8);
            (*((((&raw mut (*(radio)).rt_cnt)) as *mut u8)).wrapping_offset(((32 as i32)) as isize)) = (((2 as i32)) as u8);
            rt_handler(radio, ab_flg, (((2 as i32)) as u8), addr, (((&raw mut (rt_blks))) as *mut u8));
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            (0 as i32);
            rtc6226_raw_rds(radio);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            { {
}
_printk(((b"\x013rtc6226: %s Not handling the group type %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_rds_handler\0".as_ptr()) as *const u8), ((grp_type) as i32)) };
            break '__kf_sw_1;
        }
    }
    (0 as i32);
    (0 as i32);
    if ((((((*(radio)).rt_plus_carrier) as i32)) != 0) && (((((grp_type) as i32)) == ((((*(radio)).rt_plus_carrier) as i32))))) {
        rtc6226_rt_plus(radio);
    } else {
        if ((((((*(radio)).ert_carrier) as i32)) != 0) && (((((grp_type) as i32)) == ((((*(radio)).ert_carrier) as i32))))) {
            rtc6226_buff_ert(radio);
        }
    }
}

// source line 1366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_rds_on(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    (0 as i32);
    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u16))); *__lp = __nv; __nv };
    retval = rtc6226_set_register(radio, (4 as i32));
    if ((retval) < ((0 as i32))) {
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
    }
    return retval;
}

// source line 1381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_reset_rds_data(mut radio: *mut rtc6226_device) -> i32 {
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    (*(radio)).pi = (0 as u16);
    memset((((((&raw mut (*(radio)).ps_display)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (*(radio)).ps_tmp0)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (*(radio)).ps_tmp1)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (*(radio)).ps_cnt)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    memset((((((&raw mut (*(radio)).rt_display)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    memset((((((&raw mut (*(radio)).rt_tmp0)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    memset((((((&raw mut (*(radio)).rt_tmp1)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    memset((((((&raw mut (*(radio)).rt_cnt)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (64u64));
    (*(radio)).wr_index = (0 as u32);
    (*(radio)).rd_index = (0 as u32);
    memset((((*(radio)).buffer) as *mut core::ffi::c_void), (0 as i32), (((*(radio)).buf_size) as u64));
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1403
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_set_rssi_threshold(mut radio: *mut rtc6226_device, mut rssi: u16) -> i32 {
    let mut retval: i32 = (0 as i32);
    rssi = (({ let __a: i32 = ((rssi) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
    if ((((((rssi) as i32)) < ((0 as i32)))) && (((((rssi) as i32)) > ((15 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u16))); *__lp = __nv; __nv };
    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | (((((((rssi) as i32)) << (((8 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    retval = rtc6226_set_register(radio, (5 as i32));
    (*(radio)).rssi_th = ((((((rssi) as i32)).wrapping_mul((4 as i32)))) as u8);
    return retval;
}

// source line 1418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_power_down(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = (0 as i32);
    (0 as i32);
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    retval = rtc6226_stop(radio);
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    (0 as i32);
    return retval;
}

// source line 1435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_power_up(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_done: {
        retval = (0 as i32);
        mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
        (0 as i32);
        retval = rtc6226_start(radio);
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        (0 as i32);
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize)) = (((((16396 as i32)) | (((((((de) as i32)) << (((12 as i32)) as u32))) & ((4096 as i32)))))) as u16);
        retval = rtc6226_set_register(radio, (2 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (4 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((7 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (7 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((28 as i32)) as isize)) = (((9344 as i32)) as u16);
        retval = rtc6226_set_register(radio, (28 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        retval = rtc6226_set_rssi_threshold(radio, (((8 as i32)) as u16));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s fail to set rssi threshold\n\0".as_ptr()) as *const u8), ((b"rtc6226_power_up\0".as_ptr()) as *const u8)) };
        }
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((6 as i32)) as isize)) = (((32768 as i32)) as u16);
        retval = rtc6226_set_register(radio, (6 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        msleep((((30 as i32)) as u32));
        retval = rtc6226_get_all_registers(radio);
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
        (0 as i32);
    } // label: done
    (0 as i32);
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    return retval;
    0 as i32
}

// source line 1525
unsafe extern "C" fn rtc6226_fops_read(mut file: *mut file, mut buffer: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut buf_type: u32 = 0 as u32;
    let mut buf_fifo: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut data_fifo: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut len: i32 = 0 as i32;
    let mut retval: i32 = 0 as i32;
    let mut bytesused: u32 = 0 as u32;
    let mut __ret: i32 = 0 as i32;
    let mut __tmpl: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __tmpl__2: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __tmpl__3: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __flags: u64 = 0 as u64;
    let mut __ret__4: u32 = 0 as u32;
    let mut __tmp: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __n: u64 = 0 as u64;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                radio = ((video_get_drvdata(video_devdata(file))) as *mut rtc6226_device);
                buf_type = ((((1 as i32)).wrapping_neg()) as u32);
                buf_fifo = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                data_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
                len = (0 as i32);
                retval = ((1 as i32)).wrapping_neg();
                bytesused = (0 as u32);
                if ((((radio) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device)))) || (((buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
                    { {
}
_printk(((b"\x013rtc6226: %s radio/buffer is NULL\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_read\0".as_ptr()) as *const u8)) };
                    return ((((6 as i32)).wrapping_neg()) as i64);
                }
                buf_type = ((count) as u32);
                len = (256 as i32);
                (0 as i32);
                if ((((buf_type) < ((((13 as i32)) as u32)))) && (((buf_type) >= ((0 as u32))))) {
                    data_fifo = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset((buf_type) as isize))) as *mut kfifo);
                    if ((buf_type) == ((((1 as i32)) as u32))) {
                        if (({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(({ let mut __tmpl: *mut kfifo = data_fifo;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) != 0)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __tmpl__2: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
let mut __tmpl__3: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __tmpl__2: *mut kfifo = data_fifo;
((((*(__tmpl__2)).kfifo).r#in).wrapping_sub(((*(__tmpl__2)).kfifo).out)) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ({ let mut __tmpl__3: *mut kfifo = data_fifo;
((((*(__tmpl__3)).kfifo).r#in).wrapping_sub(((*(__tmpl__3)).kfifo).out)) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) < ((0 as i32))) {
                            return ((((4 as i32)).wrapping_neg()) as i64);
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s invalid buffer type\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_read\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if ((len) <= ((256 as i32))) {
                    bytesused = __kfifo_uint_must_check_helper({ let mut __flags: u64 = 0 as u64;
let mut __ret__4: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((buf_type) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret__4 = __kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo = data_fifo;
let mut __buf: *mut core::ffi::c_void = (((((((((&raw mut (buf_fifo))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void);
let mut __n: u64 = ((len) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) });
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((buf_type) as isize))) as *mut spinlock), __flags);
__ret__4 });
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s kfifo_out_locked can not use len more than 128\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_read\0".as_ptr()) as *const u8)) };
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                retval = ((copy_to_user(((buffer) as *mut core::ffi::c_void), (((((((((&raw mut (buf_fifo))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((bytesused) as u64))) as i32);
                if ((retval) > ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s Failed to copy %d bytes data\n\0".as_ptr()) as *const u8), ((b"rtc6226_fops_read\0".as_ptr()) as *const u8), retval) };
                    return ((((11 as i32)).wrapping_neg()) as i64);
                }
                retval = ((bytesused) as i32);
                return ((retval) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 1576
unsafe extern "C" fn rtc6226_fops_poll(mut file: *mut file, mut pts: *mut poll_table_struct) -> u32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((4096 as i32)))) == ((0 as i32))) {
        rtc6226_rds_on(radio);
    }
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    poll_wait(file, (((&raw mut (*(radio)).read_queue)) as *mut wait_queue_head), pts);
    if (((*(radio)).rd_index) != ((*(radio)).wr_index)) {
        retval = (65 as i32);
    }
    return ((retval) as u32);
}

// source line 1597
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_vidioc_g_ctrl(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut ctrl: *mut v4l2_control) -> i32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    (0 as i32);
    mutex_lock((((&raw mut (*(radio)).lock)) as *mut mutex));
    match (((*(ctrl)).id) as i128) {
        10025217 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        10025218 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        10025224 | 9963781 => '__kf_sw_1: {
            (*(ctrl)).value = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((15 as i32)));
            break '__kf_sw_1;
        },
        10025221 | 9963785 => '__kf_sw_1: {
            (*(ctrl)).value = (if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((16384 as i32)))) == ((0 as i32))) { (1 as i32) } else { (0 as i32) });
            break '__kf_sw_1;
        },
        10025220 => '__kf_sw_1: {
            (*(ctrl)).value = (if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((32768 as i32)))) == ((0 as i32))) { (1 as i32) } else { (0 as i32) });
            break '__kf_sw_1;
        },
        10025225 => '__kf_sw_1: {
            (*(ctrl)).value = (*(radio)).band;
            break '__kf_sw_1;
        },
        10025230 => '__kf_sw_1: {
            (*(ctrl)).value = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as i32)) & ((3840 as i32)));
            break '__kf_sw_1;
        },
        10025233 => '__kf_sw_1: {
            rtc6226_get_all_registers(radio);
            (*(ctrl)).value = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((255 as i32)));
            (0 as i32);
            break '__kf_sw_1;
        },
        10025219 => '__kf_sw_1: {
            (*(ctrl)).value = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((65535 as i32)));
            (0 as i32);
            break '__kf_sw_1;
        },
        134217744 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        134217736 | 134217790 => '__kf_sw_1: {
            (*(ctrl)).value = (((*(radio)).rssi_th) as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            retval = ((22 as i32)).wrapping_neg();
        },
    }
    mutex_unlock((((&raw mut (*(radio)).lock)) as *mut mutex));
    return retval;
}

// source line 1662
unsafe extern "C" fn rtc6226_vidioc_dqbuf(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut buffer: *mut v4l2_buffer) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut buf_type: u32 = 0 as u32;
    let mut buf_fifo: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut data_fifo: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: i32 = 0 as i32;
    let mut retval: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __tmpl: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __tmpl__2: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __tmpl__3: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __flags: u64 = 0 as u64;
    let mut __ret__4: u32 = 0 as u32;
    let mut __tmp: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
    let mut __buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __n: u64 = 0 as u64;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                radio = ((video_get_drvdata(video_devdata(file))) as *mut rtc6226_device);
                buf_type = ((((1 as i32)).wrapping_neg()) as u32);
                buf_fifo = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
                data_fifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
                buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                len = (0 as i32);
                retval = ((1 as i32)).wrapping_neg();
                if ((((radio) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device)))) || (((buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_buffer))))) {
                    { {
}
_printk(((b"\x013rtc6226: %s radio/buffer is NULL\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_dqbuf\0".as_ptr()) as *const u8)) };
                    return ((6 as i32)).wrapping_neg();
                }
                buf_type = (*(buffer)).index;
                buf = ((((*(buffer)).m).userptr) as *mut u8);
                len = (((*(buffer)).length) as i32);
                (0 as i32);
                if ((((buf_type) < ((((13 as i32)) as u32)))) && (((buf_type) >= ((0 as u32))))) {
                    data_fifo = (((((((&raw mut (*(radio)).data_buf)) as *mut kfifo)).wrapping_offset((buf_type) as isize))) as *mut kfifo);
                    if ((buf_type) == ((((1 as i32)) as u32))) {
                        if (({ let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(({ let mut __tmpl: *mut kfifo = data_fifo;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) != 0)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __tmpl__2: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
let mut __tmpl__3: *mut kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kfifo);
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __tmpl__2: *mut kfifo = data_fifo;
((((*(__tmpl__2)).kfifo).r#in).wrapping_sub(((*(__tmpl__2)).kfifo).out)) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ({ let mut __tmpl__3: *mut kfifo = data_fifo;
((((*(__tmpl__3)).kfifo).r#in).wrapping_sub(((*(__tmpl__3)).kfifo).out)) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(radio)).event_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret }) < ((0 as i32))) {
                            return ((4 as i32)).wrapping_neg();
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s invalid buffer type\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_dqbuf\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((len) <= ((256 as i32))) {
                    (*(buffer)).bytesused = __kfifo_uint_must_check_helper({ let mut __flags: u64 = 0 as u64;
let mut __ret__4: u32 = 0 as u32;
{
    {
        (1 as i32);
        __flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((buf_type) as isize))) as *mut spinlock)));
    }
    {
    }
    {
    }
}
__ret__4 = __kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo = data_fifo;
let mut __buf: *mut core::ffi::c_void = (((((((((&raw mut (buf_fifo))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void);
let mut __n: u64 = ((len) as u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) });
spin_unlock_irqrestore((((((((&raw mut (*(radio)).buf_lock)) as *mut spinlock)).wrapping_offset((buf_type) as isize))) as *mut spinlock), __flags);
__ret__4 });
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s kfifo_out_locked can not use len more than 128\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_dqbuf\0".as_ptr()) as *const u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                retval = ((copy_to_user(((buf) as *mut core::ffi::c_void), (((((((((&raw mut (buf_fifo))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((*(buffer)).bytesused) as u64))) as i32);
                if ((retval) > ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s Failed to copy %d bytes data\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_dqbuf\0".as_ptr()) as *const u8), retval) };
                    return ((11 as i32)).wrapping_neg();
                }
                return retval;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1712
unsafe extern "C" fn check_mode(mut radio: *mut rtc6226_device) -> bool {
    let mut retval: bool = ((1 as i32)) != 0;
    if (((((*(radio)).mode) == ((0 as u32)))) || ((((*(radio)).mode) == ((((1 as i32)) as u32))))) {
        retval = ((0 as i32)) != 0;
    }
    return retval;
}

// source line 1724
unsafe extern "C" fn rtc6226_disable(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_done: {
        retval = (0 as i32);
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16384 as i32)))) as u16))); *__lp = __nv; __nv };
        retval = rtc6226_set_register(radio, (4 as i32));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s fail to disable RDS/SCT interrupt\n\0".as_ptr()) as *const u8), ((b"rtc6226_disable\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        retval = rtc6226_power_down(radio);
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: %s fail to turn off fmradio\n\0".as_ptr()) as *const u8), ((b"rtc6226_disable\0".as_ptr()) as *const u8)) };
            break '__lbl_done;
        }
        if (((((*(radio)).mode) == ((((4 as i32)) as u32)))) || ((((*(radio)).mode) == ((((1 as i32)) as u32))))) {
            (0 as i32);
            rtc6226_q_event(radio, (((18 as i32)) as u32));
            (*(radio)).mode = (0 as u32);
        }
    } // label: done
    return retval;
    0 as i32
}

// source line 1755
unsafe extern "C" fn rtc6226_enable(mut radio: *mut rtc6226_device) -> i32 {
    let mut retval: i32 = 0 as i32;
    '__lbl_done: {
        retval = (0 as i32);
        rtc6226_get_register(radio, (6 as i32));
        retval = rtc6226_power_up(radio);
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((16384 as i32)))) == ((0 as i32))) {
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
            { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
            retval = rtc6226_set_register(radio, (4 as i32));
            if ((retval) < ((0 as i32))) {
                { {
}
_printk(((b"\x013rtc6226: %s set register fail\n\0".as_ptr()) as *const u8), ((b"rtc6226_enable\0".as_ptr()) as *const u8)) };
                break '__lbl_done;
            } else {
                rtc6226_q_event(radio, (0 as u32));
                (*(radio)).mode = (((1 as i32)) as u32);
            }
        } else {
            rtc6226_q_event(radio, (0 as u32));
            (*(radio)).mode = (((1 as i32)) as u32);
        }
    } // label: done
    return retval;
    0 as i32
}

// source line 1784
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_is_valid_srch_mode(mut srch_mode: i32) -> bool {
    if ((((srch_mode) >= ((0 as i32)))) && (((srch_mode) <= ((2 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 1796
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rtc6226_vidioc_s_ctrl(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut ctrl: *mut v4l2_control) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut retval: i32 = 0 as i32;
    '__lbl_end: {
        radio = ((video_drvdata(file)) as *mut rtc6226_device);
        retval = (0 as i32);
        (0 as i32);
        match (((*(ctrl)).id) as i128) {
            134217732 => '__kf_sw_1: {
                if (((*(ctrl)).value) == ((1 as i32))) {
                    if check_mode(radio) {
                        { {
}
_printk(((b"\x013rtc6226: %s:fm is not in proper state\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_ctrl\0".as_ptr()) as *const u8)) };
                        retval = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    (*(radio)).mode = (((5 as i32)) as u32);
                    retval = rtc6226_enable(radio);
                    if ((retval) < ((0 as i32))) {
                        { {
}
_printk(((b"\x013rtc6226: %s Error while enabling RECV FM %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_ctrl\0".as_ptr()) as *const u8), retval) };
                        (*(radio)).mode = (0 as u32);
                        break '__lbl_end;
                    }
                } else {
                    if (((*(ctrl)).value) == ((0 as i32))) {
                        (*(radio)).mode = (((4 as i32)) as u32);
                        retval = rtc6226_disable(radio);
                        if ((retval) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013rtc6226: Err on disable recv FM %d\n\0".as_ptr()) as *const u8), retval) };
                            (*(radio)).mode = (((1 as i32)) as u32);
                            break '__lbl_end;
                        }
                    }
                }
                break '__kf_sw_1;
            },
            134217769 | 134217771 | 134217735 => '__kf_sw_1: {
                retval = (0 as i32);
                break '__kf_sw_1;
            },
            134217740 => '__kf_sw_1: {
                if (((*(ctrl)).value) == ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u16))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                retval = rtc6226_set_register(radio, (2 as i32));
                break '__kf_sw_1;
            },
            134217741 => '__kf_sw_1: {
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
                retval = rtc6226_set_register(radio, (4 as i32));
                break '__kf_sw_1;
            },
            134217731 => '__kf_sw_1: {
                rtc6226_search(radio, ((*(ctrl)).value) != 0);
                break '__kf_sw_1;
            },
            134217745 => '__kf_sw_1: {
                if ((*(ctrl)).value) != 0 {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
                    retval = rtc6226_set_register(radio, (4 as i32));
                } else {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
                    retval = rtc6226_set_register(radio, (4 as i32));
                }
                break '__kf_sw_1;
            },
            134217746 | 134217755 | 134217739 | 134217789 | 134217775 => '__kf_sw_1: {
                retval = (0 as i32);
                break '__kf_sw_1;
            },
            134217736 => '__kf_sw_1: {
                retval = rtc6226_set_rssi_threshold(radio, (((*(ctrl)).value) as u16));
                if ((retval) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013rtc6226: %s fail to set rssi threshold\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_ctrl\0".as_ptr()) as *const u8)) };
                }
                rtc6226_get_register(radio, (5 as i32));
                (0 as i32);
                break '__kf_sw_1;
            },
            134217778 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            134217747 | 134217734 | 134217744 => '__kf_sw_1: {
                if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as i32)) & ((4096 as i32)))) == ((0 as i32))) {
                    rtc6226_rds_on(radio);
                }
                retval = (0 as i32);
                break '__kf_sw_1;
            },
            134217729 => '__kf_sw_1: {
                if rtc6226_is_valid_srch_mode((*(ctrl)).value) {
                    (*(radio)).g_search_mode = (((*(ctrl)).value) as u8);
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s:srch mode is not valid\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_ctrl\0".as_ptr()) as *const u8)) };
                    retval = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                break '__kf_sw_1;
            },
            134217748 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            134217730 => '__kf_sw_1: {
                if (((((*(ctrl)).value) >= ((0 as i32)))) && ((((*(ctrl)).value) <= ((15 as i32))))) {
                    (*(radio)).dwell_time_sec = (*(ctrl)).value;
                } else {
                    { {
}
_printk(((b"\x013rtc6226: %s:scandwell period is not valid\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_ctrl\0".as_ptr()) as *const u8)) };
                    retval = ((22 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            10025217 => '__kf_sw_1: {
                (0 as i32);
                retval = rtc6226_power_up(radio);
                (*(ctrl)).value = (0 as i32);
                break '__kf_sw_1;
            },
            10025218 => '__kf_sw_1: {
                (0 as i32);
                retval = rtc6226_power_down(radio);
                (*(ctrl)).value = (0 as i32);
                break '__kf_sw_1;
            },
            10025219 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            10025224 | 9963781 => '__kf_sw_1: {
                (0 as i32);
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((15 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((if (((*(ctrl)).value) > ((15 as i32))) { (8 as i32) } else { (*(ctrl)).value })) as u16))); *__lp = __nv; __nv };
                (0 as i32);
                retval = rtc6226_set_register(radio, (2 as i32));
                break '__kf_sw_1;
            },
            10025221 | 9963785 => '__kf_sw_1: {
                if (((*(ctrl)).value) == ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((16384 as i32)))) as u16))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((16384 as i32)) as u16))); *__lp = __nv; __nv };
                }
                retval = rtc6226_set_register(radio, (2 as i32));
                break '__kf_sw_1;
            },
            134217758 => '__kf_sw_1: {
                (0 as i32);
                if (((*(ctrl)).value) == ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((32768 as i32)) as u16))); *__lp = __nv; __nv };
                }
                retval = rtc6226_set_register(radio, (2 as i32));
                break '__kf_sw_1;
            },
            10025222 => '__kf_sw_1: {
                (0 as i32);
                if (((*(ctrl)).value) == ((1 as i32))) {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u16))); *__lp = __nv; __nv };
                } else {
                    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
                }
                retval = rtc6226_set_register(radio, (2 as i32));
                break '__kf_sw_1;
            },
            10025223 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            10025225 => '__kf_sw_1: {
                (0 as i32);
                match (((*(ctrl)).value) as i128) {
                    0 => '__kf_sw_2: {
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize)) = (((10800 as i32)) as u16);
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize)) = (((8750 as i32)) as u16);
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize)) = (((10800 as i32)) as u16);
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize)) = (((7600 as i32)) as u16);
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize)) = (((9100 as i32)) as u16);
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize)) = (((7600 as i32)) as u16);
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize)) = (((7600 as i32)) as u16);
                        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize)) = (((6400 as i32)) as u16);
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        retval = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_2;
                    },
                }
                (0 as i32);
                (*(radio)).band = (*(ctrl)).value;
                retval = rtc6226_set_register(radio, (20 as i32));
                retval = rtc6226_set_register(radio, (21 as i32));
                break '__kf_sw_1;
            },
            134217742 | 10025226 => '__kf_sw_1: {
                (0 as i32);
                (*(radio)).space = (*(ctrl)).value;
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((19 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((7936 as i32)))) as u16))); *__lp = __nv; __nv };
                match (((*(ctrl)).value) as i128) {
                    0 => '__kf_sw_3: {
                        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((19 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((5120 as i32)) as u16))); *__lp = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    1 => '__kf_sw_3: {
                        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((19 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((2560 as i32)) as u16))); *__lp = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    2 => '__kf_sw_3: {
                        { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((19 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((1280 as i32)) as u16))); *__lp = __nv; __nv };
                        break '__kf_sw_3;
                    },
                    _ => '__kf_sw_3: {
                        retval = ((22 as i32)).wrapping_neg();
                        break '__kf_sw_3;
                    },
                }
                (*(radio)).space = (*(ctrl)).value;
                (0 as i32);
                retval = rtc6226_set_register(radio, (19 as i32));
                break '__kf_sw_1;
            },
            10025227 => '__kf_sw_1: {
                (0 as i32);
                break '__kf_sw_1;
            },
            134217743 => '__kf_sw_1: {
                (0 as i32);
                rtc6226_reset_rds_data(radio);
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((32768 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(ctrl)).value) << (((15 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((*(ctrl)).value) << (((12 as i32)) as u32))) as u16))); *__lp = __nv; __nv };
                (0 as i32);
                retval = rtc6226_set_register(radio, (4 as i32));
                break '__kf_sw_1;
            },
            10025229 => '__kf_sw_1: {
                rtc6226_search(radio, ((*(ctrl)).value) != 0);
                break '__kf_sw_1;
            },
            10025230 => '__kf_sw_1: {
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((3840 as i32)))) as u16))); *__lp = __nv; __nv };
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((5 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((*(ctrl)).value) as u16))); *__lp = __nv; __nv };
                retval = rtc6226_set_register(radio, (5 as i32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (0 as i32);
                retval = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: end
    (0 as i32);
    return retval;
    0 as i32
}

// source line 2072
unsafe extern "C" fn rtc6226_vidioc_g_audio(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut audio: *mut v4l2_audio) -> i32 {
    (*(audio)).index = (0 as u32);
    sized_strscpy((((&raw mut (*(audio)).name)) as *mut u8), ((b"Radio\0".as_ptr()) as *const u8), (32 as u64));
    (*(audio)).capability = (((1 as i32)) as u32);
    (*(audio)).mode = (0 as u32);
    return (0 as i32);
}

// source line 2088
unsafe extern "C" fn rtc6226_vidioc_g_tuner(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut tuner: *mut v4l2_tuner) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut retval: i32 = 0 as i32;
    '__lbl_done: {
        radio = ((video_drvdata(file)) as *mut rtc6226_device);
        retval = (0 as i32);
        (0 as i32);
        if (((*(tuner)).index) != ((0 as u32))) {
            retval = ((22 as i32)).wrapping_neg();
            break '__lbl_done;
        }
        retval = rtc6226_get_register(radio, (11 as i32));
        if ((retval) < ((0 as i32))) {
            break '__lbl_done;
        }
        sized_strscpy((((&raw mut (*(tuner)).name)) as *mut u8), ((b"FM\0".as_ptr()) as *const u8), (32 as u64));
        (*(tuner)).r#type = (((1 as i32)) as u32);
        (*(tuner)).capability = (((401 as i32)) as u32);
        (*(tuner)).rangehigh = (((((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize))) as i32)) & ((32767 as i32)))).wrapping_mul((10 as i32)))).wrapping_mul((16 as i32)))) as u32);
        (*(tuner)).rangelow = (((((((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize))) as i32)) & ((32767 as i32)))).wrapping_mul((10 as i32)))).wrapping_mul((16 as i32)))) as u32);
        (0 as i32);
        if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((10 as i32)) as isize))) as i32)) & ((1024 as i32)))) == ((0 as i32))) {
            (*(tuner)).rxsubchans = (((1 as i32)) as u32);
        } else {
            (*(tuner)).rxsubchans = (((3 as i32)) as u32);
        }
        { let __lp = ((&raw mut (*(tuner)).rxsubchans)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        if (((((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as i32)) & ((8192 as i32)))) == ((0 as i32))) {
            (*(tuner)).audmode = (((1 as i32)) as u32);
            rtc6226_q_event(radio, (((10 as i32)) as u32));
        } else {
            (*(tuner)).audmode = (0 as u32);
            rtc6226_q_event(radio, (((11 as i32)) as u32));
        }
        (*(tuner)).signal = (((((*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((11 as i32)) as isize))) as i32)) & ((255 as i32)));
    } // label: done
    (0 as i32);
    return retval;
    0 as i32
}

// source line 2151
unsafe extern "C" fn rtc6226_vidioc_s_tuner(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut tuner: *const v4l2_tuner) -> i32 {
    let mut radio: *mut rtc6226_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rtc6226_device);
    let mut retval: i32 = 0 as i32;
    let mut bottom_freq: u16 = 0 as u16;
    let mut top_freq: u16 = 0 as u16;
    '__lbl_done: {
        radio = ((video_drvdata(file)) as *mut rtc6226_device);
        retval = (0 as i32);
        (0 as i32);
        if (((*(tuner)).index) != ((0 as u32))) {
            (0 as i32);
            break '__lbl_done;
        }
        match (((*(tuner)).audmode) as i128) {
            0 => '__kf_sw_1: {
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old | ((((8192 as i32)) as u16))); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((2 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((8192 as i32)))) as u16))); *__lp = __nv; __nv };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                (0 as i32);
            },
        }
        retval = rtc6226_set_register(radio, (2 as i32));
        top_freq = (({ let __a: u32 = { let __a: u32 = (*(tuner)).rangehigh; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        bottom_freq = (({ let __a: u32 = { let __a: u32 = (*(tuner)).rangelow; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }; let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        (0 as i32);
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((20 as i32)) as isize)) = top_freq;
        (*((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((21 as i32)) as isize)) = bottom_freq;
        retval = rtc6226_set_register(radio, (20 as i32));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, error %d setting higher limit freq\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_tuner\0".as_ptr()) as *const u8), retval) };
        } else {
            ((*(radio)).recv_conf).band_high_limit = top_freq;
        }
        retval = rtc6226_set_register(radio, (21 as i32));
        if ((retval) < ((0 as i32))) {
            { {
}
_printk(((b"\x013rtc6226: In %s, error %d setting lower limit freq\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_tuner\0".as_ptr()) as *const u8), retval) };
        } else {
            ((*(radio)).recv_conf).band_low_limit = bottom_freq;
        }
    } // label: done
    (0 as i32);
    return retval;
    0 as i32
}

// source line 2212
unsafe extern "C" fn rtc6226_vidioc_g_frequency(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut freq: *mut v4l2_frequency) -> i32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    let mut frq: u32 = 0 as u32;
    (0 as i32);
    (*(freq)).r#type = (((1 as i32)) as u32);
    retval = rtc6226_get_freq(radio, (((&raw mut (frq))) as *mut u32));
    (*(freq)).frequency = ((frq).wrapping_mul((((16 as i32)) as u32)));
    (*(radio)).tuned_freq_khz = ((((frq).wrapping_mul((((10 as i32)) as u32)))) as i32);
    (0 as i32);
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226:  %s get frequency failed with %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_g_frequency\0".as_ptr()) as *const u8), retval) };
    }
    return retval;
}

// source line 2237
unsafe extern "C" fn rtc6226_vidioc_s_frequency(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut freq: *const v4l2_frequency) -> i32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    let mut f: u32 = (0 as u32);
    (0 as i32);
    if core::hint::unlikely(((freq) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const v4l2_frequency)))) {
        { {
}
_printk(((b"\x013rtc6226: %s:freq is null\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_frequency\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(freq)).r#type) != ((((1 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    f = { let __a: u32 = (*(freq)).frequency; let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(radio)).seek_tune_status = (((1 as i32)) as u8);
    retval = rtc6226_set_freq(radio, f);
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: %s set frequency failed with %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_frequency\0".as_ptr()) as *const u8), retval) };
    } else {
        (*(radio)).tuned_freq_khz = ((f) as i32);
    }
    return retval;
}

// source line 2267
unsafe extern "C" fn rtc6226_vidioc_s_hw_freq_seek(mut file: *mut file, mut r#priv: *mut core::ffi::c_void, mut seek: *const v4l2_hw_freq_seek) -> i32 {
    let mut radio: *mut rtc6226_device = ((video_drvdata(file)) as *mut rtc6226_device);
    let mut retval: i32 = (0 as i32);
    (0 as i32);
    if ((((*(file)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    (*(radio)).is_search_cancelled = ((0 as i32)) != 0;
    { let __lp = ((((((&raw mut (*(radio)).registers)) as *mut u16)).wrapping_offset(((4 as i32)) as isize))) as *mut u16; let __old = *__lp; let __nv = (__old & ((((!((4096 as i32)))) as u16))); *__lp = __nv; __nv };
    retval = rtc6226_set_register(radio, (4 as i32));
    if ((retval) < ((0 as i32))) {
        { {
}
_printk(((b"\x013rtc6226: %s fail to disable RDS\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_hw_freq_seek\0".as_ptr()) as *const u8)) };
        return retval;
    }
    if (((((*(radio)).g_search_mode) as i32)) == ((0 as i32))) {
        (0 as i32);
        (*(radio)).seek_tune_status = (((2 as i32)) as u8);
        retval = rtc6226_set_seek(radio, (*(seek)).seek_upward, (((1 as i32)) as u32));
    } else {
        if (((((((*(radio)).g_search_mode) as i32)) == ((1 as i32)))) || ((((((*(radio)).g_search_mode) as i32)) == ((2 as i32))))) {
            if (((((*(radio)).g_search_mode) as i32)) == ((2 as i32))) {
                (0 as i32);
                memset((((((&raw mut (*(radio)).srch_list)) as *mut rtc6226_srch_list_compl)) as *mut core::ffi::c_void), (0 as i32), (41u64));
            } else {
                (0 as i32);
            }
            rtc6226_search(radio, ((1 as i32)) != 0);
        } else {
            retval = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013rtc6226: In %s, invalid search mode %d\n\0".as_ptr()) as *const u8), ((b"rtc6226_vidioc_s_hw_freq_seek\0".as_ptr()) as *const u8), (((*(radio)).g_search_mode) as i32)) };
        }
    }
    (0 as i32);
    return retval;
}

// source line 2358
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn rtc6226_init() -> i32 {
    (0 as i32);
    return rtc6226_i2c_init();
}

// source line 2367
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn rtc6226_exit() {
    i2c_del_driver((((&raw mut (rtc6226_i2c_driver))) as *mut i2c_driver));
}

