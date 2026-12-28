// ===========================================================================
// LAYER 1: Module Core Logic — dsi_pll
// Source: qcom/opensource/display-drivers/msm/dsi/dsi_pll.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 18
unsafe extern "C" fn dsi_pll_clock_register(mut pdev: *mut platform_device, mut pll_res: *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = 0 as i32;
    match (((*(pll_res)).pll_revision) as i128) {
        2 => '__kf_sw_1: {
            rc = dsi_pll_clock_register_5nm(pdev, pll_res);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = dsi_pll_clock_register_4nm(pdev, pll_res);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            rc = dsi_pll_clock_register_3nm(pdev, pll_res);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: clock register failed rc=%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
    }
    return rc;
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_program_slave(mut pll_res: *mut dsi_pll_resource, mut skip_op: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    match (((*(pll_res)).pll_revision) as i128) {
        2 => '__kf_sw_1: {
            rc = dsi_pll_5nm_program_slave(pll_res, skip_op);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = dsi_pll_4nm_program_slave(pll_res, skip_op);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: %s failed rc=%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((b"dsi_pll_program_slave\0".as_ptr()) as *const u8), rc);
    }
    return rc;
}

// source line 66
#[inline(always)]
unsafe extern "C" fn dsi_pll_get_ioresources(mut pdev: *mut platform_device, mut regmap: *mut *mut core::ffi::c_void, mut resource_name: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rsc: *mut resource = platform_get_resource_byname(pdev, (((512 as i32)) as u32), ((resource_name) as *const u8));
    if !(rsc).is_null() {
        if (!(!(regmap).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(regmap)) = devm_ioremap((((&raw mut (*(pdev)).dev)) as *mut device), (*(rsc)).start, resource_size(((rsc) as *const resource)));
        if (!(!((*(regmap))).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 84
unsafe extern "C" fn dsi_pll_free_bootmem(mut mem_addr: u32, mut size: u32) {
    let mut pfn_start: u64 = 0 as u64;
    let mut pfn_end: u64 = 0 as u64;
    let mut pfn_idx: u64 = 0 as u64;
    pfn_start = ((((mem_addr) >> (((12 as i32)) as u32))) as u64);
    pfn_end = ((((((mem_addr).wrapping_add(size))) >> (((12 as i32)) as u32))) as u64);
    {
        pfn_idx = pfn_start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pfn_idx; let __nv = (__old).wrapping_add(1); pfn_idx = __nv; __old }; }
            if !(((pfn_idx) < (pfn_end))) { break '__kf_loop_1; }
            free_reserved_page((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())).wrapping_offset((pfn_idx) as isize));
        }
    }
}

// source line 94
unsafe extern "C" fn dsi_pll_parse_dfps(mut pdev: *mut platform_device, mut pll_res: *mut dsi_pll_resource) {
    let mut pnode: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut addr: *const u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u32);
    let mut trim_codes: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut size: u64 = 0 as u64;
    let mut offsets: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_node_err: {
        '__lbl_mem_err: {
            pnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            trim_codes = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            pnode = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
            if IS_ERR_OR_NULL(((pnode) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: of_parse_phandle failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                break '__lbl_node_err;
            }
            addr = of_get_address(pnode, (0 as i32), (((&raw mut (size))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
            if (!(!(addr).is_null())) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: failed to parse the dfps memory address\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                break '__lbl_node_err;
            }
            (*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((of_read_ulong(addr, (2 as i32))) as u32);
            (*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((size) as u32);
            trim_codes = memremap((((*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64), (((*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64), (((1 as i32)) as u64));
            if (!(!(trim_codes).is_null())) {
                break '__lbl_mem_err;
            }
            (*(pll_res)).dfps = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((324u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((324u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dfps_info);
            if IS_ERR_OR_NULL((((*(pll_res)).dfps) as *const core::ffi::c_void)) {
                drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll_res->dfps allocate failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                break '__lbl_mem_err;
            }
            memcpy_fromio((((*(pll_res)).dfps) as *mut core::ffi::c_void), ((trim_codes) as *const core::ffi::c_void), (324u64));
        } // label: mem_err
        if !(trim_codes).is_null() {
            memunmap(trim_codes);
        }
        dsi_pll_free_bootmem((*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (offsets))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
    } // label: node_err
    if !(pnode).is_null() {
        of_node_put(pnode);
    }
}

// source line 145
unsafe extern "C" fn dsi_pll_parse_dfps_from_dt(mut pdev: *mut platform_device, mut pll_res: *mut dsi_pll_resource) -> i32 {
    let mut property_len: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut code_size: u32 = 0 as u32;
    let mut vco_rate_cnt: u32 = 0 as u32;
    let mut pnode: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut pll_codes_info: *mut pll_codes_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pll_codes_info);
    let mut code_entry: *mut pll_codes_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pll_codes_entry);
    let mut codes_dfps: *mut dfps_codes_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfps_codes_info);
    let mut header: pll_codes_header = core::mem::zeroed::<pll_codes_header>();
    let mut __y: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        property_len = (0 as i32);
        rc = (0 as i32);
        i = (0 as u32);
        code_size = (0 as u32);
        vco_rate_cnt = (0 as u32);
        pnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        pll_codes_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pll_codes_info);
        code_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pll_codes_entry);
        codes_dfps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfps_codes_info);
        header = core::mem::zeroed::<pll_codes_header>();
        pnode = of_parse_phandle(((((*(pdev)).dev).of_node) as *const device_node), ((b"pll_codes_region\0".as_ptr()) as *const u8), (0 as i32));
        if IS_ERR_OR_NULL(((pnode) as *const core::ffi::c_void)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: of_parse_phandle failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            pnode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        of_get_property(((pnode) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((&raw mut (property_len))) as *mut i32));
        if ((property_len) <= ((0 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: invalid property length\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = of_property_read_u32_array(((pnode) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), (((((&raw mut (header))) as *mut pll_codes_header)) as *mut u32), (2 as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: fail to get pll_codes data header\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            break '__lbl_err;
        }
        if ((((pll_codes_header::__fld_get_magic_id((((&raw mut (header))) as *const pll_codes_header))) as i32)) != ((22083 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll codes magic id not match\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (((((header).version) as i32)) < ((1 as i32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: unsupported pll trim codes version:%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((header).version) as i32));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((((pll_codes_header::__fld_get_size((((&raw mut (header))) as *const pll_codes_header))) as u64)) < ((10u64))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: invalid header size:%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((pll_codes_header::__fld_get_size((((&raw mut (header))) as *const pll_codes_header))) as i32));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if ((((pll_codes_header::__fld_get_size((((&raw mut (header))) as *const pll_codes_header))) as u64)) == ((10u64))) {
            { {
}
_printk(((b"\x014[drm] [msm-dsi-warn]: DSI_PLL_%d: zero entry detected\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (((((((((header).num_entries) as u64)).wrapping_mul((14u64)))).wrapping_add((10u64)))) != (((pll_codes_header::__fld_get_size((((&raw mut (header))) as *const pll_codes_header))) as u64))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: num_entries not match with size\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        code_size = (({ let mut __y: i32 = (4 as i32);
(({ let __a: i32 = ((((pll_codes_header::__fld_get_size((((&raw mut (header))) as *const pll_codes_header))) as i32)).wrapping_add(((__y).wrapping_sub((1 as i32))))); let __b: i32 = __y; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
        if ((code_size) > (((property_len) as u32))) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll code bigger than node space\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        pll_codes_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((code_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((code_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut pll_codes_info);
        if IS_ERR_OR_NULL(((pll_codes_info) as *const core::ffi::c_void)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: fail to alloc memory for pll codes\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        rc = of_property_read_u32_array(((pnode) as *const device_node), ((b"reg\0".as_ptr()) as *const u8), ((pll_codes_info) as *mut u32), (({ let __a: u32 = code_size; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64));
        if (rc) != 0 {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: fail to get pll_codes data\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            break '__lbl_err;
        }
        (*(pll_res)).dfps = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((324u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((324u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut dfps_info);
        if IS_ERR_OR_NULL((((*(pll_res)).dfps) as *const core::ffi::c_void)) {
            drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: pll_res->dfps allocate failed\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        code_entry = ((((pll_codes_info::__fld_ptr_pll_code_data(((pll_codes_info) as *mut pll_codes_info))) as *mut *mut pll_codes_entry)) as *mut pll_codes_entry);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((header).num_entries) as u32)))) { break '__kf_loop_1; }
                if ((((((*(code_entry).wrapping_offset((i) as isize))).device_id) as u32)) == ((*(pll_res)).index)) {
                    codes_dfps = (((((((&raw mut (*((*(pll_res)).dfps)).codes_dfps)) as *mut dfps_codes_info)).wrapping_offset((vco_rate_cnt) as isize))) as *mut dfps_codes_info);
                    (*(codes_dfps)).is_valid = (((1 as i32)) as u32);
                    (*(codes_dfps)).clk_rate = pll_codes_entry::__fld_get_vco_rate(((((code_entry).wrapping_offset((i) as isize))) as *const pll_codes_entry));
                    ((*(codes_dfps)).pll_codes).pll_codes_1 = (((*((((&raw mut ((*(code_entry).wrapping_offset((i) as isize))).pll_codes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
                    ((*(codes_dfps)).pll_codes).pll_codes_2 = (((*((((&raw mut ((*(code_entry).wrapping_offset((i) as isize))).pll_codes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32);
                    ((*(codes_dfps)).pll_codes).pll_codes_3 = (((*((((&raw mut ((*(code_entry).wrapping_offset((i) as isize))).pll_codes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32);
                    { let __old = vco_rate_cnt; let __nv = (__old).wrapping_add(1); vco_rate_cnt = __nv; __old };
                }
                if ((vco_rate_cnt) >= ((((16 as i32)) as u32))) {
                    break '__kf_loop_1;
                }
            }
        }
        (*((*(pll_res)).dfps)).vco_rate_cnt = vco_rate_cnt;
    } // label: err
    kfree(((pll_codes_info) as *const core::ffi::c_void));
    if !(pnode).is_null() {
        of_node_put(pnode);
    }
    return rc;
    0 as i32
}

// source line 270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_init(mut pdev: *mut platform_device, mut pll: *mut *mut dsi_pll_resource) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut label: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pll_res: *mut dsi_pll_resource = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_pll_resource);
    if (!(!(((*(pdev)).dev).of_node).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid DSI PHY node\n\0".as_ptr()) as *const u8), ((b"dsi_pll_init\0".as_ptr()) as *const u8)) };
        return ((524 as i32)).wrapping_neg();
    }
    pll_res = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (184u64), (3264 as u32))) as *mut dsi_pll_resource);
    if (!(!(pll_res).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(pll)) = pll_res;
    label = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"pll-label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
    if (!(!(label).is_null())) {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: DSI pll label not specified\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return (0 as i32);
    }
    drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: DSI pll label = %s\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), label);
    if (!((strcmp(label, ((b"dsi_pll_3nm\0".as_ptr()) as *const u8))) != 0)) {
        (*(pll_res)).pll_revision = (0 as u32);
    } else {
        if (!((strcmp(label, ((b"dsi_pll_4nm\0".as_ptr()) as *const u8))) != 0)) {
            (*(pll_res)).pll_revision = (((1 as i32)) as u32);
        } else {
            if (!((strcmp(label, ((b"dsi_pll_5nm\0".as_ptr()) as *const u8))) != 0)) {
                (*(pll_res)).pll_revision = (((2 as i32)) as u32);
            } else {
                return ((524 as i32)).wrapping_neg();
            }
        }
    }
    rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"cell-index\0".as_ptr()) as *const u8), (((&raw mut (*(pll_res)).index)) as *mut u32));
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: Unable to get the cell-index rc=%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        (*(pll_res)).index = (0 as u32);
    }
    (*(pll_res)).ssc_en = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-pll-ssc-en\0".as_ptr()) as *const u8));
    if (*(pll_res)).ssc_en {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: PLL SSC enabled\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ssc-frequency-hz\0".as_ptr()) as *const u8), (((&raw mut (*(pll_res)).ssc_freq)) as *mut u32));
        rc = of_property_read_u32(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,ssc-ppm\0".as_ptr()) as *const u8), (((&raw mut (*(pll_res)).ssc_ppm)) as *mut u32));
        (*(pll_res)).ssc_center = ((0 as i32)) != 0;
        label = ((of_get_property(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-pll-ssc-mode\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
        if ((!(label).is_null()) && ((!((strcmp(label, ((b"center-spread\0".as_ptr()) as *const u8))) != 0)))) {
            (*(pll_res)).ssc_center = ((1 as i32)) != 0;
        }
    }
    (*(pll_res)).phy_pll_bypass = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-phy-pll-bypass\0".as_ptr()) as *const u8));
    if (dsi_pll_get_ioresources(pdev, (((&raw mut (*(pll_res)).pll_base)) as *mut *mut core::ffi::c_void), ((b"pll_base\0".as_ptr()) as *mut u8))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: Unable to remap pll base resources\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((12 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016%s: PLL base=%p\n\0".as_ptr()) as *const u8), ((b"dsi_pll_init\0".as_ptr()) as *const u8), (*(pll_res)).pll_base) };
    if (dsi_pll_get_ioresources(pdev, (((&raw mut (*(pll_res)).phy_base)) as *mut *mut core::ffi::c_void), ((b"dsi_phy\0".as_ptr()) as *mut u8))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: Unable to remap pll phy base resources\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((12 as i32)).wrapping_neg();
    }
    if (dsi_pll_get_ioresources(pdev, (((&raw mut (*(pll_res)).dyn_pll_base)) as *mut *mut core::ffi::c_void), ((b"dyn_refresh_base\0".as_ptr()) as *mut u8))) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: Unable to remap dynamic pll base resources\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return ((12 as i32)).wrapping_neg();
    }
    if (dsi_pll_get_ioresources(pdev, (((&raw mut (*(pll_res)).gdsc_base)) as *mut *mut core::ffi::c_void), ((b"gdsc_base\0".as_ptr()) as *mut u8))) != 0 {
        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dsi-debug]: DSI_PLL_%d: Unable to remap gdsc base resources\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
    }
    (*(pll_res)).in_trusted_vm = of_property_read_bool(((((*(pdev)).dev).of_node) as *const device_node), ((b"qcom,dsi-pll-in-trusted-vm\0".as_ptr()) as *const u8));
    if (*(pll_res)).in_trusted_vm {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x016\0".as_ptr()) as *const u8), ((b"[msm-dsi-info]: DSI_PLL_%d: Bypassing PLL clock register for Trusted VM\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        return rc;
    }
    if (*(pll_res)).phy_pll_bypass {
        return (0 as i32);
    }
    rc = dsi_pll_clock_register(pdev, pll_res);
    if (rc) != 0 {
        drm_dev_printk((core::ptr::null_mut::<core::ffi::c_void>() as *const device), ((b"\x013\0".as_ptr()) as *const u8), ((b"*ERROR* [msm-dsi-error]: DSI_PLL_%d: clock register failed rc=%d\n\0".as_ptr()) as *const u8), (if !(pll_res).is_null() { (*(pll_res)).index } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dsi_pll_parse_dfps_data(mut pdev: *mut platform_device, mut pll_res: *mut dsi_pll_resource) {
    if (!((*(pll_res)).in_trusted_vm)) {
        if (dsi_pll_parse_dfps_from_dt(pdev, pll_res)) != 0 {
            dsi_pll_parse_dfps(pdev, pll_res);
        }
    }
}

