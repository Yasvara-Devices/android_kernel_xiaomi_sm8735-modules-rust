// ===========================================================================
// LAYER 1: Module Core Logic — nt36xxx_ext_proc
// Source: qcom/opensource/touch-drivers/nt36532/nt36xxx_ext_proc.c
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
    pub static mut xdata_tmp: [u8; 8192] = unsafe { { let mut __init: [u8; 8192] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    pub static mut xdata: [i32; 4096] = unsafe { { let mut __init: [i32; 4096] = core::mem::zeroed();
__init[0] = (0 as i32);
__init } };
    pub static mut NVT_proc_fw_version_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_baseline_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_raw_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_diff_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut NVT_proc_eventbuf_debug_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_op_mode_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_idle_wake_th_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_raw_data_type_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_gesture_switch_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_sw_reset_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_fh_enable_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_scan_freq_no_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_scan_freq_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_report_rate_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_calibration_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_int_state_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_single_step_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_game_mode_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_charger_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_gesture_dbclk_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_flg_buf_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_ic_log_level_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_filter_level_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_spi_speed_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_report_coordinate_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_idle_baseline_update_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_click_gesture_enable_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    pub static mut XM_HTC_proc_idle_high_base_en_entry: *mut proc_dir_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    #[unsafe(no_mangle)]
    pub static nvt_fw_version_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(c_start);
__init.next = Some(c_next);
__init.stop = Some(c_stop);
__init.show = Some(c_fw_version_show);
__init } };
    #[unsafe(no_mangle)]
    pub static nvt_seq_ops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(c_start);
__init.next = Some(c_next);
__init.stop = Some(c_stop);
__init.show = Some(c_show);
__init } };
    pub static nvt_fw_version_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_fw_version_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_baseline_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_baseline_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_raw_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_raw_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_diff_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(nvt_diff_open);
__init.proc_read = Some(seq_read);
__init.proc_lseek = Some(seq_lseek);
__init.proc_release = Some(seq_release);
__init } };
    pub static nvt_eventbuf_debug_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(nvt_eventbuf_debug_read);
__init } };
    pub static xm_htc_op_mode_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_op_mode_proc_read);
__init.proc_write = Some(xm_htc_op_mode_proc_write);
__init } };
    pub static xm_htc_idle_wake_th_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_idle_wake_th_proc_read);
__init.proc_write = Some(xm_htc_idle_wake_th_proc_write);
__init } };
    pub static xm_htc_raw_data_type_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_raw_data_type_proc_read);
__init.proc_write = Some(xm_htc_raw_data_type_proc_write);
__init } };
    pub static xm_htc_gesture_switch_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_gesture_switch_proc_read);
__init.proc_write = Some(xm_htc_gesture_switch_proc_write);
__init } };
    pub static xm_htc_sw_reset_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_sw_reset_proc_read);
__init.proc_write = Some(xm_htc_sw_reset_proc_write);
__init } };
    pub static xm_htc_fh_enable_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_fh_enable_proc_read);
__init.proc_write = Some(xm_htc_fh_enable_proc_write);
__init } };
    pub static xm_htc_scan_freq_no_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_scan_freq_no_proc_read);
__init.proc_write = Some(xm_htc_scan_freq_no_proc_write);
__init } };
    pub static xm_htc_scan_freq_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_scan_freq_proc_read);
__init } };
    pub static xm_htc_report_rate_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_report_rate_proc_read);
__init.proc_write = Some(xm_htc_report_rate_proc_write);
__init } };
    pub static xm_htc_calibration_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_calibration_proc_read);
__init.proc_write = Some(xm_htc_calibration_proc_write);
__init } };
    pub static xm_htc_int_state_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_int_state_proc_read);
__init.proc_write = Some(xm_htc_int_state_proc_write);
__init } };
    pub static xm_htc_single_step_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_single_step_proc_read);
__init.proc_write = Some(xm_htc_single_step_proc_write);
__init } };
    pub static xm_htc_game_mode_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_game_mode_proc_read);
__init.proc_write = Some(xm_htc_game_mode_proc_write);
__init } };
    pub static xm_htc_charger_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_charger_proc_read);
__init.proc_write = Some(xm_htc_charger_proc_write);
__init } };
    pub static xm_htc_gesture_dbclk_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_gesture_dbclk_proc_read);
__init.proc_write = Some(xm_htc_gesture_dbclk_proc_write);
__init } };
    pub static xm_htc_flg_buf_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_flg_buf_proc_read);
__init.proc_write = Some(xm_htc_flg_buf_proc_write);
__init } };
    pub static xm_htc_ic_log_level_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_ic_log_level_proc_read);
__init.proc_write = Some(xm_htc_ic_log_level_proc_write);
__init } };
    pub static xm_htc_filter_level_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_filter_level_proc_read);
__init.proc_write = Some(xm_htc_filter_level_proc_write);
__init } };
    pub static xm_htc_spi_speed_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_spi_speed_proc_read);
__init.proc_write = Some(xm_htc_spi_speed_proc_write);
__init } };
    pub static xm_htc_report_coordinate_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_report_coordinate_proc_read);
__init.proc_write = Some(xm_htc_report_coordinate_proc_write);
__init } };
    pub static xm_htc_idle_baseline_update_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_idle_baseline_update_proc_read);
__init.proc_write = Some(xm_htc_idle_baseline_update_proc_write);
__init } };
    pub static xm_htc_click_gesture_enable_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_click_gesture_enable_proc_read);
__init.proc_write = Some(xm_htc_click_gesture_enable_proc_write);
__init } };
    pub static xm_htc_idle_high_base_en_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(xm_htc_idle_high_base_en_proc_read);
__init.proc_write = Some(xm_htc_idle_high_base_en_proc_write);
__init } };
}
use __globals::xdata_tmp;
use __globals::xdata;
use __globals::NVT_proc_fw_version_entry;
use __globals::NVT_proc_baseline_entry;
use __globals::NVT_proc_raw_entry;
use __globals::NVT_proc_diff_entry;
use __globals::NVT_proc_eventbuf_debug_entry;
use __globals::XM_HTC_proc_op_mode_entry;
use __globals::XM_HTC_proc_idle_wake_th_entry;
use __globals::XM_HTC_proc_raw_data_type_entry;
use __globals::XM_HTC_proc_gesture_switch_entry;
use __globals::XM_HTC_proc_sw_reset_entry;
use __globals::XM_HTC_proc_fh_enable_entry;
use __globals::XM_HTC_proc_scan_freq_no_entry;
use __globals::XM_HTC_proc_scan_freq_entry;
use __globals::XM_HTC_proc_report_rate_entry;
use __globals::XM_HTC_proc_calibration_entry;
use __globals::XM_HTC_proc_int_state_entry;
use __globals::XM_HTC_proc_single_step_entry;
use __globals::XM_HTC_proc_game_mode_entry;
use __globals::XM_HTC_proc_charger_entry;
use __globals::XM_HTC_proc_gesture_dbclk_entry;
use __globals::XM_HTC_proc_flg_buf_entry;
use __globals::XM_HTC_proc_ic_log_level_entry;
use __globals::XM_HTC_proc_filter_level_entry;
use __globals::XM_HTC_proc_spi_speed_entry;
use __globals::XM_HTC_proc_report_coordinate_entry;
use __globals::XM_HTC_proc_idle_baseline_update_entry;
use __globals::XM_HTC_proc_click_gesture_enable_entry;
use __globals::XM_HTC_proc_idle_high_base_en_entry;
pub use __globals::nvt_fw_version_seq_ops;
pub use __globals::nvt_seq_ops;
use __globals::nvt_fw_version_fops;
use __globals::nvt_baseline_fops;
use __globals::nvt_raw_fops;
use __globals::nvt_diff_fops;
use __globals::nvt_eventbuf_debug_fops;
use __globals::xm_htc_op_mode_fops;
use __globals::xm_htc_idle_wake_th_fops;
use __globals::xm_htc_raw_data_type_fops;
use __globals::xm_htc_gesture_switch_fops;
use __globals::xm_htc_sw_reset_fops;
use __globals::xm_htc_fh_enable_fops;
use __globals::xm_htc_scan_freq_no_fops;
use __globals::xm_htc_scan_freq_fops;
use __globals::xm_htc_report_rate_fops;
use __globals::xm_htc_calibration_fops;
use __globals::xm_htc_int_state_fops;
use __globals::xm_htc_single_step_fops;
use __globals::xm_htc_game_mode_fops;
use __globals::xm_htc_charger_fops;
use __globals::xm_htc_gesture_dbclk_fops;
use __globals::xm_htc_flg_buf_fops;
use __globals::xm_htc_ic_log_level_fops;
use __globals::xm_htc_filter_level_fops;
use __globals::xm_htc_spi_speed_fops;
use __globals::xm_htc_report_coordinate_fops;
use __globals::xm_htc_idle_baseline_update_fops;
use __globals::xm_htc_click_gesture_enable_fops;
use __globals::xm_htc_idle_high_base_en_fops;

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_change_mode(mut mode: u8) {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = mode;
    CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    if ((((mode) as i32)) == ((0 as i32))) {
        usleep_range((((20000 as i32)) as u64), (((20000 as i32)) as u64));
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((187 as i32)) as u8);
        CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
        usleep_range((((20000 as i32)) as u64), (((20000 as i32)) as u64));
    }
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_fw_pipe() -> u8 {
    let mut buf: [u8; 8] = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((81 as i32)) as u32))));
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((81 as i32)) as u8);
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (0 as u8);
    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
    return (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) & ((1 as i32)))) as u8);
}

// source line 175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_mdata(mut xdata_addr: u32, mut xdata_btn_addr: u32) {
    let mut transfer_len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut buf: [u8; 258] = { let mut __init: [u8; 258] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut head_addr: u32 = (0 as u32);
    let mut dummy_len: i32 = (0 as i32);
    let mut data_len: i32 = (0 as i32);
    let mut residual_len: i32 = (0 as i32);
    transfer_len = (256 as i32);
    head_addr = ((xdata_addr).wrapping_sub({ let __a: u32 = xdata_addr; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    dummy_len = ((((xdata_addr).wrapping_sub(head_addr))) as i32);
    data_len = (((((((*(ts)).x_num) as i32)).wrapping_mul((((*(ts)).y_num) as i32)))).wrapping_mul((2 as i32)));
    residual_len = (({ let __a: u32 = ((((head_addr).wrapping_add(((dummy_len) as u32)))).wrapping_add(((data_len) as u32))); let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = ((dummy_len).wrapping_add(data_len)); let __b: i32 = (256 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            nvt_set_page(((head_addr).wrapping_add((((((256 as i32)).wrapping_mul(i))) as u32))));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ({ let __a: i32 = (256 as i32); let __b: i32 = transfer_len; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((transfer_len).wrapping_mul(j))) as u8);
                    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), ((((transfer_len).wrapping_add((1 as i32)))) as u16));
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < (transfer_len))) { break '__kf_loop_3; }
                            (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset(((((((((256 as i32)).wrapping_mul(i))).wrapping_add(((transfer_len).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                        }
                    }
                }
            }
        }
    }
    if ((residual_len) != ((0 as i32))) {
        nvt_set_page(((((xdata_addr).wrapping_add(((data_len) as u32)))).wrapping_sub(((residual_len) as u32))));
        {
            j = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((({ let __a: i32 = residual_len; let __b: i32 = transfer_len; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))))) { break '__kf_loop_4; }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((transfer_len).wrapping_mul(j))) as u8);
                CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), ((((transfer_len).wrapping_add((1 as i32)))) as u16));
                {
                    k = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < (transfer_len))) { break '__kf_loop_5; }
                        (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((((((dummy_len).wrapping_add(data_len))).wrapping_sub(residual_len))).wrapping_add(((transfer_len).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                    }
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = data_len; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_6; }
            (*((((&raw mut (xdata))) as *mut i32)).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize))) as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))).wrapping_add((1 as i32)))) as isize))) as i32)))))) as i16)) as i32);
        }
    }
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_mdata(mut buf: *mut i32, mut m_x_num: *mut u8, mut m_y_num: *mut u8) {
    (*(m_x_num)) = (*(ts)).x_num;
    (*(m_y_num)) = (*(ts)).y_num;
    memcpy(((buf) as *mut core::ffi::c_void), (((((&raw mut (xdata))) as *mut i32)) as *const core::ffi::c_void), (((((((((*(ts)).x_num) as i32)).wrapping_mul((((*(ts)).y_num) as i32)))) as u64)).wrapping_mul((4u64))));
}

// source line 290
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_read_get_num_mdata(mut xdata_addr: u32, mut buffer: *mut i32, mut num: u32) {
    let mut transfer_len: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut k: i32 = (0 as i32);
    let mut buf: [u8; 258] = { let mut __init: [u8; 258] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut head_addr: u32 = (0 as u32);
    let mut dummy_len: i32 = (0 as i32);
    let mut data_len: i32 = (0 as i32);
    let mut residual_len: i32 = (0 as i32);
    transfer_len = (256 as i32);
    head_addr = ((xdata_addr).wrapping_sub({ let __a: u32 = xdata_addr; let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    dummy_len = ((((xdata_addr).wrapping_sub(head_addr))) as i32);
    data_len = ((((num).wrapping_mul((((2 as i32)) as u32)))) as i32);
    residual_len = (({ let __a: u32 = ((((head_addr).wrapping_add(((dummy_len) as u32)))).wrapping_add(((data_len) as u32))); let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = ((dummy_len).wrapping_add(data_len)); let __b: i32 = (256 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_1; }
            nvt_set_page(((head_addr).wrapping_add((((((256 as i32)).wrapping_mul(i))) as u32))));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ({ let __a: i32 = (256 as i32); let __b: i32 = transfer_len; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_2; }
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((transfer_len).wrapping_mul(j))) as u8);
                    CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), ((((transfer_len).wrapping_add((1 as i32)))) as u16));
                    {
                        k = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < (transfer_len))) { break '__kf_loop_3; }
                            (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset(((((((((256 as i32)).wrapping_mul(i))).wrapping_add(((transfer_len).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                        }
                    }
                }
            }
        }
    }
    if ((residual_len) != ((0 as i32))) {
        nvt_set_page(((((xdata_addr).wrapping_add(((data_len) as u32)))).wrapping_sub(((residual_len) as u32))));
        {
            j = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((({ let __a: i32 = residual_len; let __b: i32 = transfer_len; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))))) { break '__kf_loop_4; }
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = ((((transfer_len).wrapping_mul(j))) as u8);
                CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), ((((transfer_len).wrapping_add((1 as i32)))) as u16));
                {
                    k = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                        if !(((k) < (transfer_len))) { break '__kf_loop_5; }
                        (*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((((((dummy_len).wrapping_add(data_len))).wrapping_sub(residual_len))).wrapping_add(((transfer_len).wrapping_mul(j))))).wrapping_add(k))) as isize)) = (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((((k).wrapping_add((1 as i32)))) as isize));
                    }
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ({ let __a: i32 = data_len; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) { break '__kf_loop_6; }
            (*(buffer).wrapping_offset((i) as isize)) = (((((((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))) as isize))) as i32)).wrapping_add((((256 as i32)).wrapping_mul((((*((((&raw mut (xdata_tmp))) as *mut u8)).wrapping_offset((((((dummy_len).wrapping_add(((i).wrapping_mul((2 as i32)))))).wrapping_add((1 as i32)))) as isize))) as i32)))))) as i16)) as i32);
        }
    }
    nvt_set_page((*((*(ts)).mmap)).EVENT_BUF_ADDR);
}

// source line 374
unsafe extern "C" fn c_fw_version_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    seq_printf(m, ((b"fw_ver=%d, x_num=%d, y_num=%d, button_num=%d\n\0".as_ptr()) as *const u8), (((*(ts)).fw_ver) as i32), (((*(ts)).x_num) as i32), (((*(ts)).y_num) as i32), (((*(ts)).max_button_num) as i32));
    return (0 as i32);
}

// source line 389
unsafe extern "C" fn c_show(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(ts)).y_num) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*(ts)).x_num) as i32)))) { break '__kf_loop_2; }
                    seq_printf(m, ((b"%6d,\0".as_ptr()) as *const u8), (*((((&raw mut (xdata))) as *mut i32)).wrapping_offset((((((i).wrapping_mul((((*(ts)).x_num) as i32)))).wrapping_add(j))) as isize)));
                }
            }
            seq_puts(m, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
    seq_printf(m, ((b"\n\n\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 422
unsafe extern "C" fn c_start(mut m: *mut seq_file, mut pos: *mut i64) -> *mut core::ffi::c_void {
    return (if (((*(pos))) < ((((1 as i32)) as i64))) { (((1 as i32)) as *mut core::ffi::c_void) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) });
}

// source line 436
unsafe extern "C" fn c_next(mut m: *mut seq_file, mut v: *mut core::ffi::c_void, mut pos: *mut i64) -> *mut core::ffi::c_void {
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 450
unsafe extern "C" fn c_stop(mut m: *mut seq_file, mut v: *mut core::ffi::c_void) {
    return;
}

// source line 475
unsafe extern "C" fn nvt_fw_version_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((512 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        return ((11 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    (0 as i32);
    return seq_open(file, (((&raw const (nvt_fw_version_seq_ops))) as *const seq_operations));
}

// source line 523
unsafe extern "C" fn nvt_baseline_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((1 as i32)) != 0);
        }
    }
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((512 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    nvt_read_mdata((*((*(ts)).mmap)).BASELINE_ADDR, (*((*(ts)).mmap)).BASELINE_BTN_ADDR);
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
        }
    }
    (0 as i32);
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 593
unsafe extern "C" fn nvt_raw_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((1 as i32)) != 0);
        }
    }
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((512 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).RAW_PIPE0_ADDR, (*((*(ts)).mmap)).RAW_BTN_PIPE0_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).RAW_PIPE1_ADDR, (*((*(ts)).mmap)).RAW_BTN_PIPE1_ADDR);
    }
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
        }
    }
    (0 as i32);
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 668
unsafe extern "C" fn nvt_diff_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((1 as i32)) != 0);
        }
    }
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((512 as i32)).wrapping_neg();
    }
    (0 as i32);
    if (nvt_clear_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    nvt_change_mode((((34 as i32)) as u8));
    if (nvt_check_fw_status()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (nvt_get_fw_info()) != 0 {
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            {
                {
                }
            }
            {
                core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if ((((nvt_get_fw_pipe()) as i32)) == ((0 as i32))) {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE0_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE0_ADDR);
    } else {
        nvt_read_mdata((*((*(ts)).mmap)).DIFF_PIPE1_ADDR, (*((*(ts)).mmap)).DIFF_BTN_PIPE1_ADDR);
    }
    nvt_change_mode((0 as u8));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    {
        {
            {
            }
        }
        {
            core::ptr::write_volatile(((((((&raw mut (*(ts)).mdata_reading)) as *mut bool)) as *mut bool)) as *mut bool, ((0 as i32)) != 0);
        }
    }
    (0 as i32);
    return seq_open(file, (((&raw const (nvt_seq_ops))) as *const seq_operations));
}

// source line 738
unsafe extern "C" fn nvt_eventbuf_debug_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut offp: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        if (copy_to_user(((buff) as *mut core::ffi::c_void), (((*(ts)).eventbuf_debug) as *const core::ffi::c_void), (((256 as i32)) as u64))) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy to user error\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_eventbuf_debug_read\0".as_ptr()) as *const u8), (744 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = (0 as i32);
    } // label: out
    return ((ret) as i64);
    0 as i64
}

// source line 765
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_set_extend_custom_cmd(mut sub_cmd: u8, mut value: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut i: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    let mut tm__13: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__14: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__15: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        i = (0 as i32);
        retry = (10 as i32);
        if (*(ts)).xm_htc_sw_reset {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (773 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        if (*(ts)).nvt_tool_in_use {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (778 as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        (0 as i32);
        ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: --, nvt_set_page fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (786 as i32), ret) };
            }
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (retry))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((191 as i32))) {
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((191 as i32)) as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = sub_cmd;
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = ((((((value) as i32)) & ((255 as i32)))) as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = ((((((((value) as i32)) >> (((8 as i32)) as u32))) & ((255 as i32)))) as u8);
                    ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
                    if ((ret) < ((0 as i32))) {
                        {
                            ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                            local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: --, CTP_SPI_WRITE fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (801 as i32), ret) };
                        }
                        break '__lbl_out;
                    }
                }
                usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
                ret = CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((2 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                        local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: --, CTP_SPI_READ fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (812 as i32), ret) };
                    }
                    break '__lbl_out;
                }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if core::hint::unlikely(((i) >= (retry))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__14))) as *mut timespec64));
                local_time__15 = (((((((tv__14).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__15) as i64), (((&raw mut (tm__13))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: --, send cmd failed, buf[1] = 0x%02X\n\0".as_ptr()) as *const u8), (tm__13).tm_hour, (tm__13).tm_min, (tm__13).tm_sec, { let __a: i64 = (tv__14).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_set_extend_custom_cmd\0".as_ptr()) as *const u8), (820 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            }
            ret = ((1 as i32)).wrapping_neg();
            nvt_read_fw_history_all();
            nvt_read_print_fw_flow_debug_message();
        } else {
            ret = (0 as i32);
        }
    } // label: out
    return ret;
    0 as i32
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_get_extend_custom_cmd(mut sub_cmd: u8, mut value: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut i: i32 = 0 as i32;
    let mut retry: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    let mut tm__10: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__11: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__12: u64 = 0 as u64;
    let mut tm__13: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__14: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__15: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        buf = { let mut __init: [u8; 8] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        i = (0 as i32);
        retry = (10 as i32);
        if (*(ts)).xm_htc_sw_reset {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: ts->xm_htc_sw_reset=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (840 as i32), (((*(ts)).xm_htc_sw_reset) as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        if (*(ts)).nvt_tool_in_use {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: NVT tool in use.\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (845 as i32)) };
            }
            return ((16 as i32)).wrapping_neg();
        }
        (0 as i32);
        ret = nvt_set_page((((*((*(ts)).mmap)).EVENT_BUF_ADDR) | ((((80 as i32)) as u32))));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_page fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (853 as i32), ret) };
            }
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (retry))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((191 as i32))) {
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((191 as i32)) as u8);
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = sub_cmd;
                    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u8);
                    ret = CTP_SPI_WRITE((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((4 as i32)) as u16));
                    if ((ret) < ((0 as i32))) {
                        {
                            ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                            local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                            rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: CTP_SPI_WRITE fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (865 as i32), ret) };
                        }
                        break '__lbl_out;
                    }
                }
                usleep_range((((10000 as i32)) as u64), (((11000 as i32)) as u64));
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((80 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((255 as i32)) as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (0 as u8);
                (*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
                ret = CTP_SPI_READ((*(ts)).client, (((&raw mut (buf))) as *mut u8), (((6 as i32)) as u16));
                if ((ret) < ((0 as i32))) {
                    {
                        ktime_get_real_ts64((((&raw mut (tv__11))) as *mut timespec64));
                        local_time__12 = (((((((tv__11).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                        rtc_time64_to_tm(((local_time__12) as i64), (((&raw mut (tm__10))) as *mut rtc_time));
                        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: CTP_SPI_READ fail! ret=%d\n\0".as_ptr()) as *const u8), (tm__10).tm_hour, (tm__10).tm_min, (tm__10).tm_sec, { let __a: i64 = (tv__11).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (880 as i32), ret) };
                    }
                    break '__lbl_out;
                }
                if (((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if core::hint::unlikely(((i) >= (retry))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__14))) as *mut timespec64));
                local_time__15 = (((((((tv__14).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__15) as i64), (((&raw mut (tm__13))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: send cmd failed, buf[1] = 0x%02X\n\0".as_ptr()) as *const u8), (tm__13).tm_hour, (tm__13).tm_min, (tm__13).tm_sec, { let __a: i64 = (tv__14).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_get_extend_custom_cmd\0".as_ptr()) as *const u8), (888 as i32), (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) };
            }
            ret = ((1 as i32)).wrapping_neg();
            nvt_read_fw_history_all();
            nvt_read_print_fw_flow_debug_message();
        } else {
            (0 as i32);
            (*(value)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)))) as i16);
            (0 as i32);
            ret = (0 as i32);
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_op_mode(mut op_mode: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((1 as i32)) as u8), op_mode);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_op_mode\0".as_ptr()) as *const u8), (911 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_op_mode(mut op_mode: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((1 as i32)) as u8), op_mode);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_op_mode\0".as_ptr()) as *const u8), (928 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 938
unsafe extern "C" fn xm_htc_op_mode_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut op_mode: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_op_mode((((&raw mut (op_mode))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"op_mode: %d\n\0".as_ptr()) as *const u8), ((op_mode) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_op_mode_proc_read\0".as_ptr()) as *const u8), (975 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 985
unsafe extern "C" fn xm_htc_op_mode_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut op_mode: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((((1 as i32)) as u64)))) || (((count) == ((((2 as i32)) as u64))))) {
            tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(tmp_buf).is_null())) {
                {
                    ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                    local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_op_mode_proc_write\0".as_ptr()) as *const u8), (999 as i32)) };
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
                {
                    ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                    local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_op_mode_proc_write\0".as_ptr()) as *const u8), (1004 as i32)) };
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
            if ((ret) != ((1 as i32))) {
                {
                    ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                    local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                    rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                    { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_op_mode_proc_write\0".as_ptr()) as *const u8), (1011 as i32), ret) };
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            op_mode = ((tmp) as i16);
            (0 as i32);
            if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
                ret = ((512 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            nvt_xm_htc_set_op_mode(op_mode);
            mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
            ret = ((count) as i32);
        } else {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_op_mode_proc_write\0".as_ptr()) as *const u8), (1033 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1056
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_idle_wake_th(mut idle_wake_th: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((2 as i32)) as u8), idle_wake_th);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_idle_wake_th\0".as_ptr()) as *const u8), (1065 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_idle_wake_th(mut idle_wake_th: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((2 as i32)) as u8), idle_wake_th);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_idle_wake_th\0".as_ptr()) as *const u8), (1082 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1092
unsafe extern "C" fn xm_htc_idle_wake_th_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut idle_wake_th: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_idle_wake_th((((&raw mut (idle_wake_th))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"idle_wake_th: %d\n\0".as_ptr()) as *const u8), ((idle_wake_th) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_wake_th_proc_read\0".as_ptr()) as *const u8), (1131 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1141
unsafe extern "C" fn xm_htc_idle_wake_th_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut idle_wake_th: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((6 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_wake_th_proc_write\0".as_ptr()) as *const u8), (1153 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_wake_th_proc_write\0".as_ptr()) as *const u8), (1160 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_wake_th_proc_write\0".as_ptr()) as *const u8), (1165 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_wake_th_proc_write\0".as_ptr()) as *const u8), (1172 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        idle_wake_th = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_idle_wake_th(idle_wake_th);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_raw_data_type(mut raw_data_type: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((6 as i32)) as u8), raw_data_type);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_raw_data_type\0".as_ptr()) as *const u8), (1222 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_raw_data_type(mut raw_data_type: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((6 as i32)) as u8), raw_data_type);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_raw_data_type\0".as_ptr()) as *const u8), (1239 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1249
unsafe extern "C" fn xm_htc_raw_data_type_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut raw_data_type: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_raw_data_type((((&raw mut (raw_data_type))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"raw_data_type: %d\n\0".as_ptr()) as *const u8), ((raw_data_type) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_raw_data_type_proc_read\0".as_ptr()) as *const u8), (1288 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1298
unsafe extern "C" fn xm_htc_raw_data_type_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut raw_data_type: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_raw_data_type_proc_write\0".as_ptr()) as *const u8), (1310 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_raw_data_type_proc_write\0".as_ptr()) as *const u8), (1317 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_raw_data_type_proc_write\0".as_ptr()) as *const u8), (1322 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_raw_data_type_proc_write\0".as_ptr()) as *const u8), (1329 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        raw_data_type = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_raw_data_type(raw_data_type);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_gesture_switch(mut gesture_switch: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((30 as i32)) as u8), gesture_switch);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_gesture_switch\0".as_ptr()) as *const u8), (1377 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_fod_enable(mut fod_enable: i16) -> i32 {
    let mut ret: i32 = (0 as i32);
    (0 as i32);
    ret = nvt_set_extend_custom_cmd((((26 as i32)) as u8), fod_enable);
    if ((ret) < ((0 as i32))) {
        let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
        let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
        let mut local_time: u64 = 0 as u64;
        ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
        local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
        rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
        { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_fod_enable\0".as_ptr()) as *const u8), (1394 as i32), ret) };
    }
    (0 as i32);
    return ret;
}

// source line 1400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_gesture_switch(mut gesture_switch: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((30 as i32)) as u8), gesture_switch);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_gesture_switch\0".as_ptr()) as *const u8), (1408 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    return ret;
    0 as i32
}

// source line 1417
unsafe extern "C" fn xm_htc_gesture_switch_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut gesture_switch: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_gesture_switch((((&raw mut (gesture_switch))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"gesture_switch: %d\n\0".as_ptr()) as *const u8), ((gesture_switch) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_switch_proc_read\0".as_ptr()) as *const u8), (1456 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1466
unsafe extern "C" fn xm_htc_gesture_switch_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut gesture_switch: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_switch_proc_write\0".as_ptr()) as *const u8), (1478 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_switch_proc_write\0".as_ptr()) as *const u8), (1485 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_switch_proc_write\0".as_ptr()) as *const u8), (1490 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_switch_proc_write\0".as_ptr()) as *const u8), (1497 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        gesture_switch = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_gesture_switch(gesture_switch);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1538
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_sw_reset(mut sw_reset: i16) -> i32 {
    let mut ret: i32 = (0 as i32);
    (0 as i32);
    (0 as i32);
    if (!((!((sw_reset) != 0)))) {
        nvt_update_firmware(((b"novatek_ts_fw.bin\0".as_ptr()) as *mut u8));
    }
    (0 as i32);
    return ret;
}

// source line 1553
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_sw_reset(mut sw_reset: *mut i16) -> i32 {
    let mut ret: i32 = (0 as i32);
    (0 as i32);
    (*(sw_reset)) = (((*(ts)).xm_htc_sw_reset) as i16);
    (0 as i32);
    return ret;
}

// source line 1565
unsafe extern "C" fn xm_htc_sw_reset_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut sw_reset: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_sw_reset((((&raw mut (sw_reset))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"sw_reset: %d\n\0".as_ptr()) as *const u8), ((sw_reset) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_sw_reset_proc_read\0".as_ptr()) as *const u8), (1602 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1612
unsafe extern "C" fn xm_htc_sw_reset_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut sw_reset: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_sw_reset_proc_write\0".as_ptr()) as *const u8), (1624 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_sw_reset_proc_write\0".as_ptr()) as *const u8), (1631 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_sw_reset_proc_write\0".as_ptr()) as *const u8), (1636 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_sw_reset_proc_write\0".as_ptr()) as *const u8), (1643 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        sw_reset = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_sw_reset(sw_reset);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_fh_enable(mut fh_enable: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((7 as i32)) as u8), fh_enable);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_fh_enable\0".as_ptr()) as *const u8), (1691 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1700
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_fh_enable(mut fh_enable: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((7 as i32)) as u8), fh_enable);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_fh_enable\0".as_ptr()) as *const u8), (1708 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1718
unsafe extern "C" fn xm_htc_fh_enable_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut fh_enable: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_fh_enable((((&raw mut (fh_enable))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"fh_enable: %d\n\0".as_ptr()) as *const u8), ((fh_enable) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_fh_enable_proc_read\0".as_ptr()) as *const u8), (1755 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1765
unsafe extern "C" fn xm_htc_fh_enable_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut fh_enable: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_fh_enable_proc_write\0".as_ptr()) as *const u8), (1777 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_fh_enable_proc_write\0".as_ptr()) as *const u8), (1784 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_fh_enable_proc_write\0".as_ptr()) as *const u8), (1789 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_fh_enable_proc_write\0".as_ptr()) as *const u8), (1796 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        fh_enable = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_fh_enable(fh_enable);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_scan_freq_no(mut scan_freq_no: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((8 as i32)) as u8), scan_freq_no);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_scan_freq_no\0".as_ptr()) as *const u8), (1846 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_scan_freq_no(mut scan_freq_no: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((8 as i32)) as u8), scan_freq_no);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_scan_freq_no\0".as_ptr()) as *const u8), (1863 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 1873
unsafe extern "C" fn xm_htc_scan_freq_no_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut scan_freq_no: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_scan_freq_no((((&raw mut (scan_freq_no))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"scan_freq_no: %d\n\0".as_ptr()) as *const u8), ((scan_freq_no) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_no_proc_read\0".as_ptr()) as *const u8), (1912 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 1922
unsafe extern "C" fn xm_htc_scan_freq_no_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut scan_freq_no: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_no_proc_write\0".as_ptr()) as *const u8), (1934 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_no_proc_write\0".as_ptr()) as *const u8), (1941 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_no_proc_write\0".as_ptr()) as *const u8), (1946 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_no_proc_write\0".as_ptr()) as *const u8), (1953 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        scan_freq_no = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_scan_freq_no(scan_freq_no);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_scan_freq(mut scan_freq: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((9 as i32)) as u8), scan_freq);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_scan_freq\0".as_ptr()) as *const u8), (2002 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2012
unsafe extern "C" fn xm_htc_scan_freq_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut scan_freq: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_scan_freq((((&raw mut (scan_freq))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"scan_freq: %d\n\0".as_ptr()) as *const u8), ((scan_freq) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_scan_freq_proc_read\0".as_ptr()) as *const u8), (2049 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_report_rate(mut report_rate: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((10 as i32)) as u8), report_rate);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_report_rate\0".as_ptr()) as *const u8), (2078 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2088
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_report_rate(mut report_rate: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        if ((((report_rate) as i32)) > ((0 as i32))) {
            (*(ts)).report_rate = report_rate;
        }
        ret = nvt_set_extend_custom_cmd((((10 as i32)) as u8), report_rate);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_report_rate\0".as_ptr()) as *const u8), (2099 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2108
unsafe extern "C" fn xm_htc_report_rate_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut report_rate: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_report_rate((((&raw mut (report_rate))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"report_rate: %d\n\0".as_ptr()) as *const u8), ((report_rate) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_rate_proc_read\0".as_ptr()) as *const u8), (2147 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2157
unsafe extern "C" fn xm_htc_report_rate_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut report_rate: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((5 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_rate_proc_write\0".as_ptr()) as *const u8), (2169 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_rate_proc_write\0".as_ptr()) as *const u8), (2176 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_rate_proc_write\0".as_ptr()) as *const u8), (2182 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_rate_proc_write\0".as_ptr()) as *const u8), (2189 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        report_rate = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_report_rate(report_rate);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 2230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_calibration(mut calibration: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((12 as i32)) as u8), calibration);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_calibration\0".as_ptr()) as *const u8), (2239 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_calibration(mut calibration: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((12 as i32)) as u8), calibration);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_calibration\0".as_ptr()) as *const u8), (2256 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2266
unsafe extern "C" fn xm_htc_calibration_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut calibration: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_calibration((((&raw mut (calibration))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"calibration: %d\n\0".as_ptr()) as *const u8), ((calibration) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_calibration_proc_read\0".as_ptr()) as *const u8), (2304 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2314
unsafe extern "C" fn xm_htc_calibration_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut calibration: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_calibration_proc_write\0".as_ptr()) as *const u8), (2326 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_calibration_proc_write\0".as_ptr()) as *const u8), (2333 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_calibration_proc_write\0".as_ptr()) as *const u8), (2338 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_calibration_proc_write\0".as_ptr()) as *const u8), (2345 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        calibration = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_calibration(calibration);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_int_state(mut int_state: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((13 as i32)) as u8), int_state);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_int_state\0".as_ptr()) as *const u8), (2395 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_int_state(mut int_state: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((13 as i32)) as u8), int_state);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_int_state\0".as_ptr()) as *const u8), (2412 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2422
unsafe extern "C" fn xm_htc_int_state_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut int_state: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_int_state((((&raw mut (int_state))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"int_state: %d\n\0".as_ptr()) as *const u8), ((int_state) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_int_state_proc_read\0".as_ptr()) as *const u8), (2459 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2469
unsafe extern "C" fn xm_htc_int_state_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut int_state: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_int_state_proc_write\0".as_ptr()) as *const u8), (2481 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_int_state_proc_write\0".as_ptr()) as *const u8), (2488 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_int_state_proc_write\0".as_ptr()) as *const u8), (2493 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_int_state_proc_write\0".as_ptr()) as *const u8), (2500 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        int_state = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_int_state(int_state);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 2541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_single_step(mut single_step: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((14 as i32)) as u8), single_step);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_single_step\0".as_ptr()) as *const u8), (2550 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_single_step(mut single_step: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((14 as i32)) as u8), single_step);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_single_step\0".as_ptr()) as *const u8), (2567 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2577
unsafe extern "C" fn xm_htc_single_step_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut single_step: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_single_step((((&raw mut (single_step))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"single_step: %d\n\0".as_ptr()) as *const u8), ((single_step) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_single_step_proc_read\0".as_ptr()) as *const u8), (2615 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2625
unsafe extern "C" fn xm_htc_single_step_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut single_step: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_single_step_proc_write\0".as_ptr()) as *const u8), (2637 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_single_step_proc_write\0".as_ptr()) as *const u8), (2644 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_single_step_proc_write\0".as_ptr()) as *const u8), (2649 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_single_step_proc_write\0".as_ptr()) as *const u8), (2656 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        single_step = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_single_step(single_step);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 2697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_game_mode(mut game_mode: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((15 as i32)) as u8), game_mode);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_game_mode\0".as_ptr()) as *const u8), (2706 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_game_mode(mut game_mode: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((15 as i32)) as u8), game_mode);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_game_mode\0".as_ptr()) as *const u8), (2723 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2733
unsafe extern "C" fn xm_htc_game_mode_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut game_mode: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_game_mode((((&raw mut (game_mode))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"game_mode: %d\n\0".as_ptr()) as *const u8), ((game_mode) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_game_mode_proc_read\0".as_ptr()) as *const u8), (2770 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2780
unsafe extern "C" fn xm_htc_game_mode_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut game_mode: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_game_mode_proc_write\0".as_ptr()) as *const u8), (2792 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_game_mode_proc_write\0".as_ptr()) as *const u8), (2799 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_game_mode_proc_write\0".as_ptr()) as *const u8), (2804 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_game_mode_proc_write\0".as_ptr()) as *const u8), (2811 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        game_mode = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_game_mode(game_mode);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 2852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_charger(mut charger: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((16 as i32)) as u8), charger);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_charger\0".as_ptr()) as *const u8), (2861 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_charger(mut charger: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((16 as i32)) as u8), charger);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_charger\0".as_ptr()) as *const u8), (2878 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 2888
unsafe extern "C" fn xm_htc_charger_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut charger: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_charger((((&raw mut (charger))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"charger: %d\n\0".as_ptr()) as *const u8), ((charger) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_charger_proc_read\0".as_ptr()) as *const u8), (2925 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 2935
unsafe extern "C" fn xm_htc_charger_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut charger: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_charger_proc_write\0".as_ptr()) as *const u8), (2947 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_charger_proc_write\0".as_ptr()) as *const u8), (2954 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_charger_proc_write\0".as_ptr()) as *const u8), (2959 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_charger_proc_write\0".as_ptr()) as *const u8), (2966 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        charger = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_charger(charger);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3007
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_gesture_dbclk(mut gesture_dbclk: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((17 as i32)) as u8), gesture_dbclk);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_gesture_dbclk\0".as_ptr()) as *const u8), (3016 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3025
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_gesture_dbclk(mut gesture_dbclk: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((17 as i32)) as u8), gesture_dbclk);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_gesture_dbclk\0".as_ptr()) as *const u8), (3033 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3043
unsafe extern "C" fn xm_htc_gesture_dbclk_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut gesture_dbclk: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_gesture_dbclk((((&raw mut (gesture_dbclk))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"gesture_dbclk: %d\n\0".as_ptr()) as *const u8), ((gesture_dbclk) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_dbclk_proc_read\0".as_ptr()) as *const u8), (3082 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3092
unsafe extern "C" fn xm_htc_gesture_dbclk_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut gesture_dbclk: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_dbclk_proc_write\0".as_ptr()) as *const u8), (3104 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_dbclk_proc_write\0".as_ptr()) as *const u8), (3111 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_dbclk_proc_write\0".as_ptr()) as *const u8), (3116 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_gesture_dbclk_proc_write\0".as_ptr()) as *const u8), (3123 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        gesture_dbclk = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_gesture_dbclk(gesture_dbclk);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3164
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_flg_buf(mut flg_buf: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((18 as i32)) as u8), flg_buf);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_flg_buf\0".as_ptr()) as *const u8), (3173 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_flg_buf(mut flg_buf: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((18 as i32)) as u8), flg_buf);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_flg_buf\0".as_ptr()) as *const u8), (3190 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3200
unsafe extern "C" fn xm_htc_flg_buf_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut flg_buf: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_flg_buf((((&raw mut (flg_buf))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"flg_buf: %d\n\0".as_ptr()) as *const u8), ((flg_buf) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_flg_buf_proc_read\0".as_ptr()) as *const u8), (3237 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3247
unsafe extern "C" fn xm_htc_flg_buf_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut flg_buf: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((6 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_flg_buf_proc_write\0".as_ptr()) as *const u8), (3259 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_flg_buf_proc_write\0".as_ptr()) as *const u8), (3266 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_flg_buf_proc_write\0".as_ptr()) as *const u8), (3271 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_flg_buf_proc_write\0".as_ptr()) as *const u8), (3278 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        flg_buf = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_flg_buf(flg_buf);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_ic_log_level(mut ic_log_level: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((19 as i32)) as u8), ic_log_level);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_ic_log_level\0".as_ptr()) as *const u8), (3328 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_ic_log_level(mut ic_log_level: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((19 as i32)) as u8), ic_log_level);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_ic_log_level\0".as_ptr()) as *const u8), (3345 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3355
unsafe extern "C" fn xm_htc_ic_log_level_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut ic_log_level: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_ic_log_level((((&raw mut (ic_log_level))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"ic_log_level: %d\n\0".as_ptr()) as *const u8), ((ic_log_level) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_ic_log_level_proc_read\0".as_ptr()) as *const u8), (3394 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3404
unsafe extern "C" fn xm_htc_ic_log_level_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut ic_log_level: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_ic_log_level_proc_write\0".as_ptr()) as *const u8), (3416 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_ic_log_level_proc_write\0".as_ptr()) as *const u8), (3423 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_ic_log_level_proc_write\0".as_ptr()) as *const u8), (3428 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_ic_log_level_proc_write\0".as_ptr()) as *const u8), (3435 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ic_log_level = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_ic_log_level(ic_log_level);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_filter_level(mut filter_level: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((20 as i32)) as u8), filter_level);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_filter_level\0".as_ptr()) as *const u8), (3485 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3494
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_filter_level(mut filter_level: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((20 as i32)) as u8), filter_level);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_filter_level\0".as_ptr()) as *const u8), (3502 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3512
unsafe extern "C" fn xm_htc_filter_level_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut filter_level: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_filter_level((((&raw mut (filter_level))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"filter_level: %d\n\0".as_ptr()) as *const u8), ((filter_level) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_filter_level_proc_read\0".as_ptr()) as *const u8), (3551 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3561
unsafe extern "C" fn xm_htc_filter_level_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut filter_level: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_filter_level_proc_write\0".as_ptr()) as *const u8), (3573 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_filter_level_proc_write\0".as_ptr()) as *const u8), (3580 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_filter_level_proc_write\0".as_ptr()) as *const u8), (3585 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_filter_level_proc_write\0".as_ptr()) as *const u8), (3592 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        filter_level = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_filter_level(filter_level);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3633
unsafe extern "C" fn xm_htc_spi_speed_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut cnt: u64 = 0 as u64;
    if (((*(f_pos))) > ((0 as i64))) {
        return (0 as i64);
    }
    cnt = ((scnprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"spi_speed: %u\n\0".as_ptr()) as *const u8), (*((*(ts)).client)).max_speed_hz)) as u64);
    if ((cnt) > (count)) {
        cnt = count;
    }
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), cnt)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (f_pos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((cnt) as i64)); *__lp = __nv; __nv };
    return ((cnt) as i64);
}

// source line 3665
unsafe extern "C" fn xm_htc_spi_speed_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut tmp_buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut old_hz: u32 = 0 as u32;
    let mut hz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if ((((count) == ((0 as u64)))) || (((count) >= ((32u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    memset((((((&raw mut (tmp_buf))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    if (copy_from_user((((((&raw mut (tmp_buf))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    if (kstrtou32(((strim((((&raw mut (tmp_buf))) as *mut u8))) as *const u8), (0 as u32), (((&raw mut (hz))) as *mut u32))) != 0 {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((hz) < ((((4800000 as i32)) as u32)))) || (((hz) > ((((100000000 as i32)) as u32))))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: spi_speed %u out of range [4800000, 100000000]\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_spi_speed_proc_write\0".as_ptr()) as *const u8), (3684 as i32), hz) };
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    old_hz = (*((*(ts)).client)).max_speed_hz;
    (*((*(ts)).client)).max_speed_hz = hz;
    ret = spi_setup((*(ts)).client);
    if ((ret) < ((0 as i32))) {
        (*((*(ts)).client)).max_speed_hz = old_hz;
        spi_setup((*(ts)).client);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: spi_setup(%u) failed (%d), kept %u\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_spi_speed_proc_write\0".as_ptr()) as *const u8), (3698 as i32), hz, ret, old_hz) };
        }
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    (0 as i32);
    return ((count) as i64);
}

// source line 3720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_report_coordinate(mut report_coordinate: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        (*(ts)).xm_htc_report_coordinate = (!((!((report_coordinate) != 0))));
        ret = nvt_set_extend_custom_cmd((((21 as i32)) as u8), report_coordinate);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_report_coordinate\0".as_ptr()) as *const u8), (3730 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3739
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_report_coordinate(mut report_coordinate: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((21 as i32)) as u8), report_coordinate);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_report_coordinate\0".as_ptr()) as *const u8), (3747 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3757
unsafe extern "C" fn xm_htc_report_coordinate_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut report_coordinate: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_report_coordinate((((&raw mut (report_coordinate))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"report_coordinate: %d\n\0".as_ptr()) as *const u8), ((report_coordinate) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_coordinate_proc_read\0".as_ptr()) as *const u8), (3796 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3806
unsafe extern "C" fn xm_htc_report_coordinate_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut report_coordinate: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_coordinate_proc_write\0".as_ptr()) as *const u8), (3818 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_coordinate_proc_write\0".as_ptr()) as *const u8), (3825 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_coordinate_proc_write\0".as_ptr()) as *const u8), (3830 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_report_coordinate_proc_write\0".as_ptr()) as *const u8), (3837 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        report_coordinate = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_report_coordinate(report_coordinate);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 3878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_idle_baseline_update() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((25 as i32)) as u8), (((1 as i32)) as i16));
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_idle_baseline_update\0".as_ptr()) as *const u8), (3885 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3894
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_idle_baseline_update(mut idle_baseline_update: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((25 as i32)) as u8), idle_baseline_update);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_idle_baseline_update\0".as_ptr()) as *const u8), (3902 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 3912
unsafe extern "C" fn xm_htc_idle_baseline_update_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut idle_baseline_update: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_idle_baseline_update((((&raw mut (idle_baseline_update))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"idle baseline update: %d\n\0".as_ptr()) as *const u8), ((idle_baseline_update) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_baseline_update_proc_read\0".as_ptr()) as *const u8), (3952 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 3962
unsafe extern "C" fn xm_htc_idle_baseline_update_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut idle_baseline_update: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_baseline_update_proc_write\0".as_ptr()) as *const u8), (3975 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_baseline_update_proc_write\0".as_ptr()) as *const u8), (3982 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_baseline_update_proc_write\0".as_ptr()) as *const u8), (3987 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_baseline_update_proc_write\0".as_ptr()) as *const u8), (3994 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        idle_baseline_update = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_idle_baseline_update();
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 4034
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_click_gesture_enable(mut click_gesture_enable: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((27 as i32)) as u8), click_gesture_enable);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_click_gesture_enable\0".as_ptr()) as *const u8), (4042 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 4051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_click_gesture_enable(mut click_gesture_enable: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((27 as i32)) as u8), click_gesture_enable);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_click_gesture_enable\0".as_ptr()) as *const u8), (4059 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 4069
unsafe extern "C" fn xm_htc_click_gesture_enable_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut click_gesture_enable: i16 = (0 as i16);
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_click_gesture_enable((((&raw mut (click_gesture_enable))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"click_gesture_enable: %d\n\0".as_ptr()) as *const u8), ((click_gesture_enable) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_click_gesture_enable_proc_read\0".as_ptr()) as *const u8), (4109 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 4119
unsafe extern "C" fn xm_htc_click_gesture_enable_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut click_gesture_enable: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_click_gesture_enable_proc_write\0".as_ptr()) as *const u8), (4132 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_click_gesture_enable_proc_write\0".as_ptr()) as *const u8), (4139 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_click_gesture_enable_proc_write\0".as_ptr()) as *const u8), (4144 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_click_gesture_enable_proc_write\0".as_ptr()) as *const u8), (4151 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        click_gesture_enable = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_click_gesture_enable(click_gesture_enable);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 4193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_set_idle_high_base_en(mut idle_high_base_en: i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        (0 as i32);
        ret = nvt_set_extend_custom_cmd((((31 as i32)) as u8), idle_high_base_en);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_set_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_set_idle_high_base_en\0".as_ptr()) as *const u8), (4202 as i32), ret) };
            }
            break '__lbl_out;
        }
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 4211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_xm_htc_get_idle_high_base_en(mut idle_high_base_en: *mut i16) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    '__lbl_out: {
        ret = (0 as i32);
        (0 as i32);
        ret = nvt_get_extend_custom_cmd((((31 as i32)) as u8), idle_high_base_en);
        if ((ret) < ((0 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: nvt_get_extend_custom_cmd fail! ret=%d\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_xm_htc_get_idle_high_base_en\0".as_ptr()) as *const u8), (4219 as i32), ret) };
            }
            break '__lbl_out;
        }
        (0 as i32);
    } // label: out
    (0 as i32);
    return ret;
    0 as i32
}

// source line 4229
unsafe extern "C" fn xm_htc_idle_high_base_en_proc_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    static mut finished: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    let mut len: i32 = (0 as i32);
    let mut idle_high_base_en: i16 = 0 as i16;
    let mut tmp_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    (0 as i32);
    if (finished) != 0 {
        (0 as i32);
        finished = (0 as i32);
        return (0 as i64);
    }
    finished = (1 as i32);
    if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
        return ((((512 as i32)).wrapping_neg()) as i64);
    }
    nvt_xm_htc_get_idle_high_base_en((((&raw mut (idle_high_base_en))) as *mut i16));
    mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
    cnt = snprintf((((&raw mut (tmp_buf))) as *mut u8), (64u64), ((b"idle_high_base_en: %d\n\0".as_ptr()) as *const u8), ((idle_high_base_en) as i32));
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (tmp_buf))) as *mut u8)) as *const core::ffi::c_void), (64u64))) != 0 {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_to_user() error!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_high_base_en_proc_read\0".as_ptr()) as *const u8), (4268 as i32)) };
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __old = buf; let __nv = __old.wrapping_offset((cnt) as isize); buf = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(cnt); len = __nv; __nv };
    (0 as i32);
    return ((len) as i64);
}

// source line 4278
unsafe extern "C" fn xm_htc_idle_high_base_en_proc_write(mut filp: *mut file, mut buf: *const u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut tmp: i32 = 0 as i32;
    let mut idle_high_base_en: i16 = 0 as i16;
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tm__1: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__2: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__3: u64 = 0 as u64;
    let mut tm__4: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__5: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__6: u64 = 0 as u64;
    let mut tm__7: rtc_time = core::mem::zeroed::<rtc_time>();
    let mut tv__8: timespec64 = core::mem::zeroed::<timespec64>();
    let mut local_time__9: u64 = 0 as u64;
    '__lbl_out: {
        tmp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (0 as i32);
        if ((((count) == ((0 as u64)))) || (((count) > ((((2 as i32)) as u64))))) {
            {
                ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
                local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! count = %zu\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_high_base_en_proc_write\0".as_ptr()) as *const u8), (4290 as i32), count) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            {
                ktime_get_real_ts64((((&raw mut (tv__2))) as *mut timespec64));
                local_time__3 = (((((((tv__2).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__3) as i64), (((&raw mut (tm__1))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Allocate tmp_buf fail!\n\0".as_ptr()) as *const u8), (tm__1).tm_hour, (tm__1).tm_min, (tm__1).tm_sec, { let __a: i64 = (tv__2).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_high_base_en_proc_write\0".as_ptr()) as *const u8), (4297 as i32)) };
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if (copy_from_user(((tmp_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), count)) != 0 {
            {
                ktime_get_real_ts64((((&raw mut (tv__5))) as *mut timespec64));
                local_time__6 = (((((((tv__5).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__6) as i64), (((&raw mut (tm__4))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: copy_from_user() error!\n\0".as_ptr()) as *const u8), (tm__4).tm_hour, (tm__4).tm_min, (tm__4).tm_sec, { let __a: i64 = (tv__5).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_high_base_en_proc_write\0".as_ptr()) as *const u8), (4302 as i32)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = sscanf(((tmp_buf) as *const u8), ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut i32));
        if ((ret) != ((1 as i32))) {
            {
                ktime_get_real_ts64((((&raw mut (tv__8))) as *mut timespec64));
                local_time__9 = (((((((tv__8).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
                rtc_time64_to_tm(((local_time__9) as i64), (((&raw mut (tm__7))) as *mut rtc_time));
                { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: Invalid value! ret = %d\n\0".as_ptr()) as *const u8), (tm__7).tm_hour, (tm__7).tm_min, (tm__7).tm_sec, { let __a: i64 = (tv__8).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"xm_htc_idle_high_base_en_proc_write\0".as_ptr()) as *const u8), (4309 as i32), ret) };
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        idle_high_base_en = ((tmp) as i16);
        (0 as i32);
        if (mutex_lock_interruptible((((&raw mut (*(ts)).lock)) as *mut mutex))) != 0 {
            ret = ((512 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        nvt_xm_htc_set_idle_high_base_en(idle_high_base_en);
        mutex_unlock((((&raw mut (*(ts)).lock)) as *mut mutex));
        ret = ((count) as i32);
    } // label: out
    if !(tmp_buf).is_null() {
        kfree(((tmp_buf) as *const core::ffi::c_void));
    }
    (0 as i32);
    return ((ret) as i64);
    0 as i64
}

// source line 4361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_extra_proc_init() -> i32 {
    NVT_proc_fw_version_entry = proc_create(((b"nvt_fw_version\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_fw_version_fops))) as *const proc_ops));
    if ((NVT_proc_fw_version_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4366 as i32), ((b"nvt_fw_version\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    NVT_proc_baseline_entry = proc_create(((b"nvt_baseline\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_baseline_fops))) as *const proc_ops));
    if ((NVT_proc_baseline_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4375 as i32), ((b"nvt_baseline\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    NVT_proc_raw_entry = proc_create(((b"nvt_raw\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_raw_fops))) as *const proc_ops));
    if ((NVT_proc_raw_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4383 as i32), ((b"nvt_raw\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    NVT_proc_diff_entry = proc_create(((b"nvt_diff\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_diff_fops))) as *const proc_ops));
    if ((NVT_proc_diff_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4391 as i32), ((b"nvt_diff\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    NVT_proc_eventbuf_debug_entry = proc_create(((b"nvt_eventbuf_debug\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (nvt_eventbuf_debug_fops))) as *const proc_ops));
    if ((NVT_proc_eventbuf_debug_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4403 as i32), ((b"nvt_eventbuf_debug\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_spi_speed_entry = proc_create(((b"xm_htc_spi_speed\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_spi_speed_fops))) as *const proc_ops));
    if ((XM_HTC_proc_spi_speed_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4412 as i32), ((b"xm_htc_spi_speed\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_op_mode_entry = proc_create(((b"xm_htc_op_mode\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_op_mode_fops))) as *const proc_ops));
    if ((XM_HTC_proc_op_mode_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4421 as i32), ((b"xm_htc_op_mode\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_idle_wake_th_entry = proc_create(((b"xm_htc_idle_wake_th\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_idle_wake_th_fops))) as *const proc_ops));
    if ((XM_HTC_proc_idle_wake_th_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4430 as i32), ((b"xm_htc_idle_wake_th\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_raw_data_type_entry = proc_create(((b"xm_htc_raw_data_type\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_raw_data_type_fops))) as *const proc_ops));
    if ((XM_HTC_proc_raw_data_type_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4441 as i32), ((b"xm_htc_raw_data_type\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_gesture_switch_entry = proc_create(((b"xm_htc_gesture_switch\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_gesture_switch_fops))) as *const proc_ops));
    if ((XM_HTC_proc_gesture_switch_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4450 as i32), ((b"xm_htc_gesture_switch\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_sw_reset_entry = proc_create(((b"xm_htc_sw_reset\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_sw_reset_fops))) as *const proc_ops));
    if ((XM_HTC_proc_sw_reset_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4459 as i32), ((b"xm_htc_sw_reset\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_fh_enable_entry = proc_create(((b"xm_htc_fh_enable\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_fh_enable_fops))) as *const proc_ops));
    if ((XM_HTC_proc_fh_enable_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4468 as i32), ((b"xm_htc_fh_enable\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_scan_freq_no_entry = proc_create(((b"xm_htc_scan_freq_no\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_scan_freq_no_fops))) as *const proc_ops));
    if ((XM_HTC_proc_scan_freq_no_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4477 as i32), ((b"xm_htc_scan_freq_no\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_scan_freq_entry = proc_create(((b"xm_htc_scan_freq\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_scan_freq_fops))) as *const proc_ops));
    if ((XM_HTC_proc_scan_freq_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4486 as i32), ((b"xm_htc_scan_freq\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_report_rate_entry = proc_create(((b"xm_htc_report_rate\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_report_rate_fops))) as *const proc_ops));
    if ((XM_HTC_proc_report_rate_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4495 as i32), ((b"xm_htc_report_rate\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_calibration_entry = proc_create(((b"xm_htc_calibration\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_calibration_fops))) as *const proc_ops));
    if ((XM_HTC_proc_calibration_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4505 as i32), ((b"xm_htc_calibration\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_int_state_entry = proc_create(((b"xm_htc_int_state\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_int_state_fops))) as *const proc_ops));
    if ((XM_HTC_proc_int_state_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4514 as i32), ((b"xm_htc_int_state\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_single_step_entry = proc_create(((b"xm_htc_single_step\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_single_step_fops))) as *const proc_ops));
    if ((XM_HTC_proc_single_step_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4523 as i32), ((b"xm_htc_single_step\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_game_mode_entry = proc_create(((b"xm_htc_game_mode\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_game_mode_fops))) as *const proc_ops));
    if ((XM_HTC_proc_game_mode_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4532 as i32), ((b"xm_htc_game_mode\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_charger_entry = proc_create(((b"xm_htc_charger\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_charger_fops))) as *const proc_ops));
    if ((XM_HTC_proc_charger_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4541 as i32), ((b"xm_htc_charger\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_gesture_dbclk_entry = proc_create(((b"xm_htc_gesture_dbclk\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_gesture_dbclk_fops))) as *const proc_ops));
    if ((XM_HTC_proc_gesture_dbclk_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4550 as i32), ((b"xm_htc_gesture_dbclk\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_flg_buf_entry = proc_create(((b"xm_htc_flg_buf\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_flg_buf_fops))) as *const proc_ops));
    if ((XM_HTC_proc_flg_buf_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4559 as i32), ((b"xm_htc_flg_buf\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_ic_log_level_entry = proc_create(((b"xm_htc_ic_log_level\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_ic_log_level_fops))) as *const proc_ops));
    if ((XM_HTC_proc_ic_log_level_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4568 as i32), ((b"xm_htc_ic_log_level\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_filter_level_entry = proc_create(((b"xm_htc_filter_level\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_filter_level_fops))) as *const proc_ops));
    if ((XM_HTC_proc_filter_level_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4577 as i32), ((b"xm_htc_filter_level\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_report_coordinate_entry = proc_create(((b"xm_htc_report_coordinate\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_report_coordinate_fops))) as *const proc_ops));
    if ((XM_HTC_proc_report_coordinate_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4587 as i32), ((b"xm_htc_report_coordinate\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_idle_baseline_update_entry = proc_create(((b"xm_htc_idle_baseline_update\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_idle_baseline_update_fops))) as *const proc_ops));
    if ((XM_HTC_proc_idle_baseline_update_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4599 as i32), ((b"xm_htc_idle_baseline_update\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_click_gesture_enable_entry = proc_create(((b"xm_htc_click_gesture_enable\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_click_gesture_enable_fops))) as *const proc_ops));
    if ((XM_HTC_proc_click_gesture_enable_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4610 as i32), ((b"xm_htc_click_gesture_enable\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    XM_HTC_proc_idle_high_base_en_entry = proc_create(((b"xm_htc_idle_high_base_en\0".as_ptr()) as *const u8), (((438 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (xm_htc_idle_high_base_en_fops))) as *const proc_ops));
    if ((XM_HTC_proc_idle_high_base_en_entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        {
            let mut tm: rtc_time = core::mem::zeroed::<rtc_time>();
            let mut tv: timespec64 = core::mem::zeroed::<timespec64>();
            let mut local_time: u64 = 0 as u64;
            ktime_get_real_ts64((((&raw mut (tv))) as *mut timespec64));
            local_time = (((((((tv).tv_sec).wrapping_sub((((((sys_tz).tz_minuteswest).wrapping_mul((60 as i32)))) as i64)))) as u32)) as u64);
            rtc_time64_to_tm(((local_time) as i64), (((&raw mut (tm))) as *mut rtc_time));
            { {
}
_printk(((b"\x013[%02d:%02d:%02d.%03zu] [%s] %s %d: create proc/%s Failed!\n\0".as_ptr()) as *const u8), (tm).tm_hour, (tm).tm_min, (tm).tm_sec, { let __a: i64 = (tv).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }, ((b"NVT-ts\0".as_ptr()) as *mut u8), ((b"nvt_extra_proc_init\0".as_ptr()) as *const u8), (4621 as i32), ((b"xm_htc_idle_high_base_en\0".as_ptr()) as *mut u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    } else {
        (0 as i32);
    }
    return (0 as i32);
}

// source line 4642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nvt_extra_proc_deinit() {
    if ((NVT_proc_fw_version_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_fw_version\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_fw_version_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((NVT_proc_baseline_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_baseline\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_baseline_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((NVT_proc_raw_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_raw\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_raw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((NVT_proc_diff_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_diff\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_diff_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((NVT_proc_eventbuf_debug_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"nvt_eventbuf_debug\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        NVT_proc_eventbuf_debug_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_spi_speed_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_spi_speed\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_spi_speed_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_op_mode_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_op_mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_op_mode_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_idle_wake_th_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_idle_wake_th\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_idle_wake_th_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_raw_data_type_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_raw_data_type\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_raw_data_type_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_gesture_switch_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_gesture_switch\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_gesture_switch_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_sw_reset_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_sw_reset\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_sw_reset_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_fh_enable_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_fh_enable\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_fh_enable_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_scan_freq_no_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_scan_freq_no\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_scan_freq_no_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_scan_freq_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_scan_freq\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_scan_freq_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_report_rate_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_report_rate\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_report_rate_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_calibration_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_calibration\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_calibration_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_int_state_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_int_state\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_int_state_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_single_step_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_single_step\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_single_step_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_game_mode_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_game_mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_game_mode_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_charger_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_charger\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_charger_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_gesture_dbclk_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_gesture_dbclk\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_gesture_dbclk_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_flg_buf_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_flg_buf\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_flg_buf_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_ic_log_level_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_ic_log_level\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_ic_log_level_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_filter_level_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_filter_level\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_filter_level_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_report_coordinate_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_report_coordinate\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_report_coordinate_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_idle_baseline_update_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_idle_baseline_update\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_idle_baseline_update_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_click_gesture_enable_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_click_gesture_enable\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_click_gesture_enable_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
    if ((XM_HTC_proc_idle_high_base_en_entry) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry))) {
        remove_proc_entry(((b"xm_htc_idle_high_base_en\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry));
        XM_HTC_proc_idle_high_base_en_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        (0 as i32);
    }
}

