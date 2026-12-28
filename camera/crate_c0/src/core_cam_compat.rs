// ===========================================================================
// LAYER 1: Module Core Logic — cam_compat
// Source: qcom/opensource/camera-kernel/drivers/cam_utils/cam_compat.c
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
    pub static mut cam_component_platform_drivers: [*mut platform_driver; 28] = unsafe { { let mut __init: [*mut platform_driver; 28] = core::mem::zeroed();
__init[0] = (((&raw mut (cam_sync_driver))) as *mut platform_driver);
__init[1] = (((&raw mut (cam_smmu_driver))) as *mut platform_driver);
__init[2] = (((&raw mut (cam_cpas_driver))) as *mut platform_driver);
__init[3] = (((&raw mut (cam_cdm_intf_driver))) as *mut platform_driver);
__init[4] = (((&raw mut (cam_hw_cdm_driver))) as *mut platform_driver);
__init[5] = (((&raw mut (cam_ife_csid_driver))) as *mut platform_driver);
__init[6] = (((&raw mut (cam_ife_csid_lite_driver))) as *mut platform_driver);
__init[7] = (((&raw mut (cam_vfe_driver))) as *mut platform_driver);
__init[8] = (((&raw mut (cam_sfe_driver))) as *mut platform_driver);
__init[9] = (((&raw mut (isp_driver))) as *mut platform_driver);
__init[10] = (((&raw mut (cam_res_mgr_driver))) as *mut platform_driver);
__init[11] = (((&raw mut (cci_driver))) as *mut platform_driver);
__init[12] = (((&raw mut (csiphy_driver))) as *mut platform_driver);
__init[13] = (((&raw mut (cam_actuator_platform_driver))) as *mut platform_driver);
__init[14] = (((&raw mut (cam_sensor_platform_driver))) as *mut platform_driver);
__init[15] = (((&raw mut (cam_eeprom_platform_driver))) as *mut platform_driver);
__init[16] = (((&raw mut (cam_ois_platform_driver))) as *mut platform_driver);
__init[17] = (((&raw mut (cam_tpg_driver))) as *mut platform_driver);
__init[18] = (((&raw mut (cam_flash_platform_driver))) as *mut platform_driver);
__init[19] = (((&raw mut (cam_icp_v1_driver))) as *mut platform_driver);
__init[20] = (((&raw mut (cam_icp_v2_driver))) as *mut platform_driver);
__init[21] = (((&raw mut (cam_ipe_driver))) as *mut platform_driver);
__init[22] = (((&raw mut (cam_bps_driver))) as *mut platform_driver);
__init[23] = (((&raw mut (cam_ofe_driver))) as *mut platform_driver);
__init[24] = (((&raw mut (cam_icp_driver))) as *mut platform_driver);
__init[25] = (((&raw mut (cam_jpeg_enc_driver))) as *mut platform_driver);
__init[26] = (((&raw mut (cam_jpeg_dma_driver))) as *mut platform_driver);
__init[27] = (((&raw mut (jpeg_driver))) as *mut platform_driver);
__init } };
    pub static mut cam_component_i2c_drivers: [*mut i2c_driver; 5] = unsafe { { let mut __init: [*mut i2c_driver; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (cam_actuator_i2c_driver))) as *mut i2c_driver);
__init[1] = (((&raw mut (cam_flash_i2c_driver))) as *mut i2c_driver);
__init[2] = (((&raw mut (cam_ois_i2c_driver))) as *mut i2c_driver);
__init[3] = (((&raw mut (cam_eeprom_i2c_driver))) as *mut i2c_driver);
__init[4] = (((&raw mut (cam_sensor_i2c_driver))) as *mut i2c_driver);
__init } };
}
use __globals::cam_component_platform_drivers;
use __globals::cam_component_i2c_drivers;

// source line 25
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_get_rsc_dev_for_drv(mut index: u32) -> *const device {
    let mut rsc_dev: *const device = rpmh_get_device(((b"cam_rsc\0".as_ptr()) as *const u8), index);
    if (!(!(rsc_dev).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_get_rsc_dev_for_drv\0".as_ptr()) as *const u8), (31 as i32), ((b"Invalid dev for index: %u\0".as_ptr()) as *const u8), index);
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const device);
    }
    return rsc_dev;
}

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_start_drv_for_dev(mut dev: *const device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start_drv_for_dev\0".as_ptr()) as *const u8), (43 as i32), ((b"Invalid dev for DRV enable\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = rpmh_drv_start(dev);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_start_drv_for_dev\0".as_ptr()) as *const u8), (49 as i32), ((b"[%s] Failed in DRV start\0".as_ptr()) as *const u8), dev_name(dev));
 };
        return rc;
    }
    return rc;
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_stop_drv_for_dev(mut dev: *const device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_stop_drv_for_dev\0".as_ptr()) as *const u8), (61 as i32), ((b"Invalid dev for DRV disable\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = rpmh_drv_stop(dev);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_stop_drv_for_dev\0".as_ptr()) as *const u8), (67 as i32), ((b"[%s] Failed in DRV stop\0".as_ptr()) as *const u8), dev_name(dev));
 };
        return rc;
    }
    return rc;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpas_drv_channel_switch_for_dev(mut dev: *const device) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(dev).is_null())) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_drv_channel_switch_for_dev\0".as_ptr()) as *const u8), (79 as i32), ((b"Invalid dev for DRV channel switch\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = rpmh_write_sleep_and_wake_no_child(dev);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_cpas_drv_channel_switch_for_dev\0".as_ptr()) as *const u8), (85 as i32), ((b"[%s] Failed in DRV channel switch\0".as_ptr()) as *const u8), dev_name(dev));
 };
        return rc;
    }
    return rc;
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_fetch_csf_version(mut csf_version: *mut cam_csf_version) -> i32 {
    let mut csf_ver: csf_version = core::mem::zeroed::<csf_version>();
    let mut rc: i32 = smmu_proxy_get_csf_version((((&raw mut (csf_ver))) as *mut csf_version));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_smmu_fetch_csf_version\0".as_ptr()) as *const u8), (129 as i32), ((b"Failed to get CSF version from SMMU proxy: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    (*(csf_version)).arch_ver = (csf_ver).arch_ver;
    (*(csf_version)).max_ver = (csf_ver).max_ver;
    (*(csf_version)).min_ver = (csf_ver).min_ver;
    return (0 as i32);
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_update_dma_map_attributes(mut attrs: u64) -> u64 {
    { let __old = attrs; let __nv = (__old | ((262144 as u64))); attrs = __nv; __nv };
    return attrs;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_align_dma_buf_size(mut len: u64) -> u64 {
    len = ((((len).wrapping_add((2097151 as u64)))) & ((!((2097151 as u64)))));
    return len;
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_reserve_icp_fw(mut __loc_icp_fw: *mut cam_fw_alloc_info, mut fw_length: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mem_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut res: resource = core::mem::zeroed::<resource>();
    '__lbl_end: {
        rc = (0 as i32);
        of_node = (*((*(__loc_icp_fw)).fw_dev)).of_node;
        mem_node = of_parse_phandle(((of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (((*(__loc_icp_fw)).fw_id) as i32));
        if (!(!(mem_node).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_reserve_icp_fw\0".as_ptr()) as *const u8), (173 as i32), ((b"FW memory carveout of ICP%d not found\0".as_ptr()) as *const u8), (*(__loc_icp_fw)).fw_id);
 };
            break '__lbl_end;
        }
        rc = of_address_to_resource(mem_node, (0 as i32), (((&raw mut (res))) as *mut resource));
        of_node_put(mem_node);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_reserve_icp_fw\0".as_ptr()) as *const u8), (180 as i32), ((b"Unable to get start of FW mem carveout of ICP%u\0".as_ptr()) as *const u8), (*(__loc_icp_fw)).fw_id);
 };
            break '__lbl_end;
        }
        (*(__loc_icp_fw)).fw_hdl = (res).start;
        (*(__loc_icp_fw)).fw_kva = __ioremap_prot((*(__loc_icp_fw)).fw_hdl, fw_length, { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((8 as u64)));
__init });
        if (!(!((*(__loc_icp_fw)).fw_kva).is_null())) {
            { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_reserve_icp_fw\0".as_ptr()) as *const u8), (187 as i32), ((b"Failed to map the FW of ICP%d\0".as_ptr()) as *const u8), (*(__loc_icp_fw)).fw_id);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        memset_io((((*(__loc_icp_fw)).fw_kva) as *mut core::ffi::c_void), (0 as i32), fw_length);
    } // label: end
    return rc;
    0 as i32
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_unreserve_icp_fw(mut __loc_icp_fw: *mut cam_fw_alloc_info, mut fw_length: u64) {
    iounmap((((*(__loc_icp_fw)).fw_kva) as *mut core::ffi::c_void));
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_ife_notify_safe_lut_scm(mut safe_trigger: bool) -> i32 {
    let mut smmu_se_ife: u32 = (0 as u32);
    let mut camera_hw_version: u32 = 0 as u32;
    let mut rc: u32 = (0 as u32);
    rc = ((cam_cpas_get_cpas_hw_version((((&raw mut (camera_hw_version))) as *mut u32))) as u32);
    if (!((rc) != 0)) {
        match ((camera_hw_version) as i128) {
            1507584 | 1507600 | 1528064 => '__kf_sw_1: {
                if (qcom_scm_smmu_notify_secure_lut(((smmu_se_ife) as u64), safe_trigger)) != 0 {
                    { cam_print_log((3 as i32), (3 as i32), (1 as i32), ((b"cam_ife_notify_safe_lut_scm\0".as_ptr()) as *const u8), (214 as i32), ((b"scm call to enable safe failed\0".as_ptr()) as *const u8));
 };
                    rc = ((((22 as i32)).wrapping_neg()) as u32);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    }
    return ((rc) as i32);
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cpastop_scm_write(mut errata_wa: *mut cam_cpas_hw_errata_wa) {
    let mut reg_val: i32 = 0 as i32;
    qcom_scm_io_readl((((((*(errata_wa)).data).reg_info).offset) as u64), (((((&raw mut (reg_val))) as *mut i32)) as *mut u32));
    { let __old = reg_val; let __nv = (__old | ((((((*(errata_wa)).data).reg_info).value) as i32))); reg_val = __nv; __nv };
    qcom_scm_io_writel((((((*(errata_wa)).data).reg_info).offset) as u64), ((reg_val) as u32));
}

// source line 235
unsafe extern "C" fn camera_platform_compare_dev(mut dev: *mut device, mut data: *const core::ffi::c_void) -> i32 {
    return (((platform_bus_type).r#match).unwrap_unchecked())(dev, ((((data) as *mut device_driver)) as *const device_driver));
}

// source line 240
unsafe extern "C" fn camera_i2c_compare_dev(mut dev: *mut device, mut data: *const core::ffi::c_void) -> i32 {
    return (((i2c_bus_type).r#match).unwrap_unchecked())(dev, ((((data) as *mut device_driver)) as *const device_driver));
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_free_clear(mut ptr: *const core::ffi::c_void) {
    kfree_sensitive(ptr);
}

// source line 328
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_csiphy_notify_secure_mode(mut csiphy_dev: *mut csiphy_device, mut protect: bool, mut offset: i32, mut is_shutdown: bool) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut client_env: Object = core::mem::zeroed::<Object>();
    let mut sc_object: Object = core::mem::zeroed::<Object>();
    let mut params: ITCDriverSensorInfo = { let mut __init: ITCDriverSensorInfo = core::mem::zeroed();
__init.version = (0 as u32);
__init };
    let mut secure_info: *mut cam_csiphy_secure_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_csiphy_secure_info);
    if ((offset) >= ((3 as i32))) {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (337 as i32), ((b"Invalid CSIPHY offset\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = get_client_env_object((((&raw mut (client_env))) as *mut Object));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (346 as i32), ((b"Failed getting mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = IClientEnv_open(client_env, (((283 as i32)) as u32), (((&raw mut (sc_object))) as *mut Object));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (352 as i32), ((b"Failed getting mink sc_object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    secure_info = (((&raw mut ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))).secure_info)) as *mut cam_csiphy_secure_info);
    (params).csid_hw_idx_mask = (*(secure_info)).csid_hw_idx_mask;
    (params).cdm_hw_idx_mask = (*(secure_info)).cdm_hw_idx_mask;
    (params).vc_mask = (*(secure_info)).vc_mask;
    (params).phy_lane_sel_mask = ((*((((&raw mut (*(csiphy_dev)).csiphy_info)) as *mut cam_csiphy_param)).wrapping_offset((offset) as isize))).csiphy_phy_lane_sel_mask;
    (params).protect = (((if (((protect) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    rc = ITrustedCameraDriver_dynamicProtectSensor(sc_object, (((((&raw mut (params))) as *mut ITCDriverSensorInfo)) as *const ITCDriverSensorInfo));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (366 as i32), ((b"Mink secure call failed, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = Object_release(sc_object);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (372 as i32), ((b"Failed releasing secure camera object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = Object_release(client_env);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (15 as i32), (1 as i32), ((b"cam_csiphy_notify_secure_mode\0".as_ptr()) as *const u8), (378 as i32), ((b"Failed releasing mink env object, rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_update_camnoc_qos_settings(mut use_case_id: u32, mut qos_cnt: u32, mut scm_buf: *mut qcom_scm_camera_qos) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = qcom_scm_camera_update_camnoc_qos(use_case_id, qos_cnt, scm_buf);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_update_camnoc_qos_settings\0".as_ptr()) as *const u8), (463 as i32), ((b"scm call to update QoS failed: %d, use_case_id: %d\0".as_ptr()) as *const u8), rc, use_case_id);
 };
    }
    return rc;
}

// source line 477
#[inline(always)]
unsafe extern "C" fn camera_component_compare_dev(mut dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    return ((((dev) == (((data) as *mut device)))) as i32);
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camera_component_match_add_drivers(mut master_dev: *mut device, mut match_list: *mut *mut component_match) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut client: *mut i2c_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
    let mut start_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut match_dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut drv: *const device_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *const device_driver);
    let mut drv_ptr: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    let mut drv__1: *const device_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *const device_driver);
    let mut drv_ptr__2: *const core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
    '__lbl_end: {
        rc = (0 as i32);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_client);
        start_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        match_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
        if (((!(!(master_dev).is_null()))) || ((!(!(match_list).is_null())))) {
            { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"camera_component_match_add_drivers\0".as_ptr()) as *const u8), (492 as i32), ((b"Invalid parameters for component match add\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((28 as u64)))) { break '__kf_loop_1; }
                drv = (((((&raw mut (*((*((((&raw mut (cam_component_platform_drivers))) as *const *mut platform_driver)).wrapping_offset((i) as isize)))).driver)) as *mut device_driver)) as *const device_driver);
                drv_ptr = ((drv) as *const core::ffi::c_void);
                start_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                '__kf_loop_2: while !({ let __v: *mut device = bus_find_device((((&raw const (platform_bus_type))) as *const bus_type), start_dev, drv_ptr, Some(camera_platform_compare_dev)); match_dev = __v; __v }).is_null() {
                    put_device(start_dev);
                    pdev = { {
}
(((((((match_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"camera_component_match_add_drivers\0".as_ptr()) as *const u8), (511 as i32), ((b"Adding matched component:%s\0".as_ptr()) as *const u8), (*(pdev)).name);
 };
}
 };
                    component_match_add(master_dev, match_list, Some(camera_component_compare_dev), ((match_dev) as *mut core::ffi::c_void));
                    start_dev = match_dev;
                }
                put_device(start_dev);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_3; }
                drv__1 = (((((&raw mut (*((*((((&raw mut (cam_component_i2c_drivers))) as *const *mut i2c_driver)).wrapping_offset((i) as isize)))).driver)) as *mut device_driver)) as *const device_driver);
                drv_ptr__2 = ((drv__1) as *const core::ffi::c_void);
                start_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
                '__kf_loop_4: while !({ let __v: *mut device = bus_find_device((((&raw const (i2c_bus_type))) as *const bus_type), start_dev, drv_ptr__2, Some(camera_i2c_compare_dev)); match_dev = __v; __v }).is_null() {
                    put_device(start_dev);
                    client = { {
}
(((((((match_dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut i2c_client) };
                    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"camera_component_match_add_drivers\0".as_ptr()) as *const u8), (533 as i32), ((b"Adding matched component:%s\0".as_ptr()) as *const u8), (((&raw mut (*(client)).name)) as *mut u8));
 };
}
 };
                    component_match_add(master_dev, match_list, Some(camera_component_compare_dev), ((match_dev) as *mut core::ffi::c_void));
                    start_dev = match_dev;
                }
                put_device(start_dev);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 547
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_check_iommu_faults(mut domain: *mut iommu_domain, mut pf_info: *mut cam_smmu_pf_info) {
    let mut fault_ids: qcom_iommu_fault_ids = { let mut __init: qcom_iommu_fault_ids = core::mem::zeroed();
__init.bid = (0 as u32);
__init.pid = (0 as u32);
__init.mid = (0 as u32);
__init };
    if (qcom_iommu_get_fault_ids(domain, (((&raw mut (fault_ids))) as *mut qcom_iommu_fault_ids))) != 0 {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_check_iommu_faults\0".as_ptr()) as *const u8), (553 as i32), ((b"Cannot get smmu fault ids\0".as_ptr()) as *const u8));
 };
    } else {
        { cam_print_log((3 as i32), (6 as i32), (1 as i32), ((b"cam_check_iommu_faults\0".as_ptr()) as *const u8), (556 as i32), ((b"smmu fault ids bid:%d pid:%d mid:%d\0".as_ptr()) as *const u8), (fault_ids).bid, (fault_ids).pid, (fault_ids).mid);
 };
    }
    (*(pf_info)).bid = (fault_ids).bid;
    (*(pf_info)).pid = (fault_ids).pid;
    (*(pf_info)).mid = (fault_ids).mid;
}

// source line 580
#[inline(always)]
unsafe extern "C" fn cam_subdev_list_cmp(mut entry_1: *mut cam_subdev, mut entry_2: *mut cam_subdev) -> i32 {
    if (((*(entry_1)).close_seq_prior) > ((*(entry_2)).close_seq_prior)) {
        return (1 as i32);
    } else {
        if (((*(entry_1)).close_seq_prior) < ((*(entry_2)).close_seq_prior)) {
            return ((1 as i32)).wrapping_neg();
        } else {
            return (0 as i32);
        }
    }
    0 as i32
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_compat_util_get_dmabuf_va(mut dmabuf: *mut dma_buf, mut vaddr: *mut u64) -> i32 {
    let mut mapping: iosys_map = { let mut __init: iosys_map = core::mem::zeroed();
__init.vaddr_iomem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut error_code: i32 = dma_buf_vmap_unlocked(dmabuf, (((&raw mut (mapping))) as *mut iosys_map));
    if (error_code) != 0 {
        (*(vaddr)) = (0 as u64);
    } else {
        (*(vaddr)) = (if ((((mapping).is_iomem) as i32)) != 0 { (((mapping).vaddr_iomem) as u64) } else { ((iosys_map::__fld_get_vaddr((((&raw mut (mapping))) as *const iosys_map))) as u64) });
        { if core::hint::unlikely((((((debug_mdl) & ((4194304 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (22 as i32), (4 as i32), ((b"cam_compat_util_get_dmabuf_va\0".as_ptr()) as *const u8), (607 as i32), ((b"dmabuf=%p, *vaddr=%p, is_iomem=%d, vaddr_iomem=%p, vaddr=%p\0".as_ptr()) as *const u8), dmabuf, (*(vaddr)), (((mapping).is_iomem) as i32), (mapping).vaddr_iomem, iosys_map::__fld_get_vaddr((((&raw mut (mapping))) as *const iosys_map)));
 };
}
 };
    }
    return error_code;
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_compat_util_put_dmabuf_va(mut dmabuf: *mut dma_buf, mut vaddr: *mut core::ffi::c_void) {
    let mut mapping: iosys_map = { let mut __init: iosys_map = core::mem::zeroed();
iosys_map::__fld_set_vaddr(&raw mut __init, vaddr);
__init.is_iomem = ((0 as i32)) != 0;
__init };
    dma_buf_vunmap_unlocked(dmabuf, (((&raw mut (mapping))) as *mut iosys_map));
}

// source line 672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_compat_dmabuf_map_attach(mut attach: *mut dma_buf_attachment, mut dma_dir: u32) -> *mut sg_table {
    return dma_buf_map_attachment_unlocked(attach, dma_dir);
}

// source line 682
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_compat_dmabuf_unmap_attach(mut attach: *mut dma_buf_attachment, mut table: *mut sg_table, mut dma_dir: u32) {
    dma_buf_unmap_attachment_unlocked(attach, table, dma_dir);
}

// source line 693
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_smmu_util_iommu_custom(mut dev: *mut device, mut discard_start: u64, mut discard_length: u64) {
}

// source line 699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_ordered_list_cmp(mut r#priv: *mut core::ffi::c_void, mut head_1: *const list_head, mut head_2: *const list_head) -> i32 {
    return cam_subdev_list_cmp({ {
}
(((((((head_1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((448 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_subdev) }, { {
}
(((((((head_2) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((448 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_subdev) });
}

// source line 735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_dma_buf_set_name(mut dmabuf: *mut dma_buf, mut name: *const u8) -> i64 {
    return (0 as i64);
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_spi_driver_remove(mut sdev: *mut spi_device) {
    let mut sd: *mut v4l2_subdev = ((spi_get_drvdata(((sdev) as *const spi_device))) as *mut v4l2_subdev);
    let mut e_ctrl: *mut cam_eeprom_ctrl_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_ctrl_t);
    let mut soc_private: *mut cam_eeprom_soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    if (!(!(sd).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_driver_remove\0".as_ptr()) as *const u8), (749 as i32), ((b"Subdevice is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    e_ctrl = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_eeprom_ctrl_t);
    if (!(!(e_ctrl).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_driver_remove\0".as_ptr()) as *const u8), (755 as i32), ((b"eeprom device is NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    mutex_lock((((&raw mut (*(e_ctrl)).eeprom_mutex)) as *mut mutex));
    cam_eeprom_shutdown(e_ctrl);
    mutex_unlock((((&raw mut (*(e_ctrl)).eeprom_mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(e_ctrl)).eeprom_mutex)) as *mut mutex));
    cam_unregister_subdev((((&raw mut (*(e_ctrl)).v4l2_dev_str)) as *mut cam_subdev));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(e_ctrl)).io_master_info).spi_client) as *const core::ffi::c_void)); } } else { { kvfree(((((*(e_ctrl)).io_master_info).spi_client) as *const core::ffi::c_void)); } });
    ((*(e_ctrl)).io_master_info).spi_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_spi_client);
    soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    if !(soc_private).is_null() {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(soc_private)).power_info).gpio_num_info) as *const core::ffi::c_void)); } } else { { kvfree(((((*(soc_private)).power_info).gpio_num_info) as *const core::ffi::c_void)); } });
        ((*(soc_private)).power_info).gpio_num_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_camera_gpio_num_info);
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((soc_private) as *const core::ffi::c_void)); } } else { { kvfree(((soc_private) as *const core::ffi::c_void)); } });
        soc_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_soc_private);
    }
    v4l2_set_subdevdata((((&raw mut ((*(e_ctrl)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((e_ctrl) as *const core::ffi::c_void)); } } else { { kvfree(((e_ctrl) as *const core::ffi::c_void)); } });
}

// source line 778
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_compat_util_get_irq(mut soc_info: *mut cam_hw_soc_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    of_node = (*((*(soc_info)).dev)).of_node;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).irq_count))) { break '__kf_loop_1; }
            rc = of_property_read_string_index(((of_node) as *const device_node), ((b"interrupt-names\0".as_ptr()) as *const u8), i, (((((((&raw mut (*(soc_info)).irq_name)) as *mut *const u8)).wrapping_offset((i) as isize))) as *mut *const u8));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_compat_util_get_irq\0".as_ptr()) as *const u8), (790 as i32), ((b"Failed to get irq names at i = %d rc = %d\0".as_ptr()) as *const u8), i, rc);
 };
                return ((22 as i32)).wrapping_neg();
            }
            (*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize)) = platform_get_irq((*(soc_info)).pdev, ((i) as u32));
            if (((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize))) < ((0 as i32))) {
                rc = (*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset((i) as isize));
                { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_compat_util_get_irq\0".as_ptr()) as *const u8), (798 as i32), ((b"Failed to get irq resource at i = %d rc = %d\0".as_ptr()) as *const u8), i, rc);
 };
                return rc;
            }
        }
    }
    return rc;
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_secure_get_vfe_fd_port_config() -> bool {
    return ((0 as i32)) != 0;
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_subpart_info(mut part_info: *mut u32, mut max_num_cam: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut num_cam: i32 = socinfo_get_part_count((((3 as i32)) as u32));
    if ((((num_cam) as u32)) != (max_num_cam)) {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_get_subpart_info\0".as_ptr()) as *const u8), (894 as i32), ((b"Unsupported number of parts: %d\0".as_ptr()) as *const u8), num_cam);
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = socinfo_get_subpart_info((((3 as i32)) as u32), part_info, ((num_cam) as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_get_subpart_info\0".as_ptr()) as *const u8), (904 as i32), ((b"Failed while getting subpart_info, rc = %d.\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 918
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_iommu_map(mut domain: *mut iommu_domain, mut firmware_start: u64, mut fw_hdl: u64, mut firmware_len: u64, mut prot: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = iommu_map(domain, firmware_start, fw_hdl, firmware_len, prot, (2080 as u32));
    return rc;
}

// source line 944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_iommu_map_sg(mut domain: *mut iommu_domain, mut iova_start: u64, mut sgl: *mut scatterlist, mut orig_nents: u64, mut prot: i32) -> i64 {
    let mut size: i64 = (0 as i64);
    size = iommu_map_sg(domain, iova_start, sgl, ((orig_nents) as u32), prot, (2080 as u32));
    return size;
}

// source line 970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_gpio_counts(mut soc_info: *mut cam_hw_soc_info) -> i16 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut gpio_array_size: i16 = (0 as i16);
    of_node = (*((*(soc_info)).dev)).of_node;
    gpio_array_size = ((of_count_phandle_with_args(((of_node) as *const device_node), ((b"gpios\0".as_ptr()) as *const u8), ((b"#gpio-cells\0".as_ptr()) as *const u8))) as i16);
    return gpio_array_size;
}

// source line 986
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_named_gpio(mut soc_info: *mut cam_hw_soc_info, mut index: i32) -> u16 {
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut gpio_pin: u16 = (0 as u16);
    of_node = (*((*(soc_info)).dev)).of_node;
    gpio_pin = ((of_get_named_gpio(((of_node) as *const device_node), ((b"gpios\0".as_ptr()) as *const u8), index)) as u16);
    return gpio_pin;
}

// source line 1002
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icc_get_path(mut dev: *mut device, mut src_id: i32, mut dst_id: i32, mut path_name: *const u8, mut use_path_name: bool) -> *mut icc_path {
    { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_icc_get_path\0".as_ptr()) as *const u8), (1006 as i32), ((b"Get icc path name: %s src_id:%d dst_id:%d use_path_name:%s\0".as_ptr()) as *const u8), path_name, src_id, dst_id, (if (((use_path_name) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if (!(use_path_name)) {
        { cam_print_log((3 as i32), (17 as i32), (1 as i32), ((b"cam_icc_get_path\0".as_ptr()) as *const u8), (1010 as i32), ((b"Must use path names to get icc path handle\0".as_ptr()) as *const u8));
 };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut icc_path);
    }
    return of_icc_get(dev, path_name);
}

