// ===========================================================================
// LAYER 1: Module Core Logic — camera_main
// Source: qcom/opensource/camera-kernel/drivers/camera_main.c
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
    pub static mut camera_banner: [u8; 66] = [67u8, 97u8, 109u8, 101u8, 114u8, 97u8, 45u8, 66u8, 97u8, 110u8, 110u8, 101u8, 114u8, 58u8, 32u8, 40u8, 105u8, 114u8, 101u8, 100u8, 100u8, 114u8, 97u8, 103u8, 111u8, 110u8, 105u8, 99u8, 121u8, 64u8, 110u8, 100u8, 105u8, 107u8, 108u8, 105u8, 110u8, 117u8, 120u8, 112u8, 99u8, 41u8, 32u8, 40u8, 50u8, 48u8, 50u8, 54u8, 45u8, 49u8, 50u8, 45u8, 50u8, 56u8, 84u8, 48u8, 57u8, 58u8, 51u8, 52u8, 58u8, 53u8, 57u8, 90u8, 41u8, 0u8];
    pub static camera_base: [camera_submodule_component; 6] = unsafe { { let mut __init: [camera_submodule_component; 6] = core::mem::zeroed();
__init[0].init = Some(cam_req_mgr_init);
__init[0].exit = Some(cam_req_mgr_exit);
__init[1].init = Some(cam_sync_init);
__init[1].exit = Some(cam_sync_exit);
__init[2].init = Some(cam_smmu_init_module);
__init[2].exit = Some(cam_smmu_exit_module);
__init[3].init = Some(cam_cpas_dev_init_module);
__init[3].exit = Some(cam_cpas_dev_exit_module);
__init[4].init = Some(cam_cdm_intf_init_module);
__init[4].exit = Some(cam_cdm_intf_exit_module);
__init[5].init = Some(cam_hw_cdm_init_module);
__init[5].exit = Some(cam_hw_cdm_exit_module);
__init } };
    pub static camera_tfe: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_isp: [camera_submodule_component; 5] = unsafe { { let mut __init: [camera_submodule_component; 5] = core::mem::zeroed();
__init[0].init = Some(cam_ife_csid_init_module);
__init[0].exit = Some(cam_ife_csid_exit_module);
__init[1].init = Some(cam_ife_csid_lite_init_module);
__init[1].exit = Some(cam_ife_csid_lite_exit_module);
__init[2].init = Some(cam_vfe_init_module);
__init[2].exit = Some(cam_vfe_exit_module);
__init[3].init = Some(cam_sfe_init_module);
__init[3].exit = Some(cam_sfe_exit_module);
__init[4].init = Some(cam_isp_dev_init_module);
__init[4].exit = Some(cam_isp_dev_exit_module);
__init } };
    pub static camera_sensor: [camera_submodule_component; 9] = unsafe { { let mut __init: [camera_submodule_component; 9] = core::mem::zeroed();
__init[0].init = Some(cam_res_mgr_init);
__init[0].exit = Some(cam_res_mgr_exit);
__init[1].init = Some(cam_cci_init_module);
__init[1].exit = Some(cam_cci_exit_module);
__init[2].init = Some(cam_csiphy_init_module);
__init[2].exit = Some(cam_csiphy_exit_module);
__init[3].init = Some(cam_tpg_init_module);
__init[3].exit = Some(cam_tpg_exit_module);
__init[4].init = Some(cam_actuator_driver_init);
__init[4].exit = Some(cam_actuator_driver_exit);
__init[5].init = Some(cam_sensor_driver_init);
__init[5].exit = Some(cam_sensor_driver_exit);
__init[6].init = Some(cam_eeprom_driver_init);
__init[6].exit = Some(cam_eeprom_driver_exit);
__init[7].init = Some(cam_ois_driver_init);
__init[7].exit = Some(cam_ois_driver_exit);
__init[8].init = Some(cam_flash_init_module);
__init[8].exit = Some(cam_flash_exit_module);
__init } };
    pub static camera_icp: [camera_submodule_component; 6] = unsafe { { let mut __init: [camera_submodule_component; 6] = core::mem::zeroed();
__init[0].init = Some(cam_icp_v1_init_module);
__init[0].exit = Some(cam_icp_v1_exit_module);
__init[1].init = Some(cam_icp_v2_init_module);
__init[1].exit = Some(cam_icp_v2_exit_module);
__init[2].init = Some(cam_ipe_init_module);
__init[2].exit = Some(cam_ipe_exit_module);
__init[3].init = Some(cam_bps_init_module);
__init[3].exit = Some(cam_bps_exit_module);
__init[4].init = Some(cam_ofe_init_module);
__init[4].exit = Some(cam_ofe_exit_module);
__init[5].init = Some(cam_icp_init_module);
__init[5].exit = Some(cam_icp_exit_module);
__init } };
    pub static camera_ope: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_cre: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_jpeg: [camera_submodule_component; 3] = unsafe { { let mut __init: [camera_submodule_component; 3] = core::mem::zeroed();
__init[0].init = Some(cam_jpeg_enc_init_module);
__init[0].exit = Some(cam_jpeg_enc_exit_module);
__init[1].init = Some(cam_jpeg_dma_init_module);
__init[1].exit = Some(cam_jpeg_dma_exit_module);
__init[2].init = Some(cam_jpeg_dev_init_module);
__init[2].exit = Some(cam_jpeg_dev_exit_module);
__init } };
    pub static camera_fd: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_lrme: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_custom: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static camera_presil: [camera_submodule_component; 0] = unsafe { [unsafe { core::mem::zeroed() }; 0] };
    pub static submodule_table: [camera_submodule; 12] = unsafe { { let mut __init: [camera_submodule; 12] = core::mem::zeroed();
__init[0].name = ((b"Camera BASE\0".as_ptr()) as *mut u8);
__init[0].num_component = (((6 as u64)) as u32);
__init[0].component = (((&raw const (camera_base))) as *const camera_submodule_component);
__init[1].name = ((b"Camera TFE\0".as_ptr()) as *mut u8);
__init[1].num_component = (0 as u32);
__init[1].component = (((&raw const (camera_tfe))) as *const camera_submodule_component);
__init[2].name = ((b"Camera ISP\0".as_ptr()) as *mut u8);
__init[2].num_component = (((5 as u64)) as u32);
__init[2].component = (((&raw const (camera_isp))) as *const camera_submodule_component);
__init[3].name = ((b"Camera SENSOR\0".as_ptr()) as *mut u8);
__init[3].num_component = (((9 as u64)) as u32);
__init[3].component = (((&raw const (camera_sensor))) as *const camera_submodule_component);
__init[4].name = ((b"Camera ICP\0".as_ptr()) as *mut u8);
__init[4].num_component = (((6 as u64)) as u32);
__init[4].component = (((&raw const (camera_icp))) as *const camera_submodule_component);
__init[5].name = ((b"Camera OPE\0".as_ptr()) as *mut u8);
__init[5].num_component = (0 as u32);
__init[5].component = (((&raw const (camera_ope))) as *const camera_submodule_component);
__init[6].name = ((b"Camera JPEG\0".as_ptr()) as *mut u8);
__init[6].num_component = (((3 as u64)) as u32);
__init[6].component = (((&raw const (camera_jpeg))) as *const camera_submodule_component);
__init[7].name = ((b"Camera FD\0".as_ptr()) as *mut u8);
__init[7].num_component = (0 as u32);
__init[7].component = (((&raw const (camera_fd))) as *const camera_submodule_component);
__init[8].name = ((b"Camera LRME\0".as_ptr()) as *mut u8);
__init[8].num_component = (0 as u32);
__init[8].component = (((&raw const (camera_lrme))) as *const camera_submodule_component);
__init[9].name = ((b"Camera CRE\0".as_ptr()) as *mut u8);
__init[9].num_component = (0 as u32);
__init[9].component = (((&raw const (camera_cre))) as *const camera_submodule_component);
__init[10].name = ((b"Camera CUSTOM\0".as_ptr()) as *mut u8);
__init[10].num_component = (0 as u32);
__init[10].component = (((&raw const (camera_custom))) as *const camera_submodule_component);
__init[11].name = ((b"Camera Presil\0".as_ptr()) as *mut u8);
__init[11].num_component = (0 as u32);
__init[11].component = (((&raw const (camera_presil))) as *const camera_submodule_component);
__init } };
}
pub use __globals::camera_banner;
use __globals::camera_base;
use __globals::camera_tfe;
use __globals::camera_isp;
use __globals::camera_sensor;
use __globals::camera_icp;
use __globals::camera_ope;
use __globals::camera_cre;
use __globals::camera_jpeg;
use __globals::camera_fd;
use __globals::camera_lrme;
use __globals::camera_custom;
use __globals::camera_presil;
use __globals::submodule_table;

core::arch::global_asm!(".globl init_module\n.set init_module, camera_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, camera_exit");

// source line 257
unsafe extern "C" fn camera_verify_submodules() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut num_components: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((12 as u64)))) { break '__kf_loop_1; }
                num_components = ((((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).num_component) as i32);
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (num_components))) { break '__kf_loop_2; }
                        if (((!((((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).init).is_some()))) || ((!((((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).exit).is_some())))) {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"camera_verify_submodules\0".as_ptr()) as *const u8), (271 as i32), ((b"%s module has init = %ps, exit = %ps\0".as_ptr()) as *const u8), ((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).name, ((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).init, ((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).exit);
 };
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_end;
                        }
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 282
unsafe extern "C" fn __camera_exit(mut i: i32, mut j: i32) {
    let mut num_exits: u32 = 0 as u32;
    {
        { let __old = j; let __nv = __old.wrapping_sub((1 as i32)); j = __nv; __nv };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
            if !(((j) >= ((0 as i32)))) { break '__kf_loop_1; }
            ((((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).exit).unwrap_unchecked())();
        }
    }
    {
        { let __old = i; let __nv = __old.wrapping_sub((1 as i32)); i = __nv; __nv };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
            num_exits = ((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).num_component;
            {
                j = ((((num_exits).wrapping_sub((((1 as i32)) as u32)))) as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_sub(1); j = __nv; __old }; }
                    if !(((j) >= ((0 as i32)))) { break '__kf_loop_3; }
                    ((((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).exit).unwrap_unchecked())();
                }
            }
        }
    }
}

// source line 298
#[unsafe(no_mangle)]
unsafe extern "C" fn camera_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut num_inits: u32 = 0 as u32;
    '__lbl_end_init: {
        { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"camera_init\0".as_ptr()) as *const u8), (303 as i32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (camera_banner))) as *mut u8));
 };
        rc = camera_verify_submodules();
        if (rc) != 0 {
            break '__lbl_end_init;
        }
        cam_debugfs_init();
        rc = cam_soc_util_create_debugfs();
        if (rc) != 0 {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"camera_init\0".as_ptr()) as *const u8), (312 as i32), ((b"Failed to create soc_util debugfs directory\0".as_ptr()) as *const u8));
 };
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((12 as u64)))) { break '__kf_loop_1; }
                num_inits = ((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).num_component;
                { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"camera_init\0".as_ptr()) as *const u8), (318 as i32), ((b"Number of %s components: %u\0".as_ptr()) as *const u8), ((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).name, num_inits);
 };
}
 };
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (num_inits))) { break '__kf_loop_2; }
                        rc = ((((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).init).unwrap_unchecked())();
                        if (rc) != 0 {
                            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"camera_init\0".as_ptr()) as *const u8), (326 as i32), ((b"%s module failure at %ps rc = %d\0".as_ptr()) as *const u8), ((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).name, ((*(((*((((&raw const (submodule_table))) as *const camera_submodule)).wrapping_offset((i) as isize))).component).wrapping_offset((j) as isize))).init, rc);
 };
                            __camera_exit(((i) as i32), ((j) as i32));
                            break '__lbl_end_init;
                        }
                    }
                }
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"camera_init\0".as_ptr()) as *const u8), (333 as i32), ((b"Camera initcalls done\0".as_ptr()) as *const u8));
 };
}
 };
    } // label: end_init
    return rc;
    0 as i32
}

// source line 339
#[unsafe(no_mangle)]
unsafe extern "C" fn camera_exit() {
    __camera_exit((((12 as u64)) as i32), (0 as i32));
    cam_debugfs_deinit();
    { cam_print_log((3 as i32), (17 as i32), (3 as i32), ((b"camera_exit\0".as_ptr()) as *const u8), (344 as i32), ((b"Spectra camera driver exited!\0".as_ptr()) as *const u8));
 };
}

