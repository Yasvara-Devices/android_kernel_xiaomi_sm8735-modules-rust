// ===========================================================================
// LAYER 1: Module Core Logic — cam_cci_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t113_init_completion"]
    fn init_completion(x: *mut completion);
    #[link_name = "__kabi_wrap_camera_c0_t113_sema_init"]
    fn sema_init(sem: *mut semaphore, val: i32);
}

// source line 13
unsafe extern "C" fn cam_cci_init_master(mut cci_dev: *mut cci_device, mut master: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut max_queue_0_size: u32 = 0 as u32;
    let mut max_queue_1_size: u32 = 0 as u32;
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    '__lbl_MASTER_INIT_ERR: {
        soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        if (((*(cci_dev)).hw_version) == ((((268566537 as i32)) as u32))) {
            max_queue_0_size = (((64 as i32)) as u32);
            max_queue_1_size = (((16 as i32)) as u32);
        } else {
            max_queue_0_size = (((128 as i32)) as u32);
            max_queue_1_size = (((32 as i32)) as u32);
        }
        { let __lp = ((((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_master\0".as_ptr()) as *const u8), (35 as i32), ((b"CCI%d_I2C_M%d active slave: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (((*((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) as i32));
 };
}
 };
        if (!(((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_initilized)) {
            rc = cam_soc_util_select_pinctrl_state(soc_info, ((master) as i32), ((1 as i32)) != 0);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init_master\0".as_ptr()) as *const u8), (42 as i32), ((b"CCI%d_I2C_M%d Pinctrl active state x'sition failed, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                break '__lbl_MASTER_INIT_ERR;
            }
            reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_complete)) as *mut completion));
            reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).rd_done)) as *mut completion));
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
                    reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
                }
            }
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_pending = (((1 as i32)) as u8);
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
            if (((((*(cci_dev)).ref_count) as i32)) == ((1 as i32))) {
                cam_io_w_mb((((259257335 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((((1 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
            } else {
                cam_io_w_mb((((if ((master) == ((0 as u32))) { (1009 as i32) } else { (258049 as i32) })) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
            }
            if (!((cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_complete)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init_master\0".as_ptr()) as *const u8), (72 as i32), ((b"CCI%d_I2C_M%d Failed: reset complete timeout\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
                rc = ((110 as i32)).wrapping_neg();
                break '__lbl_MASTER_INIT_ERR;
            }
            { let mut _wq: *mut workqueue_struct = (*((((&raw mut (*(cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((master) as isize));
__flush_workqueue(_wq);
 };
            ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset(((0 as i32)) as isize))).max_queue_size = max_queue_0_size;
            ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset(((1 as i32)) as isize))).max_queue_size = max_queue_1_size;
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_master\0".as_ptr()) as *const u8), (90 as i32), ((b"CCI%d_I2C_M%d:: Q0: %d Q1: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset(((0 as i32)) as isize))).max_queue_size, ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset(((1 as i32)) as isize))).max_queue_size);
 };
}
 };
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_initilized = ((1 as i32)) != 0;
            (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset((master) as isize)) = ((0 as i32)) != 0;
        }
        return (0 as i32);
    } // label: MASTER_INIT_ERR
    { let __lp = ((((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return rc;
    0 as i32
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_init(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut i: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut master: u32 = 0 as u32;
    let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
    let mut axi_vote: cam_axi_vote = core::mem::zeroed::<cam_axi_vote>();
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_platform_enable_failed: {
        '__lbl_reset_complete_failed: {
            i = (0 as u8);
            rc = (0 as i32);
            master = (((2 as i32)) as u32);
            axi_vote = { let mut __init: cam_axi_vote = core::mem::zeroed();
__init.num_paths = (0 as u32);
__init };
            soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
            base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
            if (((!(!(cci_dev).is_null()))) || ((!(!(c_ctrl).is_null())))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (121 as i32), ((b"Invalid params cci_dev: %p, c_ctrl: %p\0".as_ptr()) as *const u8), cci_dev, c_ctrl);
 };
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
            soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
            if (!(!(soc_info).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (132 as i32), ((b"CCI%d_I2C_M%d failed: invalid params soc_info:%pK\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, soc_info);
 };
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
            if (!(!(base).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (142 as i32), ((b"CCI%d_I2C_M%d failed: invalid params base:%pK\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, base);
 };
                rc = ((22 as i32)).wrapping_neg();
                return rc;
            }
            if ((((master) >= ((((2 as i32)) as u32)))) || (((master) < ((0 as u32))))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (149 as i32), ((b"CCI%d_I2C_M%d Incorrect Master\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*((((&raw mut (*(cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((master) as isize))).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (155 as i32), ((b"CCI%d_I2C_M%d Null memory for write wq\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
                rc = ((12 as i32)).wrapping_neg();
                return rc;
            }
            if ({ let __lp = ((&raw mut (*(cci_dev)).ref_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) != 0 {
                rc = cam_cci_init_master(cci_dev, master);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (164 as i32), ((b"CCI%d_I2C_M%d Failed to init rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                    { let __lp = ((&raw mut (*(cci_dev)).ref_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (168 as i32), ((b"CCI%d_I2C_M%d ref_count %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (((*(cci_dev)).ref_count) as i32));
 };
}
 };
                return rc;
            }
            (ahb_vote).r#type = (0 as u32);
            ((ahb_vote).vote).level = (((2 as i32)) as u32);
            (axi_vote).num_paths = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (((1 as i32)) as u32);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((1024 as i32)) as u64);
            ((*((((&raw mut (axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((1024 as i32)) as u64);
            rc = cam_cpas_start((*(cci_dev)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote), (((&raw mut (axi_vote))) as *mut cam_axi_vote));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (184 as i32), ((b"CCI%d_I2C_M%d CPAS start failed, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                return rc;
            }
            cam_cci_get_clk_rates(cci_dev, c_ctrl);
            rc = cam_soc_util_enable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, (*(soc_info)).lowest_clk_level, ((1 as i32)) != 0);
            if ((rc) < ((0 as i32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (195 as i32), ((b"CCI%d_I2C_M%d request platform resources failed, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
}
 };
                break '__lbl_platform_enable_failed;
            }
            (*(cci_dev)).hw_version = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((0 as i32)) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (201 as i32), ((b"CCI%d_I2C_M%d hw_version = 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (*(cci_dev)).hw_version);
 };
}
 };
            (*(cci_dev)).payload_size = (((11 as i32)) as u8);
            (*(cci_dev)).support_seq_write = (((1 as i32)) as u8);
            rc = cam_cci_init_master(cci_dev, master);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_init\0".as_ptr()) as *const u8), (209 as i32), ((b"CCI%d_I2C_M%d Failed to init, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                break '__lbl_reset_complete_failed;
            }
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                    (*((((&raw mut (*(cci_dev)).i2c_freq_mode)) as *mut u32)).wrapping_offset((i) as isize)) = (((4 as i32)) as u32);
                }
            }
            cam_io_w_mb((((2147450871 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3076 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((2147450871 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3080 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((14483456 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((14483456 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3092 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((1 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3072 as i32)) as isize) as *mut core::ffi::c_void));
            if (((*(cci_dev)).hw_version) != ((((268566537 as i32)) as u32))) {
                cam_io_w_mb((((48 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((288 as i32)) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb((((48 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((544 as i32)) as isize) as *mut core::ffi::c_void));
            }
            (*(cci_dev)).cci_state = (0 as u32);
            return (0 as i32);
        } // label: reset_complete_failed
        cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0);
    } // label: platform_enable_failed
    { let __lp = ((&raw mut (*(cci_dev)).ref_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    cam_cpas_stop((*(cci_dev)).cpas_handle);
    return rc;
    0 as i32
}

// source line 243
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_soc_remove(mut pdev: *mut platform_device, mut cci_dev: *mut cci_device) {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    cam_soc_util_release_platform_resource(soc_info);
}

// source line 251
unsafe extern "C" fn cam_cci_init_cci_params(mut new_cci_dev: *mut cci_device) {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).status = (0 as i32);
            ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).freq_ref_cnt = (0 as u16);
            ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).is_initilized = ((0 as i32)) != 0;
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).mutex)) as *mut mutex), ((b"&new_cci_dev->cci_master_info[i].mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            sema_init((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).master_sem)) as *mut semaphore), (1 as i32));
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __mutex_init((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).freq_cnt_lock)) as *mut mutex), ((b"&new_cci_dev->cci_master_info[i].freq_cnt_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            init_completion((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).reset_complete)) as *mut completion));
            init_completion((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).th_complete)) as *mut completion));
            init_completion((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).rd_done)) as *mut completion));
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    {
                        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                        __mutex_init((((((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).mutex_q)) as *mut mutex)).wrapping_offset((j) as isize))) as *mut mutex), ((b"&new_cci_dev->cci_master_info[i].mutex_q[j]\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    init_completion((((((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).report_q)) as *mut completion)).wrapping_offset((j) as isize))) as *mut completion));
                    init_completion((((((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset((j) as isize))) as *mut completion));
                    {
                        spinlock_check((((((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((j) as isize))) as *mut spinlock));
                        (*((((((((&raw mut ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((i) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((j) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                }
            }
        }
    }
    {
        spinlock_check((((&raw mut (*(new_cci_dev)).lock_status)) as *mut spinlock));
        (*((((&raw mut (*(new_cci_dev)).lock_status)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
}

// source line 282
unsafe extern "C" fn cam_cci_init_default_clk_params(mut cci_dev: *mut cci_device, mut index: u8) {
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_thigh = (((201 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_tlow = (((174 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_tsu_sto = (((204 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_tsu_sta = (((231 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_thd_dat = (((22 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_thd_sta = (((162 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_tbuf = (((227 as i32)) as u16);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_scl_stretch_en = (0 as u8);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_trdhld = (((6 as i32)) as u8);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).hw_tsp = (((3 as i32)) as u8);
    ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((index) as isize))).cci_clk_src = (((37500000 as i32)) as u32);
}

// source line 299
unsafe extern "C" fn cam_cci_init_clk_params(mut cci_dev: *mut cci_device) {
    let mut rc: i32 = (0 as i32);
    let mut val: u32 = (0 as u32);
    let mut count: u8 = (0 as u8);
    let mut of_node: *mut device_node = ((*(((*(cci_dev)).v4l2_dev_str).pdev)).dev).of_node;
    let mut src_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    {
        count = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((((count) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if ((((count) as i32)) == ((0 as i32))) {
                src_node = of_find_node_by_name(of_node, ((b"qcom,i2c_standard_mode\0".as_ptr()) as *const u8));
            } else {
                if ((((count) as i32)) == ((1 as i32))) {
                    src_node = of_find_node_by_name(of_node, ((b"qcom,i2c_fast_mode\0".as_ptr()) as *const u8));
                } else {
                    if ((((count) as i32)) == ((3 as i32))) {
                        src_node = of_find_node_by_name(of_node, ((b"qcom,i2c_fast_plus_mode\0".as_ptr()) as *const u8));
                    } else {
                        src_node = of_find_node_by_name(of_node, ((b"qcom,i2c_custom_mode\0".as_ptr()) as *const u8));
                    }
                }
            }
            rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-thigh\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (323 as i32), ((b"hw-thigh %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_thigh = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-tlow\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (329 as i32), ((b"hw-tlow %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_tlow = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-tsu-sto\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (336 as i32), ((b"hw-tsu-sto %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_tsu_sto = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-tsu-sta\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (343 as i32), ((b"hw-tsu-sta %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_tsu_sta = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-thd-dat\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (350 as i32), ((b"hw-thd-dat %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_thd_dat = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-thd-sta\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (357 as i32), ((b"hw-thd-sta %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_thd_sta = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-tbuf\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (364 as i32), ((b"hw-tbuf %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_tbuf = ((val) as u16);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-scl-stretch-en\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (371 as i32), ((b"hw-scl-stretch-en %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_scl_stretch_en = ((val) as u8);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-trdhld\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (378 as i32), ((b"hw-trdhld %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_trdhld = ((val) as u8);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"hw-tsp\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (384 as i32), ((b"hw-tsp %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
            }
            if (!((rc) != 0)) {
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).hw_tsp = ((val) as u8);
                val = (0 as u32);
                rc = of_property_read_u32(((src_node) as *const device_node), ((b"cci-clk-src\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_init_clk_params\0".as_ptr()) as *const u8), (391 as i32), ((b"cci-clk-src %d, rc %d\0".as_ptr()) as *const u8), val, rc);
 };
}
 };
                ((*((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((count) as isize))).cci_clk_src = val;
            } else {
                cam_cci_init_default_clk_params(cci_dev, count);
            }
            of_node_put(src_node);
        }
    }
}

// source line 400
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_parse_dt_info(mut pdev: *mut platform_device, mut new_cci_dev: *mut cci_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(new_cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut irq_data: [*mut core::ffi::c_void; 2] = { let mut __init: [*mut core::ffi::c_void; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut num_irq: i32 = (0 as i32);
    let mut task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut desc: *mut irq_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut irq_desc);
    let mut param: sched_param = { let mut __init: sched_param = core::mem::zeroed();
__init.sched_priority = (0 as i32);
__init };
    rc = cam_soc_util_get_dt_properties(soc_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (415 as i32), ((b"Parsing DT data failed:%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(new_cci_dev)).ref_count = (0 as u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)) = ((new_cci_dev) as *mut core::ffi::c_void);
        }
    }
    num_irq = (((*(soc_info)).irq_count) as i32);
    (*(soc_info)).irq_count = (0 as u32);
    rc = cam_soc_util_request_platform_resource(soc_info, Some(cam_cci_irq), (((((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut core::ffi::c_void));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (432 as i32), ((b"requesting platform resources failed:%d\0".as_ptr()) as *const u8), rc);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(soc_info)).irq_count = ((num_irq) as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_2; }
            rc = devm_request_threaded_irq((((&raw mut (*(pdev)).dev)) as *mut device), (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32), Some(cam_cci_irq), Some(cam_cci_threaded_irq), (((1 as i32)) as u64), (*((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize)), (*((((&raw mut (irq_data))) as *mut *mut core::ffi::c_void)).wrapping_offset((i) as isize)));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (445 as i32), ((b"Failed to reserve IRQ: %d\0".as_ptr()) as *const u8), rc);
 };
                return ((22 as i32)).wrapping_neg();
            }
            disable_irq((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            desc = irq_to_desc((((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) as u32));
            if (!(!(desc).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (2 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (453 as i32), ((b"Unable to locate Descriptor for irq_num: %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize)));
 };
            } else {
                task = (*((*(desc)).action)).thread;
                (param).sched_priority = (99 as i32);
                if !(task).is_null() {
                    rc = sched_setscheduler(task, (1 as i32), (((((&raw mut (param))) as *mut sched_param)) as *const sched_param));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (462 as i32), ((b"non-fatal: Failed to set Scheduler Priority: %d\0".as_ptr()) as *const u8), rc);
 };
                    }
                }
            }
        }
    }
    ((*(new_cci_dev)).v4l2_dev_str).pdev = pdev;
    cam_cci_init_cci_params(new_cci_dev);
    cam_cci_init_clk_params(new_cci_dev);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut (*(new_cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((i) as isize)) = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"cam_cci_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"cam_cci_wq\0".as_ptr()) as *mut u8));
}
_res } };
            if (!(!((*((((&raw mut (*(new_cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((i) as isize))).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (476 as i32), ((b"Failed to create write wq\0".as_ptr()) as *const u8));
 };
            }
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_parse_dt_info\0".as_ptr()) as *const u8), (478 as i32), ((b"Exit\0".as_ptr()) as *const u8));
 };
}
 };
    return (0 as i32);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_soc_release(mut cci_dev: *mut cci_device, mut master: u32) -> i32 {
    let mut i: u8 = (0 as u8);
    let mut rc: u8 = (0 as u8);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    if (((((!(((*(cci_dev)).ref_count) != 0))) || ((((*(cci_dev)).cci_state) != ((0 as u32)))))) || ((!(((*((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) != 0)))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_soc_release\0".as_ptr()) as *const u8), (493 as i32), ((b"CCI%d_I2C_M%d invalid cci_dev_ref count %u | cci state %d | master_ref_count %u\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (((*(cci_dev)).ref_count) as i32), (*(cci_dev)).cci_state, (((*((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(({ let __lp = ((((((&raw mut (*(cci_dev)).master_active_slave)) as *mut u8)).wrapping_offset((master) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0)) {
        if (cam_soc_util_select_pinctrl_state(soc_info, ((master) as i32), ((0 as i32)) != 0)) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (2 as i32), ((b"cam_cci_soc_release\0".as_ptr()) as *const u8), (501 as i32), ((b"CCI%d_I2C_M%d Pinctrl suspend state x'sition failed\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
        }
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_initilized = ((0 as i32)) != 0;
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_soc_release\0".as_ptr()) as *const u8), (505 as i32), ((b"CCI%d_I2C_M%d All submodules are released\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
}
 };
    }
    if ({ let __lp = ((&raw mut (*(cci_dev)).ref_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_soc_release\0".as_ptr()) as *const u8), (510 as i32), ((b"CCI%d_M%d Submodule release: Ref_count: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (((*(cci_dev)).ref_count) as i32));
 };
}
 };
        return (0 as i32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((i) as isize))).is_null() {
                { let mut _wq: *mut workqueue_struct = (*((((&raw mut (*(cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset((i) as isize));
__flush_workqueue(_wq);
 };
            }
            (*((((&raw mut (*(cci_dev)).i2c_freq_mode)) as *mut u32)).wrapping_offset((i) as isize)) = (((4 as i32)) as u32);
        }
    }
    rc = ((cam_soc_util_disable_platform_resource(soc_info, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ((1 as i32)) != 0)) as u8);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_soc_release\0".as_ptr()) as *const u8), (523 as i32), ((b"CCI%d_I2C_M%d platform resources disable failed, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, ((rc) as i32));
 };
        return ((rc) as i32);
    }
    (*(cci_dev)).cci_state = (((1 as i32)) as u32);
    (*(cci_dev)).cycles_per_us = (0 as u32);
    cam_cpas_stop((*(cci_dev)).cpas_handle);
    return ((rc) as i32);
}

