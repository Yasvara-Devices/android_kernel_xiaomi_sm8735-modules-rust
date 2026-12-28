// ===========================================================================
// LAYER 1: Module Core Logic — jpeg_enc_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_jpeg/jpeg_hw/jpeg_enc_hw/jpeg_enc_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t98_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static cam_jpeg_enc_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_jpeg_enc_component_bind);
__init.unbind = Some(cam_jpeg_enc_component_unbind);
__init } };
    pub static mut cam_jpeg_enc_hw_info: cam_jpeg_enc_device_hw_info = unsafe { { let mut __init: cam_jpeg_enc_device_hw_info = core::mem::zeroed();
__init.reg_offset.hw_version = (0 as u32);
__init.reg_offset.int_clr = (((28 as i32)) as u32);
__init.reg_offset.int_status = (((32 as i32)) as u32);
__init.reg_offset.int_mask = (((24 as i32)) as u32);
__init.reg_offset.hw_cmd = (((16 as i32)) as u32);
__init.reg_offset.reset_cmd = (((8 as i32)) as u32);
__init.reg_offset.encode_size = (((384 as i32)) as u32);
__init.reg_val.int_clr_clearall = (4294967295 as u32);
__init.reg_val.int_mask_disable_all = (0 as u32);
__init.reg_val.int_mask_enable_all = (4294967295 as u32);
__init.reg_val.hw_cmd_start = (((1 as i32)) as u32);
__init.reg_val.reset_cmd = (((537075923 as i32)) as u32);
__init.reg_val.hw_cmd_stop = (((2 as i32)) as u32);
__init.int_status.framedone = (((1 as i32)) as u32);
__init.int_status.resetdone = (((268435456 as i32)) as u32);
__init.int_status.iserror = (((670564352 as i32)) as u32);
__init.int_status.stopdone = (((134217728 as i32)) as u32);
__init.reg_dump.start_offset = (0 as u32);
__init.reg_dump.end_offset = (((828 as i32)) as u32);
__init.camnoc_misr_support = (0 as u32);
__init } };
    pub static mut cam_jpeg_enc_165_hw_info: cam_jpeg_enc_device_hw_info = unsafe { { let mut __init: cam_jpeg_enc_device_hw_info = core::mem::zeroed();
__init.reg_offset.hw_version = (0 as u32);
__init.reg_offset.int_clr = (((28 as i32)) as u32);
__init.reg_offset.int_status = (((32 as i32)) as u32);
__init.reg_offset.int_mask = (((24 as i32)) as u32);
__init.reg_offset.hw_cmd = (((16 as i32)) as u32);
__init.reg_offset.reset_cmd = (((8 as i32)) as u32);
__init.reg_offset.encode_size = (((384 as i32)) as u32);
__init.reg_offset.core_cfg = (((12 as i32)) as u32);
__init.reg_offset.misr_cfg = (((692 as i32)) as u32);
__init.reg_offset.misr_rd0 = (((696 as i32)) as u32);
__init.reg_val.int_clr_clearall = (4294967295 as u32);
__init.reg_val.int_mask_disable_all = (0 as u32);
__init.reg_val.int_mask_enable_all = (4294967295 as u32);
__init.reg_val.hw_cmd_start = (((1 as i32)) as u32);
__init.reg_val.reset_cmd = (((537075923 as i32)) as u32);
__init.reg_val.hw_cmd_stop = (((2 as i32)) as u32);
__init.reg_val.misr_cfg = (((7 as i32)) as u32);
__init.int_status.framedone = (((1 as i32)) as u32);
__init.int_status.resetdone = (((268435456 as i32)) as u32);
__init.int_status.iserror = (((670564352 as i32)) as u32);
__init.int_status.stopdone = (((134217728 as i32)) as u32);
__init.int_status.scale_enable = (((1 as i32)) as u32);
__init.int_status.scale_enable_shift = (((7 as i32)) as u32);
__init.reg_dump.start_offset = (0 as u32);
__init.reg_dump.end_offset = (((828 as i32)) as u32);
__init.camnoc_misr_reg_offset.main_ctl = (((22792 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_mask_low = (((22816 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_value_low = (((22808 as i32)) as u32);
__init.camnoc_misr_reg_offset.misc_ctl = (((22800 as i32)) as u32);
__init.camnoc_misr_reg_offset.sigdata0 = (((22864 as i32)) as u32);
__init.camnoc_misr_reg_val.main_ctl = (((7 as i32)) as u32);
__init.camnoc_misr_reg_val.id_mask_low = (((4032 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_rd = (((3456 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_wr = (((3522 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_start = (((1 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_stop = (((2 as i32)) as u32);
__init.max_misr = (((3 as i32)) as u32);
__init.max_misr_rd = (((4 as i32)) as u32);
__init.camnoc_misr_sigdata = (((4 as i32)) as u32);
__init.camnoc_misr_support = (((1 as i32)) as u32);
__init } };
    pub static mut cam_jpeg_enc_580_hw_info: cam_jpeg_enc_device_hw_info = unsafe { { let mut __init: cam_jpeg_enc_device_hw_info = core::mem::zeroed();
__init.reg_offset.hw_version = (0 as u32);
__init.reg_offset.int_clr = (((28 as i32)) as u32);
__init.reg_offset.int_status = (((32 as i32)) as u32);
__init.reg_offset.int_mask = (((24 as i32)) as u32);
__init.reg_offset.hw_cmd = (((16 as i32)) as u32);
__init.reg_offset.reset_cmd = (((8 as i32)) as u32);
__init.reg_offset.encode_size = (((384 as i32)) as u32);
__init.reg_offset.core_cfg = (((12 as i32)) as u32);
__init.reg_offset.misr_cfg = (((692 as i32)) as u32);
__init.reg_offset.misr_rd0 = (((696 as i32)) as u32);
__init.reg_val.int_clr_clearall = (4294967295 as u32);
__init.reg_val.int_mask_disable_all = (0 as u32);
__init.reg_val.int_mask_enable_all = (4294967295 as u32);
__init.reg_val.hw_cmd_start = (((1 as i32)) as u32);
__init.reg_val.reset_cmd = (((537075923 as i32)) as u32);
__init.reg_val.hw_cmd_stop = (((2 as i32)) as u32);
__init.reg_val.misr_cfg = (((7 as i32)) as u32);
__init.int_status.framedone = (((1 as i32)) as u32);
__init.int_status.resetdone = (((268435456 as i32)) as u32);
__init.int_status.iserror = (((670564352 as i32)) as u32);
__init.int_status.stopdone = (((134217728 as i32)) as u32);
__init.int_status.scale_enable = (((1 as i32)) as u32);
__init.int_status.scale_enable_shift = (((7 as i32)) as u32);
__init.reg_dump.start_offset = (0 as u32);
__init.reg_dump.end_offset = (((828 as i32)) as u32);
__init.camnoc_misr_reg_offset.main_ctl = (((13832 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_mask_low = (((13856 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_value_low = (((13848 as i32)) as u32);
__init.camnoc_misr_reg_offset.misc_ctl = (((13840 as i32)) as u32);
__init.camnoc_misr_reg_offset.sigdata0 = (((13904 as i32)) as u32);
__init.camnoc_misr_reg_val.main_ctl = (((7 as i32)) as u32);
__init.camnoc_misr_reg_val.id_mask_low = (((4032 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_rd = (((3456 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_wr = (((3522 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_start = (((1 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_stop = (((2 as i32)) as u32);
__init.max_misr = (((3 as i32)) as u32);
__init.max_misr_rd = (((4 as i32)) as u32);
__init.camnoc_misr_sigdata = (((4 as i32)) as u32);
__init.camnoc_misr_support = (((1 as i32)) as u32);
__init } };
    pub static mut cam_jpeg_enc_680_hw_info: cam_jpeg_enc_device_hw_info = unsafe { { let mut __init: cam_jpeg_enc_device_hw_info = core::mem::zeroed();
__init.reg_offset.hw_version = (0 as u32);
__init.reg_offset.int_clr = (((28 as i32)) as u32);
__init.reg_offset.int_status = (((32 as i32)) as u32);
__init.reg_offset.int_mask = (((24 as i32)) as u32);
__init.reg_offset.hw_cmd = (((16 as i32)) as u32);
__init.reg_offset.reset_cmd = (((8 as i32)) as u32);
__init.reg_offset.encode_size = (((384 as i32)) as u32);
__init.reg_offset.core_cfg = (((12 as i32)) as u32);
__init.reg_offset.misr_cfg = (((692 as i32)) as u32);
__init.reg_offset.misr_rd0 = (((696 as i32)) as u32);
__init.debug_reg_offset.top_offset = (0 as u32);
__init.debug_reg_offset.top_range = (((36 as i32)) as u32);
__init.debug_reg_offset.we_offset = (((192 as i32)) as u32);
__init.debug_reg_offset.we_range = (((49 as i32)) as u32);
__init.debug_reg_offset.scale_offset = (((620 as i32)) as u32);
__init.debug_reg_offset.scale_range = (((53 as i32)) as u32);
__init.debug_reg_offset.perf_offset = (((4076 as i32)) as u32);
__init.debug_reg_offset.perf_range = (((5 as i32)) as u32);
__init.reg_val.int_clr_clearall = (4294967295 as u32);
__init.reg_val.int_mask_disable_all = (0 as u32);
__init.reg_val.int_mask_enable_all = (4294967295 as u32);
__init.reg_val.hw_cmd_start = (((1 as i32)) as u32);
__init.reg_val.reset_cmd = (((537075923 as i32)) as u32);
__init.reg_val.hw_cmd_stop = (((2 as i32)) as u32);
__init.reg_val.misr_cfg = (((7 as i32)) as u32);
__init.int_status.framedone = (((1 as i32)) as u32);
__init.int_status.resetdone = (((268435456 as i32)) as u32);
__init.int_status.iserror = (((670564352 as i32)) as u32);
__init.int_status.stopdone = (((134217728 as i32)) as u32);
__init.int_status.scale_enable = (((1 as i32)) as u32);
__init.int_status.scale_enable_shift = (((7 as i32)) as u32);
__init.reg_dump.start_offset = (0 as u32);
__init.reg_dump.end_offset = (((828 as i32)) as u32);
__init.camnoc_misr_reg_offset.main_ctl = (((33032 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_mask_low = (((33056 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_value_low = (((33048 as i32)) as u32);
__init.camnoc_misr_reg_offset.misc_ctl = (((33040 as i32)) as u32);
__init.camnoc_misr_reg_offset.sigdata0 = (((33104 as i32)) as u32);
__init.camnoc_misr_reg_val.main_ctl = (((7 as i32)) as u32);
__init.camnoc_misr_reg_val.id_mask_low = (((4032 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_rd = (((3456 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_wr = (((3522 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_start = (((1 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_stop = (((2 as i32)) as u32);
__init.max_misr = (((3 as i32)) as u32);
__init.max_misr_rd = (((4 as i32)) as u32);
__init.camnoc_misr_sigdata = (((4 as i32)) as u32);
__init.camnoc_misr_support = (((1 as i32)) as u32);
__init } };
    pub static mut cam_jpeg_enc_780_hw_info: cam_jpeg_enc_device_hw_info = unsafe { { let mut __init: cam_jpeg_enc_device_hw_info = core::mem::zeroed();
__init.reg_offset.hw_version = (0 as u32);
__init.reg_offset.int_clr = (((28 as i32)) as u32);
__init.reg_offset.int_status = (((32 as i32)) as u32);
__init.reg_offset.int_mask = (((24 as i32)) as u32);
__init.reg_offset.hw_cmd = (((16 as i32)) as u32);
__init.reg_offset.reset_cmd = (((8 as i32)) as u32);
__init.reg_offset.encode_size = (((384 as i32)) as u32);
__init.reg_offset.core_cfg = (((12 as i32)) as u32);
__init.reg_offset.misr_cfg = (((692 as i32)) as u32);
__init.reg_offset.misr_rd0 = (((696 as i32)) as u32);
__init.debug_reg_offset.top_offset = (0 as u32);
__init.debug_reg_offset.top_range = (((36 as i32)) as u32);
__init.debug_reg_offset.we_offset = (((192 as i32)) as u32);
__init.debug_reg_offset.we_range = (((49 as i32)) as u32);
__init.debug_reg_offset.scale_offset = (((620 as i32)) as u32);
__init.debug_reg_offset.scale_range = (((53 as i32)) as u32);
__init.debug_reg_offset.perf_offset = (((4076 as i32)) as u32);
__init.debug_reg_offset.perf_range = (((5 as i32)) as u32);
__init.reg_val.int_clr_clearall = (4294967295 as u32);
__init.reg_val.int_mask_disable_all = (0 as u32);
__init.reg_val.int_mask_enable_all = (4294967295 as u32);
__init.reg_val.hw_cmd_start = (((1 as i32)) as u32);
__init.reg_val.reset_cmd = (((537075923 as i32)) as u32);
__init.reg_val.hw_cmd_stop = (((2 as i32)) as u32);
__init.reg_val.misr_cfg = (((7 as i32)) as u32);
__init.int_status.framedone = (((1 as i32)) as u32);
__init.int_status.resetdone = (((268435456 as i32)) as u32);
__init.int_status.iserror = (((670564352 as i32)) as u32);
__init.int_status.stopdone = (((134217728 as i32)) as u32);
__init.int_status.scale_enable = (((1 as i32)) as u32);
__init.int_status.scale_enable_shift = (((7 as i32)) as u32);
__init.reg_dump.start_offset = (0 as u32);
__init.reg_dump.end_offset = (((828 as i32)) as u32);
__init.camnoc_misr_reg_offset.main_ctl = (((11400 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_mask_low = (((11424 as i32)) as u32);
__init.camnoc_misr_reg_offset.id_value_low = (((11416 as i32)) as u32);
__init.camnoc_misr_reg_offset.misc_ctl = (((11408 as i32)) as u32);
__init.camnoc_misr_reg_val.main_ctl = (((3 as i32)) as u32);
__init.camnoc_misr_reg_val.id_mask_low = (((4032 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_rd = (((3456 as i32)) as u32);
__init.camnoc_misr_reg_val.id_value_low_wr = (((3522 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_start = (((1 as i32)) as u32);
__init.camnoc_misr_reg_val.misc_ctl_stop = (((2 as i32)) as u32);
__init.max_misr = (((3 as i32)) as u32);
__init.max_misr_rd = (((4 as i32)) as u32);
__init.camnoc_misr_sigdata = (0 as u32);
__init.camnoc_misr_support = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_jpeg_enc_dt_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 95u8;
__init[0].compatible[9] = 106u8;
__init[0].compatible[10] = 112u8;
__init[0].compatible[11] = 101u8;
__init[0].compatible[12] = 103u8;
__init[0].compatible[13] = 95u8;
__init[0].compatible[14] = 101u8;
__init[0].compatible[15] = 110u8;
__init[0].compatible[16] = 99u8;
__init[0].data = (((((&raw mut (cam_jpeg_enc_hw_info))) as *mut cam_jpeg_enc_device_hw_info)) as *const core::ffi::c_void);
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 99u8;
__init[1].compatible[6] = 97u8;
__init[1].compatible[7] = 109u8;
__init[1].compatible[8] = 95u8;
__init[1].compatible[9] = 106u8;
__init[1].compatible[10] = 112u8;
__init[1].compatible[11] = 101u8;
__init[1].compatible[12] = 103u8;
__init[1].compatible[13] = 95u8;
__init[1].compatible[14] = 101u8;
__init[1].compatible[15] = 110u8;
__init[1].compatible[16] = 99u8;
__init[1].compatible[17] = 95u8;
__init[1].compatible[18] = 49u8;
__init[1].compatible[19] = 54u8;
__init[1].compatible[20] = 53u8;
__init[1].data = (((((&raw mut (cam_jpeg_enc_165_hw_info))) as *mut cam_jpeg_enc_device_hw_info)) as *const core::ffi::c_void);
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 99u8;
__init[2].compatible[6] = 97u8;
__init[2].compatible[7] = 109u8;
__init[2].compatible[8] = 95u8;
__init[2].compatible[9] = 106u8;
__init[2].compatible[10] = 112u8;
__init[2].compatible[11] = 101u8;
__init[2].compatible[12] = 103u8;
__init[2].compatible[13] = 95u8;
__init[2].compatible[14] = 101u8;
__init[2].compatible[15] = 110u8;
__init[2].compatible[16] = 99u8;
__init[2].compatible[17] = 95u8;
__init[2].compatible[18] = 53u8;
__init[2].compatible[19] = 56u8;
__init[2].compatible[20] = 48u8;
__init[2].data = (((((&raw mut (cam_jpeg_enc_580_hw_info))) as *mut cam_jpeg_enc_device_hw_info)) as *const core::ffi::c_void);
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 99u8;
__init[3].compatible[6] = 97u8;
__init[3].compatible[7] = 109u8;
__init[3].compatible[8] = 95u8;
__init[3].compatible[9] = 106u8;
__init[3].compatible[10] = 112u8;
__init[3].compatible[11] = 101u8;
__init[3].compatible[12] = 103u8;
__init[3].compatible[13] = 95u8;
__init[3].compatible[14] = 101u8;
__init[3].compatible[15] = 110u8;
__init[3].compatible[16] = 99u8;
__init[3].compatible[17] = 95u8;
__init[3].compatible[18] = 54u8;
__init[3].compatible[19] = 56u8;
__init[3].compatible[20] = 48u8;
__init[3].data = (((((&raw mut (cam_jpeg_enc_680_hw_info))) as *mut cam_jpeg_enc_device_hw_info)) as *const core::ffi::c_void);
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 99u8;
__init[4].compatible[6] = 97u8;
__init[4].compatible[7] = 109u8;
__init[4].compatible[8] = 95u8;
__init[4].compatible[9] = 106u8;
__init[4].compatible[10] = 112u8;
__init[4].compatible[11] = 101u8;
__init[4].compatible[12] = 103u8;
__init[4].compatible[13] = 95u8;
__init[4].compatible[14] = 101u8;
__init[4].compatible[15] = 110u8;
__init[4].compatible[16] = 99u8;
__init[4].compatible[17] = 95u8;
__init[4].compatible[18] = 55u8;
__init[4].compatible[19] = 56u8;
__init[4].compatible[20] = 48u8;
__init[4].data = (((((&raw mut (cam_jpeg_enc_780_hw_info))) as *mut cam_jpeg_enc_device_hw_info)) as *const core::ffi::c_void);
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_jpeg_enc_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_jpeg_enc_probe);
__init.remove = Some(cam_jpeg_enc_remove);
__init.driver.name = ((b"cam-jpeg-enc\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_jpeg_enc_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::cam_jpeg_enc_component_ops;
use __globals::cam_jpeg_enc_hw_info;
use __globals::cam_jpeg_enc_165_hw_info;
use __globals::cam_jpeg_enc_580_hw_info;
use __globals::cam_jpeg_enc_680_hw_info;
use __globals::cam_jpeg_enc_780_hw_info;
use __globals::cam_jpeg_enc_dt_match;
pub use __globals::cam_jpeg_enc_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_jpeg_enc_dt_match\n.set __mod_device_table__kmod_camera__of__cam_jpeg_enc_dt_match, cam_jpeg_enc_dt_match\n.type __mod_device_table__kmod_camera__of__cam_jpeg_enc_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_jpeg_enc_dt_match, 1200");

// source line 31
unsafe extern "C" fn cam_jpeg_enc_register_cpas(mut soc_info: *mut cam_hw_soc_info, mut core_info: *mut cam_jpeg_enc_device_core_info, mut hw_idx: u32) -> i32 {
    let mut cpas_register_params: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut rc: i32 = 0 as i32;
    (cpas_register_params).dev = (*(soc_info)).dev;
    memcpy((((((&raw mut (cpas_register_params).identifier)) as *mut u8)) as *mut core::ffi::c_void), ((b"jpeg-enc\0".as_ptr()) as *const core::ffi::c_void), (9u64));
    (cpas_register_params).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
    (cpas_register_params).cell_index = hw_idx;
    (cpas_register_params).userdata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    rc = cam_cpas_register_client((((&raw mut (cpas_register_params))) as *mut cam_cpas_register_params));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_register_cpas\0".as_ptr()) as *const u8), (47 as i32), ((b"cpas_register failed: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(core_info)).cpas_handle = (cpas_register_params).client_handle;
    return rc;
}

// source line 55
unsafe extern "C" fn cam_jpeg_enc_unregister_cpas(mut core_info: *mut cam_jpeg_enc_device_core_info) -> i32 {
    let mut rc: i32 = cam_cpas_unregister_client((*(core_info)).cpas_handle);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_unregister_cpas\0".as_ptr()) as *const u8), (62 as i32), ((b"cpas unregister failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    (*(core_info)).cpas_handle = (0 as u32);
    return rc;
}

// source line 68
unsafe extern "C" fn cam_jpeg_enc_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut jpeg_enc_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut jpeg_enc_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut match_dev: *const of_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
    let mut core_info: *mut cam_jpeg_enc_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_core_info);
    let mut hw_info: *mut cam_jpeg_enc_device_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_hw_info);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut soc_private: *mut cam_jpeg_enc_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_soc_private);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error_alloc_dev: {
        '__lbl_error_alloc_core: {
            '__lbl_error_match_dev: {
                '__lbl_error_init_soc: {
                    '__lbl_error_reg_cpas: {
                        jpeg_enc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
                        jpeg_enc_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
                        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *const of_device_id);
                        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_core_info);
                        hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_hw_info);
                        pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                        microsec = (0 as i64);
                        ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                        jpeg_enc_dev_intf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (84 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_hw_intf);
                        if (!(!(jpeg_enc_dev_intf).is_null())) {
                            return ((12 as i32)).wrapping_neg();
                        }
                        of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(jpeg_enc_dev_intf)).hw_idx)) as *mut u32));
                        jpeg_enc_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((3408u64), (3264 as u32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (91 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof((3408u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } })) as *mut cam_hw_info);
                        if (!(!(jpeg_enc_dev).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error_alloc_dev;
                        }
                        ((*(jpeg_enc_dev)).soc_info).pdev = pdev;
                        ((*(jpeg_enc_dev)).soc_info).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
                        ((*(jpeg_enc_dev)).soc_info).dev_name = (*(pdev)).name;
                        (*(jpeg_enc_dev_intf)).hw_priv = ((jpeg_enc_dev) as *mut core::ffi::c_void);
                        ((*(jpeg_enc_dev_intf)).hw_ops).init = Some(cam_jpeg_enc_init_hw);
                        ((*(jpeg_enc_dev_intf)).hw_ops).deinit = Some(cam_jpeg_enc_deinit_hw);
                        ((*(jpeg_enc_dev_intf)).hw_ops).start = Some(cam_jpeg_enc_start_hw);
                        ((*(jpeg_enc_dev_intf)).hw_ops).stop = Some(cam_jpeg_enc_stop_hw);
                        ((*(jpeg_enc_dev_intf)).hw_ops).reset = Some(cam_jpeg_enc_reset_hw);
                        ((*(jpeg_enc_dev_intf)).hw_ops).process_cmd = Some(cam_jpeg_enc_process_cmd);
                        ((*(jpeg_enc_dev_intf)).hw_ops).test_irq_line = Some(cam_jpeg_enc_test_irq_line);
                        (*(jpeg_enc_dev_intf)).hw_type = (0 as u32);
                        platform_set_drvdata(pdev, ((jpeg_enc_dev_intf) as *mut core::ffi::c_void));
                        (*(jpeg_enc_dev)).core_info = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((112u64), (3264 as u32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (112 as i32)) } else { { { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__3 = __kvmalloc_node_noprof((112u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__3 } } });
                        if (!(!((*(jpeg_enc_dev)).core_info).is_null())) {
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_error_alloc_core;
                        }
                        core_info = (((*(jpeg_enc_dev)).core_info) as *mut cam_jpeg_enc_device_core_info);
                        match_dev = of_match_device((*(((*(pdev)).dev).driver)).of_match_table, (((((&raw mut (*(pdev)).dev)) as *mut device)) as *const device));
                        if (!(!(match_dev).is_null())) {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (123 as i32), ((b" No jpeg_enc hardware info\0".as_ptr()) as *const u8));
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_error_match_dev;
                        }
                        hw_info = (((*(match_dev)).data) as *mut cam_jpeg_enc_device_hw_info);
                        (*(core_info)).jpeg_enc_hw_info = hw_info;
                        (*(core_info)).core_state = (0 as u32);
                        {
                            __mutex_init((((&raw mut (*(core_info)).core_mutex)) as *mut mutex), ((b"&core_info->core_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        rc = cam_jpeg_enc_init_soc_resources((((&raw mut (*(jpeg_enc_dev)).soc_info)) as *mut cam_hw_soc_info), Some(cam_jpeg_enc_irq), ((jpeg_enc_dev) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (136 as i32), ((b" failed to init_soc %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_error_init_soc;
                        }
                        rc = cam_jpeg_enc_register_cpas((((&raw mut (*(jpeg_enc_dev)).soc_info)) as *mut cam_hw_soc_info), core_info, (*(jpeg_enc_dev_intf)).hw_idx);
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (143 as i32), ((b" failed to reg cpas %d\0".as_ptr()) as *const u8), rc);
 };
                            break '__lbl_error_reg_cpas;
                        }
                        (*(jpeg_enc_dev)).hw_state = (0 as u32);
                        {
                            __mutex_init((((&raw mut (*(jpeg_enc_dev)).hw_mutex)) as *mut mutex), ((b"&jpeg_enc_dev->hw_mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__5))) as *mut lock_class_key));
                        }
                        {
                            spinlock_check((((&raw mut (*(jpeg_enc_dev)).hw_lock)) as *mut spinlock));
                            (*((((&raw mut (*(jpeg_enc_dev)).hw_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                        }
                        init_completion((((&raw mut (*(jpeg_enc_dev)).hw_complete)) as *mut completion));
                        { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_enc_component_bind\0".as_ptr()) as *const u8), (150 as i32), ((b"JPEG-Encoder component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
                        soc_private = ((((*(jpeg_enc_dev)).soc_info).soc_private) as *mut cam_jpeg_enc_soc_private);
                        (*(core_info)).num_pid = (*(soc_private)).num_pid;
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < ((*(soc_private)).num_pid))) { break '__kf_loop_1; }
                                (*((((&raw mut (*(core_info)).pid)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(soc_private)).pid)) as *mut u32)).wrapping_offset((i) as isize));
                            }
                        }
                        (*(core_info)).rd_mid = (*(soc_private)).rd_mid;
                        (*(core_info)).wr_mid = (*(soc_private)).wr_mid;
                        ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
                        { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
                        cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
                        return rc;
                    } // label: error_reg_cpas
                    cam_soc_util_release_platform_resource((((&raw mut (*(jpeg_enc_dev)).soc_info)) as *mut cam_hw_soc_info));
                } // label: error_init_soc
                mutex_destroy((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
            } // label: error_match_dev
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(jpeg_enc_dev)).core_info) as *const core::ffi::c_void)); } } else { { kvfree((((*(jpeg_enc_dev)).core_info) as *const core::ffi::c_void)); } });
        } // label: error_alloc_core
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((jpeg_enc_dev) as *const core::ffi::c_void)); } } else { { kvfree(((jpeg_enc_dev) as *const core::ffi::c_void)); } });
    } // label: error_alloc_dev
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((jpeg_enc_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((jpeg_enc_dev_intf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 181
unsafe extern "C" fn cam_jpeg_enc_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut jpeg_enc_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut jpeg_enc_dev_intf: *mut cam_hw_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
    let mut core_info: *mut cam_jpeg_enc_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_core_info);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    '__lbl_free_jpeg_hw_intf: {
        '__lbl_deinit_soc: {
            jpeg_enc_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
            jpeg_enc_dev_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_intf);
            core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_jpeg_enc_device_core_info);
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            jpeg_enc_dev_intf = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut cam_hw_intf);
            if (!(!(jpeg_enc_dev_intf).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_unbind\0".as_ptr()) as *const u8), (192 as i32), ((b"error No data in pdev\0".as_ptr()) as *const u8));
 };
                return;
            }
            jpeg_enc_dev = (((*(jpeg_enc_dev_intf)).hw_priv) as *mut cam_hw_info);
            if (!(!(jpeg_enc_dev).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_unbind\0".as_ptr()) as *const u8), (198 as i32), ((b"error HW data is NULL\0".as_ptr()) as *const u8));
 };
                break '__lbl_free_jpeg_hw_intf;
            }
            core_info = (((*(jpeg_enc_dev)).core_info) as *mut cam_jpeg_enc_device_core_info);
            if (!(!(core_info).is_null())) {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_unbind\0".as_ptr()) as *const u8), (205 as i32), ((b"error core data NULL\0".as_ptr()) as *const u8));
 };
                break '__lbl_deinit_soc;
            }
            rc = cam_jpeg_enc_unregister_cpas(core_info);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_unbind\0".as_ptr()) as *const u8), (211 as i32), ((b" unreg failed to reg cpas %d\0".as_ptr()) as *const u8), rc);
 };
            }
            mutex_destroy((((&raw mut (*(core_info)).core_mutex)) as *mut mutex));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((core_info) as *const core::ffi::c_void)); } } else { { kvfree(((core_info) as *const core::ffi::c_void)); } });
        } // label: deinit_soc
        rc = cam_soc_util_release_platform_resource((((&raw mut (*(jpeg_enc_dev)).soc_info)) as *mut cam_hw_soc_info));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_component_unbind\0".as_ptr()) as *const u8), (219 as i32), ((b"Failed to deinit soc rc=%d\0".as_ptr()) as *const u8), rc);
 };
        }
        mutex_destroy((((&raw mut (*(jpeg_enc_dev)).hw_mutex)) as *mut mutex));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((jpeg_enc_dev) as *const core::ffi::c_void)); } } else { { kvfree(((jpeg_enc_dev) as *const core::ffi::c_void)); } });
    } // label: free_jpeg_hw_intf
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((jpeg_enc_dev_intf) as *const core::ffi::c_void)); } } else { { kvfree(((jpeg_enc_dev_intf) as *const core::ffi::c_void)); } });
}

// source line 233
unsafe extern "C" fn cam_jpeg_enc_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_jpeg_enc_component_ops))) as *const component_ops));
}

// source line 238
unsafe extern "C" fn cam_jpeg_enc_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((512 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (9 as i32), (4 as i32), ((b"cam_jpeg_enc_probe\0".as_ptr()) as *const u8), (242 as i32), ((b"Adding JPEG component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_jpeg_enc_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (9 as i32), (1 as i32), ((b"cam_jpeg_enc_probe\0".as_ptr()) as *const u8), (245 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 286
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_enc_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cam_jpeg_enc_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_jpeg_enc_exit_module() {
    platform_driver_unregister((((&raw mut (cam_jpeg_enc_driver))) as *mut platform_driver));
}

