// ===========================================================================
// LAYER 1: Module Core Logic — cam_eeprom_soc
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_eeprom/cam_eeprom_soc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_spi_parse_of(mut spi_dev: *mut cam_sensor_spi_client) -> i32 {
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    let mut tmp: [u32; 5] = core::mem::zeroed::<[u32; 5]>();
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-read\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).read).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (36 as i32), ((b"Failed to get read data\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-readseq\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).read_seq).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_seq).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_seq).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_seq).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_seq).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (45 as i32), ((b"Failed to get readseq data\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-queryid\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).query_id).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).query_id).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).query_id).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).query_id).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).query_id).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (54 as i32), ((b"Failed to get queryid data\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-pprog\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).page_program).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).page_program).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).page_program).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).page_program).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).page_program).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (63 as i32), ((b"Failed to get page program data\0".as_ptr()) as *const u8));
 };
        return ((14 as i32)).wrapping_neg();
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-wenable\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).write_enable).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).write_enable).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).write_enable).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).write_enable).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).write_enable).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (72 as i32), ((b"Failed to get write enable data\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-readst\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).read_status).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_status).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_status).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_status).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).read_status).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (81 as i32), ((b"Failed to get readdst data\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"spiop-erase\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((5 as i32)) as u64));
    if (!((rc) != 0)) {
        {
            (((*(spi_dev)).cmd_tbl).erase).opcode = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).erase).addr_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).erase).dummy_len = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((2 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).erase).delay_intv = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((3 as i32)) as isize))) as u8);
            (((*(spi_dev)).cmd_tbl).erase).delay_count = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((4 as i32)) as isize))) as u8);
        }
    } else {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (90 as i32), ((b"Failed to get erase data\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    rc = of_property_read_u32_array(((((*((*(spi_dev)).spi_master)).dev).of_node) as *const device_node), ((b"eeprom-id\0".as_ptr()) as *const u8), (((&raw mut (tmp))) as *mut u32), (((2 as i32)) as u64));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_spi_parse_of\0".as_ptr()) as *const u8), (97 as i32), ((b"Failed to get eeprom id\0".as_ptr()) as *const u8));
 };
        return rc;
    }
    (*(spi_dev)).mfr_id0 = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u8);
    (*(spi_dev)).device_id0 = (((*((((&raw mut (tmp))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u8);
    return (0 as i32);
}

// source line 116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_parse_dt_memory_map(mut node: *mut device_node, mut data: *mut cam_eeprom_memory_block_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut property: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut count: u32 = 0 as u32;
    let mut map: *mut cam_eeprom_memory_map_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_eeprom_memory_map_t);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ERROR: {
        rc = (0 as i32);
        count = (((8 as i32)) as u32);
        snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"num-blocks\0".as_ptr()) as *const u8));
        rc = of_property_read_u32(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((&raw mut (*(data)).num_map)) as *mut u32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (128 as i32), ((b"failed: num-blocks not available rc %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        map = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((100u64)).wrapping_mul((((*(data)).num_map) as u64))));
    {
    }
} else {
    _res = vzalloc_noprof((((100u64)).wrapping_mul((((*(data)).num_map) as u64))));
}
_res } }) as *mut cam_eeprom_memory_map_t);
        if (!(!(map).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            return rc;
        }
        (*(data)).map = map;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(data)).num_map))) { break '__kf_loop_1; }
                snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"page%d\0".as_ptr()) as *const u8), i);
                rc = of_property_read_u32_array(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((((&raw mut ((*(map).wrapping_offset((i) as isize))).page)) as *mut cam_eeprom_map_t)) as *mut u32), ((count) as u64));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (145 as i32), ((b"failed: page not available rc %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_ERROR;
                }
                snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"pageen%d\0".as_ptr()) as *const u8), i);
                rc = of_property_read_u32_array(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((((&raw mut ((*(map).wrapping_offset((i) as isize))).pageen)) as *mut cam_eeprom_map_t)) as *mut u32), ((count) as u64));
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (153 as i32), ((b"pageen not needed\0".as_ptr()) as *const u8));
 };
}
 };
                }
                snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"saddr%d\0".as_ptr()) as *const u8), i);
                rc = of_property_read_u32_array(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((&raw mut ((*(map).wrapping_offset((i) as isize))).saddr)) as *mut u32), (((1 as i32)) as u64));
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (159 as i32), ((b"saddr not needed - block %d\0".as_ptr()) as *const u8), i);
 };
}
 };
                }
                snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"poll%d\0".as_ptr()) as *const u8), i);
                rc = of_property_read_u32_array(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((((&raw mut ((*(map).wrapping_offset((i) as isize))).poll)) as *mut cam_eeprom_map_t)) as *mut u32), ((count) as u64));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (166 as i32), ((b"failed: poll not available rc %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_ERROR;
                }
                snprintf((((&raw mut (property))) as *mut u8), (((32 as i32)) as u64), ((b"mem%d\0".as_ptr()) as *const u8), i);
                rc = of_property_read_u32_array(((node) as *const device_node), (((((&raw mut (property))) as *mut u8)) as *const u8), (((((&raw mut ((*(map).wrapping_offset((i) as isize))).mem)) as *mut cam_eeprom_map_t)) as *mut u32), ((count) as u64));
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt_memory_map\0".as_ptr()) as *const u8), (175 as i32), ((b"failed: mem not available rc %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__lbl_ERROR;
                }
                { let __lp = ((&raw mut (*(data)).num_data)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(map).wrapping_offset((i) as isize))).mem).valid_size); *__lp = __nv; __nv };
            }
        }
        (*(data)).mapdata = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((((*(data)).num_data) as u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((((*(data)).num_data) as u64));
}
_res__1 } }) as *mut u8);
        if (!(!((*(data)).mapdata).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_ERROR;
        }
        return rc;
    } // label: ERROR
    vfree((((*(data)).map) as *const core::ffi::c_void));
    memset(((data) as *mut core::ffi::c_void), (0 as i32), (32u64));
    return rc;
    0 as i32
}

// source line 199
unsafe extern "C" fn cam_eeprom_get_dt_data(mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut soc_private: *mut cam_eeprom_soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    let mut power_info: *mut cam_sensor_power_ctrl_t = (((&raw mut (*(soc_private)).power_info)) as *mut cam_sensor_power_ctrl_t);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    of_node = (*((*(soc_info)).dev)).of_node;
    if (((((*(e_ctrl)).userspace_probe) as i32)) == ((0 as i32))) {
        rc = cam_get_dt_power_setting_data(of_node, soc_info, power_info);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dt_data\0".as_ptr()) as *const u8), (214 as i32), ((b"failed in getting power settings\0".as_ptr()) as *const u8));
 };
            return rc;
        }
    }
    if (!(!((*(soc_info)).gpio_data).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (3 as i32), ((b"cam_eeprom_get_dt_data\0".as_ptr()) as *const u8), (220 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
        return (0 as i32);
    }
    if (!(((*((*(soc_info)).gpio_data)).cam_gpio_common_tbl_size) != 0)) {
        { cam_print_log((3 as i32), (16 as i32), (3 as i32), ((b"cam_eeprom_get_dt_data\0".as_ptr()) as *const u8), (225 as i32), ((b"No GPIO found\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_sensor_util_init_gpio_pin_tbl(soc_info, (((&raw mut (*(power_info)).gpio_num_info)) as *mut *mut msm_camera_gpio_num_info));
    if ((((rc) < ((0 as i32)))) || ((!(!((*(power_info)).gpio_num_info).is_null())))) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_get_dt_data\0".as_ptr()) as *const u8), (232 as i32), ((b"No/Error EEPROM GPIOs\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 245
unsafe extern "C" fn cam_eeprom_cmm_dts(mut eb_info: *mut cam_eeprom_soc_private, mut of_node: *mut device_node) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cmm_data: *mut cam_eeprom_cmm_t = (((&raw mut (*(eb_info)).cmm_data)) as *mut cam_eeprom_cmm_t);
    (*(cmm_data)).cmm_support = ((of_property_read_bool(((of_node) as *const device_node), ((b"cmm-data-support\0".as_ptr()) as *const u8))) as u32);
    if (!(((*(cmm_data)).cmm_support) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_cmm_dts\0".as_ptr()) as *const u8), (254 as i32), ((b"No cmm support\0".as_ptr()) as *const u8));
 };
}
 };
        return (0 as i32);
    }
    (*(cmm_data)).cmm_compression = ((of_property_read_bool(((of_node) as *const device_node), ((b"cmm-data-compressed\0".as_ptr()) as *const u8))) as u32);
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"cmm-data-offset\0".as_ptr()) as *const u8), (((&raw mut (*(cmm_data)).cmm_offset)) as *mut u32));
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_cmm_dts\0".as_ptr()) as *const u8), (264 as i32), ((b"No MM offset data rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    rc = of_property_read_u32(((of_node) as *const device_node), ((b"cmm-data-size\0".as_ptr()) as *const u8), (((&raw mut (*(cmm_data)).cmm_size)) as *mut u32));
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_cmm_dts\0".as_ptr()) as *const u8), (269 as i32), ((b"No MM size data rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_cmm_dts\0".as_ptr()) as *const u8), (273 as i32), ((b"cmm_compr %d, cmm_offset %d, cmm_size %d\0".as_ptr()) as *const u8), (*(cmm_data)).cmm_compression, (*(cmm_data)).cmm_offset, (*(cmm_data)).cmm_size);
 };
}
 };
    return (0 as i32);
}

// source line 283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_eeprom_parse_dt(mut e_ctrl: *mut cam_eeprom_ctrl_t) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(e_ctrl)).soc_info)) as *mut cam_hw_soc_info);
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut of_parent: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut soc_private: *mut cam_eeprom_soc_private = ((((*(e_ctrl)).soc_info).soc_private) as *mut cam_eeprom_soc_private);
    let mut temp: u32 = 0 as u32;
    if (!(!((*(soc_info)).dev).is_null())) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (294 as i32), ((b"Dev is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(e_ctrl)).is_multimodule_mode = (0 as u16);
    rc = cam_soc_util_get_dt_properties(soc_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (302 as i32), ((b"Failed to read DT properties rc : %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    of_node = (*((*(soc_info)).dev)).of_node;
    rc = ((of_property_read_bool(((of_node) as *const device_node), ((b"i3c-target\0".as_ptr()) as *const u8))) as i32);
    if (rc) != 0 {
        (*(e_ctrl)).is_i3c_device = ((1 as i32)) != 0;
        ((*(e_ctrl)).io_master_info).master_type = (4 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (314 as i32), ((b"I3C Target: %s\0".as_ptr()) as *const u8), (if ((((*(e_ctrl)).is_i3c_device) as i32)) != 0 { ((b"Y\0".as_ptr()) as *mut u8) } else { ((b"N\0".as_ptr()) as *mut u8) }));
 };
}
 };
    if of_property_read_bool(((of_node) as *const device_node), ((b"multimodule-support\0".as_ptr()) as *const u8)) {
        { if core::hint::unlikely((((((debug_mdl) & ((131072 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (17 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (317 as i32), ((b"Multi Module is Supported\0".as_ptr()) as *const u8));
 };
}
 };
        (*(e_ctrl)).is_multimodule_mode = (((1 as i32)) as u16);
    }
    rc = of_property_read_string(((of_node) as *const device_node), ((b"eeprom-name\0".as_ptr()) as *const u8), (((&raw mut (*(soc_private)).eeprom_name)) as *mut *const u8));
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (324 as i32), ((b"kernel probe is not enabled\0".as_ptr()) as *const u8));
 };
}
 };
        (*(e_ctrl)).userspace_probe = ((1 as i32)) != 0;
    }
    if ((((*(e_ctrl)).io_master_info).master_type) == ((1 as i32))) {
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"cci-master\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).cci_i2c_master)) as *mut u32));
        if ((((rc) < ((0 as i32)))) || ((((*(e_ctrl)).cci_i2c_master) >= ((((2 as i32)) as u32))))) {
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (332 as i32), ((b"failed rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
            rc = ((14 as i32)).wrapping_neg();
            return rc;
        }
        of_parent = of_get_parent(((of_node) as *const device_node));
        if ((of_property_read_u32(((of_parent) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(e_ctrl)).cci_num)) as *mut u32))) < ((0 as i32))) {
            (*(e_ctrl)).cci_num = (0 as u32);
        }
        (*(((*(e_ctrl)).io_master_info).cci_client)).cci_device = (((*(e_ctrl)).cci_num) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (344 as i32), ((b"cci-index %d\0".as_ptr()) as *const u8), (*(e_ctrl)).cci_num, rc);
 };
}
 };
    }
    if ((((*(e_ctrl)).io_master_info).master_type) == ((3 as i32))) {
        rc = cam_eeprom_cmm_dts(soc_private, (*((*(soc_info)).dev)).of_node);
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (350 as i32), ((b"MM data not available rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
        }
    }
    rc = cam_eeprom_get_dt_data(e_ctrl);
    if ((rc) < ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (355 as i32), ((b"failed: eeprom get dt data rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    }
    if (((((((*(e_ctrl)).userspace_probe) as i32)) == ((0 as i32)))) && (((((*(e_ctrl)).io_master_info).master_type) != ((3 as i32))))) {
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"slave-addr\0".as_ptr()) as *const u8), (((&raw mut (temp))) as *mut u32));
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (361 as i32), ((b"failed: no slave-addr rc %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
        }
        ((*(soc_private)).i2c_info).slave_addr = ((temp) as u16);
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"i2c-freq-mode\0".as_ptr()) as *const u8), (((&raw mut (temp))) as *mut u32));
        ((*(soc_private)).i2c_info).i2c_freq_mode = ((temp) as u8);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (369 as i32), ((b"i2c-freq-mode read fail %d\0".as_ptr()) as *const u8), rc);
 };
            ((*(soc_private)).i2c_info).i2c_freq_mode = (0 as u8);
        }
        if ((((((*(soc_private)).i2c_info).i2c_freq_mode) as i32)) >= ((4 as i32))) {
            { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (374 as i32), ((b"invalid i2c_freq_mode = %d\0".as_ptr()) as *const u8), ((((*(soc_private)).i2c_info).i2c_freq_mode) as i32));
 };
            ((*(soc_private)).i2c_info).i2c_freq_mode = (0 as u8);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (378 as i32), ((b"slave-addr = 0x%X\0".as_ptr()) as *const u8), ((((*(soc_private)).i2c_info).slave_addr) as i32));
 };
}
 };
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_clk))) { break '__kf_loop_1; }
            (*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize)) = devm_clk_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if __kforge_is_err((((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (386 as i32), ((b"get failed for %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                rc = ((2 as i32)).wrapping_neg();
                return rc;
            } else {
                if (!(!((*((((&raw mut (*(soc_info)).clk)) as *mut *mut clk)).wrapping_offset((i) as isize))).is_null())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (391 as i32), ((b"%s handle is NULL skip get\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).clk_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
                    continue '__kf_loop_1;
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(soc_info)).num_rgltr))) { break '__kf_loop_2; }
            (*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize)) = devm_regulator_get((*(soc_info)).dev, (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
            if IS_ERR_OR_NULL((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void)) {
                rc = ((__kforge_ptr_err((((*((((&raw mut (*(soc_info)).rgltr)) as *mut *mut regulator)).wrapping_offset((i) as isize))) as *const core::ffi::c_void))) as i32);
                rc = (if (rc) != 0 { rc } else { ((22 as i32)).wrapping_neg() });
                { cam_print_log((3 as i32), (16 as i32), (1 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (404 as i32), ((b"get failed for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
                return rc;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((65536 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (16 as i32), (4 as i32), ((b"cam_eeprom_parse_dt\0".as_ptr()) as *const u8), (408 as i32), ((b"get for regulator %s\0".as_ptr()) as *const u8), (*((((&raw mut (*(soc_info)).rgltr_name)) as *mut *const u8)).wrapping_offset((i) as isize)));
 };
}
 };
        }
    }
    cam_sensor_utils_parse_pm_ctrl_flag(of_node, (((&raw mut (*(e_ctrl)).io_master_info)) as *mut camera_io_master));
    return rc;
}

