// ===========================================================================
// LAYER 1: Module Core Logic — cam_icp_v1_core
// Source: qcom/opensource/camera-kernel/drivers/cam_icp/icp_hw/icp_proc/icp_v1_hw/cam_icp_v1_core.c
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
    pub static hfi_icp_v1_ops: hfi_ops = unsafe { { let mut __init: hfi_ops = core::mem::zeroed();
__init.irq_raise = Some(cam_icp_v1_irq_raise);
__init.irq_enable = Some(cam_icp_v1_irq_enable);
__init.iface_addr = Some(cam_icp_v1_iface_addr);
__init } };
}
use __globals::hfi_icp_v1_ops;

// source line 39
unsafe extern "C" fn cam_icp_v1_cpas_vote(mut core_info: *mut cam_icp_v1_device_core_info, mut cpas_vote: *mut cam_icp_cpas_vote) -> i32 {
    if (!(!(core_info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    return cam_icp_proc_cpas_vote((*(core_info)).cpas_handle, cpas_vote);
}

// source line 48
unsafe extern "C" fn cam_icp_v1_download_fw(mut device_priv: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fw_size: u32 = 0 as u32;
    let mut fw_start: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut icp_v1_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut firmware_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_fw_download_failed: {
        rc = (0 as i32);
        fw_start = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        icp_v1_dev = ((device_priv) as *mut cam_hw_info);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
        firmware_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        if (!(!(device_priv).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (60 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_info = (((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info);
        core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
        pdev = (*(soc_info)).pdev;
        rc = of_property_read_string(((((*(pdev)).dev).of_node) as *const device_node), ((b"fw_name\0".as_ptr()) as *const u8), (((&raw mut (firmware_name))) as *mut *const u8));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (71 as i32), ((b"FW image name not found. Use default name: CAMERA_ICP.elf\0".as_ptr()) as *const u8));
 };
            rc = firmware_request_nowarn((((&raw mut (*(core_info)).fw_elf)) as *mut *const firmware), ((b"CAMERA_ICP.elf\0".as_ptr()) as *const u8), (((&raw mut (*(pdev)).dev)) as *mut device));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (75 as i32), ((b"Failed to locate fw: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        } else {
            { cam_print_log((3 as i32), (8 as i32), (3 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (80 as i32), ((b"Downloading firmware %s\0".as_ptr()) as *const u8), firmware_name);
 };
            rc = firmware_request_nowarn((((&raw mut (*(core_info)).fw_elf)) as *mut *const firmware), firmware_name, (((&raw mut (*(pdev)).dev)) as *mut device));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (84 as i32), ((b"Failed to locate fw: %d\0".as_ptr()) as *const u8), rc);
 };
                return rc;
            }
        }
        if (!(!((*(core_info)).fw_elf).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (90 as i32), ((b"Invalid elf size\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fw_download_failed;
        }
        fw_start = (*((*(core_info)).fw_elf)).data;
        rc = cam_icp_validate_fw(fw_start, (((40 as i32)) as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (98 as i32), ((b"fw elf validation failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
        rc = cam_icp_get_fw_size(fw_start, (((&raw mut (fw_size))) as *mut u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (104 as i32), ((b"unable to get fw size\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
        if (((*(core_info)).fw_buf_len) < (((fw_size) as u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (110 as i32), ((b"mismatch in fw size: %u %llu\0".as_ptr()) as *const u8), fw_size, (*(core_info)).fw_buf_len);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_fw_download_failed;
        }
        rc = cam_icp_program_fw(fw_start, (*(core_info)).fw_kva_addr);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_download_fw\0".as_ptr()) as *const u8), (117 as i32), ((b"fw program is failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_fw_download_failed;
        }
    } // label: fw_download_failed
    release_firmware((*(core_info)).fw_elf);
    return rc;
    0 as i32
}

// source line 126
unsafe extern "C" fn cam_icp_v1_fw_dump(mut dump_args: *mut cam_icp_hw_dump_args, mut core_info: *mut cam_icp_v1_device_core_info) -> i32 {
    let mut dest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut src: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut size_required: u64 = 0 as u64;
    let mut hdr: *mut cam_icp_dump_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_dump_header);
    if (((!(!(core_info).is_null()))) || ((!(!(dump_args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_fw_dump\0".as_ptr()) as *const u8), (137 as i32), ((b"invalid params %pK %pK\0".as_ptr()) as *const u8), core_info, dump_args);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(((*(core_info)).fw_kva_addr) != 0))) || ((!(((*(dump_args)).cpu_addr) != 0)))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_fw_dump\0".as_ptr()) as *const u8), (142 as i32), ((b"invalid params %pK, 0x%zx\0".as_ptr()) as *const u8), (*(core_info)).fw_kva_addr, (*(dump_args)).cpu_addr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    size_required = (((*(core_info)).fw_buf_len).wrapping_add((144u64)));
    if (((*(dump_args)).buf_len) <= ((*(dump_args)).offset)) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_v1_fw_dump\0".as_ptr()) as *const u8), (151 as i32), ((b"Dump offset overshoot len %zu offset %zu\0".as_ptr()) as *const u8), (*(dump_args)).buf_len, (*(dump_args)).offset);
 };
        return ((28 as i32)).wrapping_neg();
    }
    if (((((*(dump_args)).buf_len).wrapping_sub((*(dump_args)).offset))) < (size_required)) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_v1_fw_dump\0".as_ptr()) as *const u8), (157 as i32), ((b"Dump buffer exhaust required %llu len %llu\0".as_ptr()) as *const u8), size_required, (*(core_info)).fw_buf_len);
 };
        return ((28 as i32)).wrapping_neg();
    }
    dest = ((((*(dump_args)).cpu_addr) as *mut u8)).wrapping_offset(((*(dump_args)).offset) as isize);
    hdr = ((dest) as *mut cam_icp_dump_header);
    scnprintf((((&raw mut (*(hdr)).tag)) as *mut u8), (((128 as i32)) as u64), ((b"ICP_FW:\0".as_ptr()) as *const u8));
    (*(hdr)).word_size = (((1u64)) as i32);
    (*(hdr)).size = (*(core_info)).fw_buf_len;
    src = (((*(core_info)).fw_kva_addr) as *mut u8);
    dest = (dest).wrapping_offset(((144u64)) as isize);
    memcpy_fromio(((dest) as *mut core::ffi::c_void), ((src) as *const core::ffi::c_void), (*(core_info)).fw_buf_len);
    { let __lp = ((&raw mut (*(dump_args)).offset)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(hdr)).size).wrapping_add((144u64)))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 173
unsafe extern "C" fn cam_icp_v1_fw_mini_dump(mut dump_args: *mut cam_icp_hw_dump_args, mut core_info: *mut cam_icp_v1_device_core_info) -> i32 {
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_fw_mini_dump\0".as_ptr()) as *const u8), (177 as i32), ((b"Invalid param %pK\0".as_ptr()) as *const u8), core_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return cam_icp_proc_mini_dump(dump_args, (*(core_info)).fw_kva_addr, (*(core_info)).fw_buf_len);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_init_hw(mut device_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v1_dev: *mut cam_hw_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut icp_v1_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    let mut cpas_vote: cam_icp_cpas_vote = core::mem::zeroed::<cam_icp_cpas_vote>();
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut send_freq_info: bool = false;
    let mut clk_rate: i32 = 0 as i32;
    '__lbl_error: {
        icp_v1_dev = ((device_priv) as *mut cam_hw_info);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
        rc = (0 as i32);
        if (!(!(device_priv).is_null())) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (198 as i32), ((b"Invalid cam_dev_info\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        soc_info = (((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info);
        core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
        if (((((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null()))))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (207 as i32), ((b"soc_info: %pK core_info: %pK args: %pK\0".as_ptr()) as *const u8), soc_info, core_info, args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        send_freq_info = (*(((args) as *mut bool)));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(icp_v1_dev)).hw_state) == ((((1 as i32)) as u32))) {
            spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
        icp_v1_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
        ((cpas_vote).ahb_vote).r#type = (0 as u32);
        (((cpas_vote).ahb_vote).vote).level = (((2 as i32)) as u32);
        ((cpas_vote).axi_vote).num_paths = (((1 as i32)) as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).path_data_type = (((256 as i32)) as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).transac_type = (0 as u32);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).camnoc_bw = (((40000000 as i32)) as u64);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ab_bw = (((40000000 as i32)) as u64);
        ((*((((&raw mut ((cpas_vote).axi_vote).axi_path)) as *mut cam_cpas_axi_per_path_bw_vote)).wrapping_offset(((0 as i32)) as isize))).mnoc_ib_bw = (((40000000 as i32)) as u64);
        rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (cpas_vote).ahb_vote)) as *mut cam_ahb_vote), (((&raw mut (cpas_vote).axi_vote)) as *mut cam_axi_vote));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (239 as i32), ((b"cpas start failed: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_error;
        }
        (*(core_info)).cpas_start = ((1 as i32)) != 0;
        rc = cam_icp_soc_resources_enable(soc_info);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (246 as i32), ((b"soc enable is failed: %d\0".as_ptr()) as *const u8), rc);
 };
            if (cam_cpas_stop((*(core_info)).cpas_handle)) != 0 {
                { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (248 as i32), ((b"cpas stop is failed\0".as_ptr()) as *const u8));
 };
            } else {
                (*(core_info)).cpas_start = ((0 as i32)) != 0;
            }
        } else {
            { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_init_hw\0".as_ptr()) as *const u8), (252 as i32), ((b"icp_v1_qos %d\0".as_ptr()) as *const u8), (*(icp_v1_soc_info)).qos_val);
 };
}
 };
            if ((*(icp_v1_soc_info)).qos_val) != 0 {
                cam_io_w_mb((*(icp_v1_soc_info)).qos_val, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void));
            }
            if send_freq_info {
                clk_rate = (0 as i32);
                clk_rate = ((cam_wrapper_clk_get_rate((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset(((*(soc_info)).src_clk_idx) as isize)))) as i32);
                hfi_send_freq_info((*(core_info)).hfi_handle, clk_rate);
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(icp_v1_dev)).hw_state = (((1 as i32)) as u32);
        spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
    } // label: error
    return rc;
    0 as i32
}

// source line 274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_deinit_hw(mut device_priv: *mut core::ffi::c_void, mut args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v1_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = (0 as i32);
    let mut send_freq_info: bool = false;
    if (((!(!(device_priv).is_null()))) || ((!(!(args).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_deinit_hw\0".as_ptr()) as *const u8), (286 as i32), ((b"Invalid icp hw info is %s args is %s\0".as_ptr()) as *const u8), (if !(icp_v1_dev).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
        return ((22 as i32)).wrapping_neg();
    }
    send_freq_info = (*(((args) as *mut bool)));
    soc_info = (((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    if (((!(!(soc_info).is_null()))) || ((!(!(core_info).is_null())))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_deinit_hw\0".as_ptr()) as *const u8), (295 as i32), ((b"soc_info = %pK core_info = %pK\0".as_ptr()) as *const u8), soc_info, core_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (((*(icp_v1_dev)).hw_state) == ((0 as u32))) {
        spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
        return (0 as i32);
    }
    spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
    if send_freq_info {
        hfi_send_freq_info((*(core_info)).hfi_handle, (0 as i32));
    }
    rc = cam_icp_soc_resources_disable(soc_info);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_deinit_hw\0".as_ptr()) as *const u8), (312 as i32), ((b"soc disable is failed: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    if (*(core_info)).cpas_start {
        if (cam_cpas_stop((*(core_info)).cpas_handle)) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_deinit_hw\0".as_ptr()) as *const u8), (316 as i32), ((b"cpas stop is failed\0".as_ptr()) as *const u8));
 };
        } else {
            (*(core_info)).cpas_start = ((0 as i32)) != 0;
        }
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (*(icp_v1_dev)).hw_state = (0 as u32);
    spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
    return rc;
}

// source line 328
unsafe extern "C" fn cam_icp_v1_power_resume(mut icp_v1_info: *mut cam_hw_info, mut debug_enabled: bool) -> i32 {
    let mut val: u32 = (((4624 as i32)) as u32);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut icp_v1_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    if (!(!(icp_v1_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_power_resume\0".as_ptr()) as *const u8), (336 as i32), ((b"Invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    base = ((*((((&raw mut ((*(icp_v1_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base;
    soc_info = (((&raw mut (*(icp_v1_info)).soc_info)) as *mut cam_hw_soc_info);
    icp_v1_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
    cam_io_w_mb((((512 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((((16 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    if debug_enabled {
        { let __old = val; let __nv = (__old | ((((4210688 as i32)) as u32))); val = __nv; __nv };
    }
    cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb((*(icp_v1_soc_info)).qos_val, (((base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_power_resume\0".as_ptr()) as *const u8), (355 as i32), ((b"icp_v1 qos-val : 0x%x\0".as_ptr()) as *const u8), cam_io_r_mb((((base) as *mut u8).wrapping_offset(((60 as i32)) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    return (0 as i32);
}

// source line 360
unsafe extern "C" fn cam_icp_v1_power_collapse(mut icp_v1_info: *mut cam_hw_info) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut status: u32 = (0 as u32);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(icp_v1_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_power_collapse\0".as_ptr()) as *const u8), (366 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    base = ((*((((&raw mut ((*(icp_v1_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base;
    if (cam_common_read_poll_timeout((((base) as *mut u8).wrapping_offset(((512 as i32)) as isize) as *mut core::ffi::c_void), (((100 as i32)) as u64), (((10000 as i32)) as u64), (((128 as i32)) as u32), (((128 as i32)) as u32), (((&raw mut (status))) as *mut u32))) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_power_collapse\0".as_ptr()) as *const u8), (383 as i32), ((b"WFI poll timed out: status=0x%08x\0".as_ptr()) as *const u8), status);
 };
        return ((110 as i32)).wrapping_neg();
    }
    val = cam_io_r((((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    { let __old = val; let __nv = (__old & ((((!((528 as i32)))) as u32))); val = __nv; __nv };
    cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 394
unsafe extern "C" fn prepare_boot(mut icp_v1_dev: *mut cam_hw_info, mut args: *mut cam_icp_boot_args) {
    let mut core_info: *mut cam_icp_v1_device_core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    let mut flags: u64 = 0 as u64;
    (*(core_info)).fw_buf = ((*(args)).firmware).iova;
    (*(core_info)).fw_kva_addr = ((*(args)).firmware).kva;
    (*(core_info)).fw_buf_len = ((*(args)).firmware).len;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(core_info)).irq_cb).data = ((*(args)).irq_cb).data;
    ((*(core_info)).irq_cb).cb = ((*(args)).irq_cb).cb;
    spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
}

// source line 410
unsafe extern "C" fn prepare_shutdown(mut icp_v1_dev: *mut cam_hw_info) {
    let mut core_info: *mut cam_icp_v1_device_core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    let mut flags: u64 = 0 as u64;
    (*(core_info)).fw_buf = (0 as u32);
    (*(core_info)).fw_kva_addr = (0 as u64);
    (*(core_info)).fw_buf_len = (0 as u64);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*(core_info)).irq_cb).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(core_info)).irq_cb).cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, bool) -> i32>::None);
    spin_unlock_irqrestore((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock), flags);
}

// source line 425
unsafe extern "C" fn cam_icp_v1_boot(mut icp_v1_dev: *mut cam_hw_info, mut args: *mut cam_icp_boot_args, mut arg_size: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err: {
        if (((!(!(icp_v1_dev).is_null()))) || ((!(!(args).is_null())))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_boot\0".as_ptr()) as *const u8), (433 as i32), ((b"Invalid args: icp_v1_dev=%pK args=%pK\0".as_ptr()) as *const u8), icp_v1_dev, args);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if ((arg_size) != ((48u64))) {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_boot\0".as_ptr()) as *const u8), (438 as i32), ((b"Invalid boot args size\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        prepare_boot(icp_v1_dev, args);
        rc = cam_icp_v1_download_fw(((icp_v1_dev) as *mut core::ffi::c_void));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_boot\0".as_ptr()) as *const u8), (446 as i32), ((b"firmware download failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        rc = cam_icp_v1_power_resume(icp_v1_dev, (*(args)).debug_enabled);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_boot\0".as_ptr()) as *const u8), (452 as i32), ((b"ICP boot failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_err;
        }
        return (0 as i32);
    } // label: err
    prepare_shutdown(icp_v1_dev);
    return rc;
    0 as i32
}

// source line 462
unsafe extern "C" fn cam_icp_v1_shutdown(mut icp_v1_dev: *mut cam_hw_info) -> i32 {
    if (!(!(icp_v1_dev).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_shutdown\0".as_ptr()) as *const u8), (465 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    prepare_shutdown(icp_v1_dev);
    cam_icp_v1_power_collapse(icp_v1_dev);
    return (0 as i32);
}

// source line 474
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut icp_v1_dev: *mut cam_hw_info = ((data) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut irq_status: u32 = (0 as u32);
    let mut recover: bool = ((0 as i32)) != 0;
    if (!(!(data).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_irq\0".as_ptr()) as *const u8), (483 as i32), ((b"Invalid cam_dev_info or query_cap args\0".as_ptr()) as *const u8));
 };
        return (((1 as i32)) as u32);
    }
    spin_lock((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
    if (((*(icp_v1_dev)).hw_state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (2 as i32), ((b"cam_icp_v1_irq\0".as_ptr()) as *const u8), (489 as i32), ((b"ICP HW powered off\0".as_ptr()) as *const u8));
 };
        spin_unlock((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
        return (((1 as i32)) as u32);
    }
    spin_unlock((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
    soc_info = (((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    irq_status = cam_io_r_mb((((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((28 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(irq_status, (((((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((24 as i32)) as isize) as *mut core::ffi::c_void));
    if (((((irq_status) & ((((2 as i32)) as u32)))) != 0) || ((((irq_status) & ((((4 as i32)) as u32)))) != 0)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_icp_v1_irq\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (8 as i32), (1 as i32), ((b"cam_icp_v1_irq\0".as_ptr()) as *const u8), (506 as i32), ((b"watch dog interrupt from ICP\0".as_ptr()) as *const u8));
 };
 };
        recover = ((1 as i32)) != 0;
    }
    spin_lock((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
    if (((*(core_info)).irq_cb).cb).is_some() {
        ((((*(core_info)).irq_cb).cb).unwrap_unchecked())(((*(core_info)).irq_cb).data, recover);
    }
    spin_unlock((((&raw mut (*(icp_v1_dev)).hw_lock)) as *mut spinlock));
    return (((1 as i32)) as u32);
}

// source line 518
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_irq_raise(mut r#priv: *mut core::ffi::c_void) {
    let mut icp_v1_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    if (!(!(icp_v1_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_irq_raise\0".as_ptr()) as *const u8), (523 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_io_w_mb((((1 as i32)) as u32), (((((*((((&raw mut ((*(icp_v1_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((48 as i32)) as isize) as *mut core::ffi::c_void));
}

// source line 532
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_irq_enable(mut r#priv: *mut core::ffi::c_void) {
    let mut icp_v1_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    if (!(!(icp_v1_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_irq_enable\0".as_ptr()) as *const u8), (537 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_io_w_mb((((3 as i32)) as u32), (((((*((((&raw mut ((*(icp_v1_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void));
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_iface_addr(mut r#priv: *mut core::ffi::c_void) -> *mut core::ffi::c_void {
    let mut icp_v1_info: *mut cam_hw_info = ((r#priv) as *mut cam_hw_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(icp_v1_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_iface_addr\0".as_ptr()) as *const u8), (552 as i32), ((b"invalid ICP device info\0".as_ptr()) as *const u8));
 };
        return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
    }
    base = ((*((((&raw mut ((*(icp_v1_info)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((1 as i32)) as isize))).mem_base;
    return (((base) as *mut u8).wrapping_offset(((64 as i32)) as isize) as *mut core::ffi::c_void);
}

// source line 561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_populate_hfi_ops(mut hfi_proc_ops: *mut *const hfi_ops) {
    if (!(!(hfi_proc_ops).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_populate_hfi_ops\0".as_ptr()) as *const u8), (564 as i32), ((b"Invalid hfi ops argument\0".as_ptr()) as *const u8));
 };
        return;
    }
    (*(hfi_proc_ops)) = (((&raw const (hfi_icp_v1_ops))) as *const hfi_ops);
}

// source line 571
unsafe extern "C" fn cam_icp_v1_send_fw_init(mut core_info: *mut cam_icp_v1_device_core_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_send_fw_init\0".as_ptr()) as *const u8), (576 as i32), ((b"Invalid core info is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = hfi_send_system_cmd((*(core_info)).hfi_handle, (((65537 as i32)) as u32), (0 as u64), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_send_fw_init\0".as_ptr()) as *const u8), (583 as i32), ((b"Fail to send sys init command for hfi handle: %d\0".as_ptr()) as *const u8), (*(core_info)).hfi_handle);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 590
unsafe extern "C" fn cam_icp_v1_pc_prep(mut core_info: *mut cam_icp_v1_device_core_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    if (!(!(core_info).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_pc_prep\0".as_ptr()) as *const u8), (595 as i32), ((b"Invalid ICP core info is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = hfi_send_system_cmd((*(core_info)).hfi_handle, (((65538 as i32)) as u32), (0 as u64), (0 as u32));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_pc_prep\0".as_ptr()) as *const u8), (602 as i32), ((b"Fail to send PC collapse command for hfi handle: %d\0".as_ptr()) as *const u8), (*(core_info)).hfi_handle);
 };
        return rc;
    }
    return (0 as i32);
}

// source line 609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_icp_v1_process_cmd(mut device_priv: *mut core::ffi::c_void, mut cmd_type: u32, mut cmd_args: *mut core::ffi::c_void, mut arg_size: u32) -> i32 {
    let mut icp_v1_dev: *mut cam_hw_info = ((device_priv) as *mut cam_hw_info);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut core_info: *mut cam_icp_v1_device_core_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_v1_device_core_info);
    let mut icp_soc_info: *mut cam_icp_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_icp_soc_info);
    let mut rc: i32 = (0 as i32);
    if (!(!(device_priv).is_null())) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (619 as i32), ((b"Invalid arguments\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cmd_type) >= ((((19 as i32)) as u32))) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (624 as i32), ((b"Invalid command : %x\0".as_ptr()) as *const u8), cmd_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(icp_v1_dev)).soc_info)) as *mut cam_hw_soc_info);
    core_info = (((*(icp_v1_dev)).core_info) as *mut cam_icp_v1_device_core_info);
    match ((cmd_type) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_icp_v1_shutdown(((device_priv) as *mut cam_hw_info));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_icp_v1_boot(((device_priv) as *mut cam_hw_info), ((cmd_args) as *mut cam_icp_boot_args), ((arg_size) as u64));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_icp_v1_power_collapse(icp_v1_dev);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_icp_v1_power_resume(icp_v1_dev, (*(((cmd_args) as *mut bool))));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_icp_v1_send_fw_init(core_info);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_icp_v1_pc_prep(core_info);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            {
                let mut cpas_vote: *mut cam_icp_cpas_vote = ((cmd_args) as *mut cam_icp_cpas_vote);
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (654 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                cam_icp_v1_cpas_vote(core_info, cpas_vote);
                break '__kf_sw_1;
            }
        },
        16 => '__kf_sw_1: {
            {
                if (((!(!(core_info).is_null()))) || ((!(!(cmd_args).is_null())))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (665 as i32), ((b"Core info is %s and args is %s\0".as_ptr()) as *const u8), (if !(core_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(cmd_args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((arg_size) as u64)) != ((4u64))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (671 as i32), ((b"Invalid set hfi handle command arg size:%u\0".as_ptr()) as *const u8), arg_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                (*(core_info)).hfi_handle = (*(((cmd_args) as *mut i32)));
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut cpas_vote: *mut cam_icp_cpas_vote = ((cmd_args) as *mut cam_icp_cpas_vote);
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (683 as i32), ((b"cmd args NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((*(core_info)).cpas_start)) {
                    rc = cam_cpas_start((*(core_info)).cpas_handle, (((&raw mut (*(cpas_vote)).ahb_vote)) as *mut cam_ahb_vote), (((&raw mut (*(cpas_vote)).axi_vote)) as *mut cam_axi_vote));
                    (*(core_info)).cpas_start = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            }
        },
        9 => '__kf_sw_1: {
            if (*(core_info)).cpas_start {
                cam_cpas_stop((*(core_info)).cpas_handle);
                (*(core_info)).cpas_start = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            {
                let mut ubwc_cmd: *mut cam_icp_ubwc_cfg_cmd = ((cmd_args) as *mut cam_icp_ubwc_cfg_cmd);
                let mut ubwc_proc_cmd: cam_icp_proc_ubwc_cfg_cmd = core::mem::zeroed::<cam_icp_proc_ubwc_cfg_cmd>();
                icp_soc_info = (((*(soc_info)).soc_private) as *mut cam_icp_soc_info);
                if (!(!(icp_soc_info).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (708 as i32), ((b"ICP private soc info is NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(!(cmd_args).is_null())) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (713 as i32), ((b"Invalid ubwc cmd args is NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((arg_size) as u64)) != ((8u64))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (718 as i32), ((b"Invalid ubwc cmd size:%u\0".as_ptr()) as *const u8), arg_size);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if (*(icp_soc_info)).is_ubwc_cfg {
                    rc = hfi_cmd_ubwc_config((*(core_info)).hfi_handle, (((&raw mut ((*(icp_soc_info)).uconfig).ubwc_cfg)) as *mut u32));
                } else {
                    (ubwc_proc_cmd).ubwc_cfg = (((&raw mut ((*(icp_soc_info)).uconfig).ubwc_cfg_ext)) as *mut cam_icp_ubwc_cfg);
                    rc = cam_icp_proc_ubwc_configure((((&raw mut (ubwc_proc_cmd))) as *mut cam_icp_proc_ubwc_cfg_cmd), (*(ubwc_cmd)).disable_ubwc_comp, (*(core_info)).hfi_handle);
                }
                break '__kf_sw_1;
            }
        },
        12 => '__kf_sw_1: {
            {
                let mut clk_level: i32 = (0 as i32);
                let mut ahb_vote: cam_ahb_vote = core::mem::zeroed::<cam_ahb_vote>();
                if (((!(!(cmd_args).is_null()))) || ((!(!(core_info).is_null())))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (738 as i32), ((b"Invalid args: core info is %s cmd args is %s\0".as_ptr()) as *const u8), (if !(core_info).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }), (if !(cmd_args).is_null() { ((b"Non-NULL\0".as_ptr()) as *mut u8) } else { ((b"NULL\0".as_ptr()) as *mut u8) }));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((((arg_size) as u64)) != ((4u64))) {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (743 as i32), ((b"Invalid icp clock update command\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                clk_level = (*(((cmd_args) as *mut i32)));
                { if core::hint::unlikely((((((debug_mdl) & ((256 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (8 as i32), (4 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (749 as i32), ((b"Update ICP clock to level [%d]\0".as_ptr()) as *const u8), clk_level);
 };
}
 };
                rc = cam_icp_soc_update_clk_rate(soc_info, clk_level, (*(core_info)).hfi_handle);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_icp_v1_process_cmd\0".as_ptr()) as *const u8), (754 as i32), ((b"Failed to update clk to level: %d rc: %d\0".as_ptr()) as *const u8), clk_level, rc);
 };
                }
                (ahb_vote).r#type = (0 as u32);
                ((ahb_vote).vote).level = ((clk_level) as u32);
                cam_cpas_update_ahb_vote((*(core_info)).cpas_handle, (((&raw mut (ahb_vote))) as *mut cam_ahb_vote));
                break '__kf_sw_1;
            }
        },
        13 => '__kf_sw_1: {
            {
                let mut dump_args: *mut cam_icp_hw_dump_args = ((cmd_args) as *mut cam_icp_hw_dump_args);
                rc = cam_icp_v1_fw_dump(dump_args, core_info);
                break '__kf_sw_1;
            }
        },
        14 => '__kf_sw_1: {
            {
                let mut dump_args: *mut cam_icp_hw_dump_args = ((cmd_args) as *mut cam_icp_hw_dump_args);
                rc = cam_icp_v1_fw_mini_dump(dump_args, core_info);
                break '__kf_sw_1;
            }
        },
        15 => '__kf_sw_1: {
            {
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rc;
}

