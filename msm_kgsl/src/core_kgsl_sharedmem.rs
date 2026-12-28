// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_sharedmem
// Source: qcom/opensource/graphics-kernel/kgsl_sharedmem.c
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
    pub static mut kgsl_sharedmem_noretry_flag: bool = false;
    pub static mut kernel_map_global_lock: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut memtype_any0: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (0 as u32);
__init.attr.name = ((b"any(0)\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_framebuffer: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((1 as i32)) as u32);
__init.attr.name = ((b"framebuffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_renderbuffer: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((2 as i32)) as u32);
__init.attr.name = ((b"renderbuffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_arraybuffer: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((3 as i32)) as u32);
__init.attr.name = ((b"arraybuffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_elementarraybuffer: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((4 as i32)) as u32);
__init.attr.name = ((b"elementarraybuffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_vertexarraybuffer: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((5 as i32)) as u32);
__init.attr.name = ((b"vertexarraybuffer\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_texture: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((6 as i32)) as u32);
__init.attr.name = ((b"texture\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_surface: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((7 as i32)) as u32);
__init.attr.name = ((b"surface\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_egl_surface: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((8 as i32)) as u32);
__init.attr.name = ((b"egl_surface\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_gl: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((9 as i32)) as u32);
__init.attr.name = ((b"gl\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((10 as i32)) as u32);
__init.attr.name = ((b"cl\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl_buffer_map: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((11 as i32)) as u32);
__init.attr.name = ((b"cl_buffer_map\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl_buffer_nomap: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((12 as i32)) as u32);
__init.attr.name = ((b"cl_buffer_nomap\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl_image_map: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((13 as i32)) as u32);
__init.attr.name = ((b"cl_image_map\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl_image_nomap: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((14 as i32)) as u32);
__init.attr.name = ((b"cl_image_nomap\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_cl_kernel_stack: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((15 as i32)) as u32);
__init.attr.name = ((b"cl_kernel_stack\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_command: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((16 as i32)) as u32);
__init.attr.name = ((b"command\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_2d: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((17 as i32)) as u32);
__init.attr.name = ((b"2d\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_egl_image: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((18 as i32)) as u32);
__init.attr.name = ((b"egl_image\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_egl_shadow: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((19 as i32)) as u32);
__init.attr.name = ((b"egl_shadow\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_egl_multisample: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((20 as i32)) as u32);
__init.attr.name = ((b"egl_multisample\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_kernel: kgsl_memtype = unsafe { { let mut __init: kgsl_memtype = core::mem::zeroed();
__init.r#type = (((255 as i32)) as u32);
__init.attr.name = ((b"kernel\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init } };
    pub static mut memtype_attrs: [*mut attribute; 23] = unsafe { { let mut __init: [*mut attribute; 23] = core::mem::zeroed();
__init[0] = (((&raw mut (memtype_any0).attr)) as *mut attribute);
__init[1] = (((&raw mut (memtype_framebuffer).attr)) as *mut attribute);
__init[2] = (((&raw mut (memtype_renderbuffer).attr)) as *mut attribute);
__init[3] = (((&raw mut (memtype_arraybuffer).attr)) as *mut attribute);
__init[4] = (((&raw mut (memtype_elementarraybuffer).attr)) as *mut attribute);
__init[5] = (((&raw mut (memtype_vertexarraybuffer).attr)) as *mut attribute);
__init[6] = (((&raw mut (memtype_texture).attr)) as *mut attribute);
__init[7] = (((&raw mut (memtype_surface).attr)) as *mut attribute);
__init[8] = (((&raw mut (memtype_egl_surface).attr)) as *mut attribute);
__init[9] = (((&raw mut (memtype_gl).attr)) as *mut attribute);
__init[10] = (((&raw mut (memtype_cl).attr)) as *mut attribute);
__init[11] = (((&raw mut (memtype_cl_buffer_map).attr)) as *mut attribute);
__init[12] = (((&raw mut (memtype_cl_buffer_nomap).attr)) as *mut attribute);
__init[13] = (((&raw mut (memtype_cl_image_map).attr)) as *mut attribute);
__init[14] = (((&raw mut (memtype_cl_image_nomap).attr)) as *mut attribute);
__init[15] = (((&raw mut (memtype_cl_kernel_stack).attr)) as *mut attribute);
__init[16] = (((&raw mut (memtype_command).attr)) as *mut attribute);
__init[17] = (((&raw mut (memtype_2d).attr)) as *mut attribute);
__init[18] = (((&raw mut (memtype_egl_image).attr)) as *mut attribute);
__init[19] = (((&raw mut (memtype_egl_shadow).attr)) as *mut attribute);
__init[20] = (((&raw mut (memtype_egl_multisample).attr)) as *mut attribute);
__init[21] = (((&raw mut (memtype_kernel).attr)) as *mut attribute);
__init[22] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static memtype_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (memtype_attrs))) as *mut *mut attribute);
__init } };
    pub static mut memtype_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (memtype_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static memtype_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(memtype_sysfs_show);
__init } };
    pub static mut ktype_memtype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (memtype_sysfs_ops))) as *const sysfs_ops);
__init.default_groups = (((&raw mut (memtype_groups))) as *mut *const attribute_group);
__init } };
    pub static process_sysfs_ops: sysfs_ops = unsafe { { let mut __init: sysfs_ops = core::mem::zeroed();
__init.show = Some(process_sysfs_show);
__init.store = Some(process_sysfs_store);
__init } };
    pub static mut mem_entry_kernel: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"kernel\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (0 as i32);
__init.show = Some(mem_entry_show);
__init } };
    pub static mut mem_entry_kernel_max: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"kernel_max\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (0 as i32);
__init.show = Some(mem_entry_max_show);
__init } };
    pub static mut mem_entry_user: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"user\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (3 as i32);
__init.show = Some(mem_entry_show);
__init } };
    pub static mut mem_entry_user_max: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"user_max\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (3 as i32);
__init.show = Some(mem_entry_max_show);
__init } };
    pub static mut mem_entry_imported_mem: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"imported_mem\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (0 as i32);
__init.show = Some(imported_mem_show);
__init } };
    pub static mut mem_entry_gpumem_mapped: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"gpumem_mapped\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (0 as i32);
__init.show = Some(gpumem_mapped_show);
__init } };
    pub static mut mem_entry_gpumem_unmapped: kgsl_mem_entry_attribute = unsafe { { let mut __init: kgsl_mem_entry_attribute = core::mem::zeroed();
__init.attr.attr.name = ((b"gpumem_unmapped\0".as_ptr()) as *const u8);
__init.attr.attr.mode = (((292 as i32)) as u16);
__init.attr.show = Some(mem_entry_sysfs_show);
__init.attr.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kgsl_process_attribute, *const u8, i64) -> i64>::None);
__init.memtype = (0 as i32);
__init.show = Some(gpumem_unmapped_show);
__init } };
    pub static mut mem_entry_attrs: [*mut attribute; 8] = unsafe { { let mut __init: [*mut attribute; 8] = core::mem::zeroed();
__init[0] = (((&raw mut ((mem_entry_kernel).attr).attr)) as *mut attribute);
__init[1] = (((&raw mut ((mem_entry_kernel_max).attr).attr)) as *mut attribute);
__init[2] = (((&raw mut ((mem_entry_user).attr).attr)) as *mut attribute);
__init[3] = (((&raw mut ((mem_entry_user_max).attr).attr)) as *mut attribute);
__init[4] = (((&raw mut ((mem_entry_imported_mem).attr).attr)) as *mut attribute);
__init[5] = (((&raw mut ((mem_entry_gpumem_mapped).attr).attr)) as *mut attribute);
__init[6] = (((&raw mut ((mem_entry_gpumem_unmapped).attr).attr)) as *mut attribute);
__init[7] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mem_entry_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (mem_entry_attrs))) as *mut *mut attribute);
__init } };
    pub static mut mem_entry_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (mem_entry_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static mut process_ktype: kobj_type = unsafe { { let mut __init: kobj_type = core::mem::zeroed();
__init.sysfs_ops = (((&raw const (process_sysfs_ops))) as *const sysfs_ops);
__init.release = Some(process_sysfs_release);
__init.default_groups = (((&raw mut (mem_entry_groups))) as *mut *const attribute_group);
__init } };
    pub static mut dev_attr_max_reclaim_limit: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"max_reclaim_limit\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(kgsl_proc_max_reclaim_limit_show);
__init.store = Some(kgsl_proc_max_reclaim_limit_store);
__init } };
    pub static mut dev_attr_page_reclaim_per_call: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"page_reclaim_per_call\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(kgsl_nr_to_scan_show);
__init.store = Some(kgsl_nr_to_scan_store);
__init } };
    pub static mut dev_attr_vmalloc: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"vmalloc\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_vmalloc_max: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"vmalloc_max\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_page_alloc: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"page_alloc\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_page_alloc_max: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"page_alloc_max\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_coherent: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"coherent\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_coherent_max: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"coherent_max\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_secure: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"secure\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_secure_max: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"secure_max\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_mapped: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"mapped\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_mapped_max: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"mapped_max\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(memstat_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_full_cache_threshold: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"full_cache_threshold\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(full_cache_threshold_show);
__init.store = Some(full_cache_threshold_store);
__init } };
    pub static mut drv_attr_list: [*const attribute; 14] = unsafe { { let mut __init: [*const attribute; 14] = core::mem::zeroed();
__init[0] = (((((&raw mut (dev_attr_vmalloc).attr)) as *mut attribute)) as *const attribute);
__init[1] = (((((&raw mut (dev_attr_vmalloc_max).attr)) as *mut attribute)) as *const attribute);
__init[2] = (((((&raw mut (dev_attr_page_alloc).attr)) as *mut attribute)) as *const attribute);
__init[3] = (((((&raw mut (dev_attr_page_alloc_max).attr)) as *mut attribute)) as *const attribute);
__init[4] = (((((&raw mut (dev_attr_coherent).attr)) as *mut attribute)) as *const attribute);
__init[5] = (((((&raw mut (dev_attr_coherent_max).attr)) as *mut attribute)) as *const attribute);
__init[6] = (((((&raw mut (dev_attr_secure).attr)) as *mut attribute)) as *const attribute);
__init[7] = (((((&raw mut (dev_attr_secure_max).attr)) as *mut attribute)) as *const attribute);
__init[8] = (((((&raw mut (dev_attr_mapped).attr)) as *mut attribute)) as *const attribute);
__init[9] = (((((&raw mut (dev_attr_mapped_max).attr)) as *mut attribute)) as *const attribute);
__init[10] = (((((&raw mut (dev_attr_full_cache_threshold).attr)) as *mut attribute)) as *const attribute);
__init[11] = (((((&raw mut (dev_attr_max_reclaim_limit).attr)) as *mut attribute)) as *const attribute);
__init[12] = (((((&raw mut (dev_attr_page_reclaim_per_call).attr)) as *mut attribute)) as *const attribute);
__init[13] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute);
__init } };
    pub static kgsl_contiguous_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_contiguous_free);
__init.vmflags = (((67503104 as u64)) as u32);
__init.vmfault = Some(kgsl_contiguous_vmfault);
__init.put_gpuaddr = Some(kgsl_unmap_and_put_gpuaddr);
__init } };
    pub static kgsl_secure_system_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_free_secure_system_pages);
__init } };
    pub static kgsl_secure_page_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_free_secure_pages);
__init.put_gpuaddr = Some(kgsl_unmap_and_put_gpuaddr);
__init } };
    pub static kgsl_page_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_free_pages);
__init.vmflags = (((335937536 as u64)) as u32);
__init.vmfault = Some(kgsl_paged_vmfault);
__init.map_kernel = Some(kgsl_paged_map_kernel);
__init.unmap_kernel = Some(kgsl_paged_unmap_kernel);
__init.put_gpuaddr = Some(kgsl_unmap_and_put_gpuaddr);
__init } };
    pub static kgsl_system_ops: kgsl_memdesc_ops = unsafe { { let mut __init: kgsl_memdesc_ops = core::mem::zeroed();
__init.free = Some(kgsl_free_system_pages);
__init.vmflags = (((335937536 as u64)) as u32);
__init.vmfault = Some(kgsl_paged_vmfault);
__init.map_kernel = Some(kgsl_paged_map_kernel);
__init.unmap_kernel = Some(kgsl_paged_unmap_kernel);
__init } };
}
pub use __globals::kgsl_sharedmem_noretry_flag;
use __globals::kernel_map_global_lock;
use __globals::memtype_any0;
use __globals::memtype_framebuffer;
use __globals::memtype_renderbuffer;
use __globals::memtype_arraybuffer;
use __globals::memtype_elementarraybuffer;
use __globals::memtype_vertexarraybuffer;
use __globals::memtype_texture;
use __globals::memtype_surface;
use __globals::memtype_egl_surface;
use __globals::memtype_gl;
use __globals::memtype_cl;
use __globals::memtype_cl_buffer_map;
use __globals::memtype_cl_buffer_nomap;
use __globals::memtype_cl_image_map;
use __globals::memtype_cl_image_nomap;
use __globals::memtype_cl_kernel_stack;
use __globals::memtype_command;
use __globals::memtype_2d;
use __globals::memtype_egl_image;
use __globals::memtype_egl_shadow;
use __globals::memtype_egl_multisample;
use __globals::memtype_kernel;
use __globals::memtype_attrs;
use __globals::memtype_group;
use __globals::memtype_groups;
use __globals::memtype_sysfs_ops;
use __globals::ktype_memtype;
use __globals::process_sysfs_ops;
use __globals::mem_entry_kernel;
use __globals::mem_entry_kernel_max;
use __globals::mem_entry_user;
use __globals::mem_entry_user_max;
use __globals::mem_entry_imported_mem;
use __globals::mem_entry_gpumem_mapped;
use __globals::mem_entry_gpumem_unmapped;
use __globals::mem_entry_attrs;
use __globals::mem_entry_group;
use __globals::mem_entry_groups;
use __globals::process_ktype;
use __globals::dev_attr_max_reclaim_limit;
use __globals::dev_attr_page_reclaim_per_call;
use __globals::dev_attr_vmalloc;
use __globals::dev_attr_vmalloc_max;
use __globals::dev_attr_page_alloc;
use __globals::dev_attr_page_alloc_max;
use __globals::dev_attr_coherent;
use __globals::dev_attr_coherent_max;
use __globals::dev_attr_secure;
use __globals::dev_attr_secure_max;
use __globals::dev_attr_mapped;
use __globals::dev_attr_mapped_max;
use __globals::dev_attr_full_cache_threshold;
use __globals::drv_attr_list;
use __globals::kgsl_contiguous_ops;
use __globals::kgsl_secure_system_ops;
use __globals::kgsl_secure_page_ops;
use __globals::kgsl_page_ops;
use __globals::kgsl_system_ops;

// source line 107
#[inline(always)]
unsafe extern "C" fn to_process_attr(mut attr: *mut attribute) -> *mut kgsl_process_attribute {
    return { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_attribute) };
}

// source line 127
unsafe extern "C" fn mem_entry_sysfs_show(mut kobj: *mut kobject, mut attr: *mut kgsl_process_attribute, mut buf: *mut u8) -> i64 {
    let mut pattr: *mut kgsl_mem_entry_attribute = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry_attribute) };
    let mut r#priv: *mut kgsl_process_private = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((112 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    return (((*(pattr)).show).unwrap_unchecked())(r#priv, (*(pattr)).memtype, buf);
}

// source line 142
unsafe extern "C" fn process_private_deferred_put(mut work: *mut work_struct) {
    let mut free_work: *mut deferred_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut deferred_work) };
    kgsl_process_private_put((*(free_work)).private);
    kfree(((free_work) as *const core::ffi::c_void));
}

// source line 151
unsafe extern "C" fn memtype_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut r#priv: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut memtype: *mut kgsl_memtype = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memtype);
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut size: u64 = (0 as u64);
    let mut id: i32 = (0 as i32);
    let mut work: *mut deferred_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut deferred_work);
    if (!(!(work).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    r#priv = { {
}
(((((((kobj) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((456 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
    memtype = { {
}
(((((((attr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memtype) };
    if (!((kgsl_process_private_get(r#priv)) != 0)) {
        kfree(((work) as *const core::ffi::c_void));
        return ((((2 as i32)).wrapping_neg()) as i64);
    }
    (*(work)).private = r#priv;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).func = Some(process_private_deferred_put);
        }
    }
    spin_lock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
    {
        entry = ((idr_get_next((((&raw mut (*(r#priv)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; { let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(r#priv)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v } }; }
            if !(!(entry).is_null()) { break '__kf_loop_1; }
            let mut memdesc: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
            let mut r#type: u32 = 0 as u32;
            if (!(!(kgsl_mem_entry_get(entry)).is_null())) {
                continue '__kf_loop_1;
            }
            spin_unlock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
            memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
            r#type = kgsl_memdesc_get_memtype(((memdesc) as *const kgsl_memdesc));
            if ((r#type) == ((*(memtype)).r#type)) {
                { let __old = size; let __nv = __old.wrapping_add((*(memdesc)).size); size = __nv; __nv };
            }
            kgsl_mem_entry_put(entry);
            spin_lock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
        }
    }
    spin_unlock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
    queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(work)).work)) as *mut work_struct));
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), size)) as i64);
}

// source line 219
unsafe extern "C" fn imported_mem_show(mut r#priv: *mut kgsl_process_private, mut r#type: i32, mut buf: *mut u8) -> i64 {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut imported_mem: u64 = (0 as u64);
    let mut id: i32 = (0 as i32);
    let mut work: *mut deferred_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut deferred_work);
    if (!(!(work).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    if (!((kgsl_process_private_get(r#priv)) != 0)) {
        kfree(((work) as *const core::ffi::c_void));
        return ((((2 as i32)).wrapping_neg()) as i64);
    }
    (*(work)).private = r#priv;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(work)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(work)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(work)).work)) as *mut work_struct))).func = Some(process_private_deferred_put);
        }
    }
    spin_lock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
    {
        entry = ((idr_get_next((((&raw mut (*(r#priv)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; { let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(r#priv)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v } }; }
            if !(!(entry).is_null()) { break '__kf_loop_1; }
            let mut egl_surface_count: i32 = (0 as i32);
            let mut egl_image_count: i32 = (0 as i32);
            let mut m: *mut kgsl_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memdesc);
            if (!(!(kgsl_mem_entry_get(entry)).is_null())) {
                continue '__kf_loop_1;
            }
            spin_unlock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
            m = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
            if ((kgsl_memdesc_usermem_type(((m) as *const kgsl_memdesc))) == ((((4 as i32)) as u32))) {
                let mut size: u64 = (*(m)).size;
                let mut total_egl_count: i32 = 0 as i32;
                kgsl_get_egl_counts(entry, (((&raw mut (egl_surface_count))) as *mut i32), (((&raw mut (egl_image_count))) as *mut i32));
                total_egl_count = ((egl_surface_count).wrapping_add(egl_image_count));
                { let mut __base: u32 = (((if (total_egl_count) != 0 { total_egl_count } else { (1 as i32) })) as u32);
let mut __rem: u32 = (({ let __a: u64 = size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
size = { let __a: u64 = size; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                { let __old = imported_mem; let __nv = __old.wrapping_add(size); imported_mem = __nv; __nv };
            }
            kgsl_mem_entry_put(entry);
            spin_lock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
        }
    }
    spin_unlock((((&raw mut (*(r#priv)).mem_lock)) as *mut spinlock));
    queue_work((kgsl_driver).lockless_workqueue, (((&raw mut (*(work)).work)) as *mut work_struct));
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), imported_mem)) as i64);
}

// source line 285
unsafe extern "C" fn gpumem_mapped_show(mut r#priv: *mut kgsl_process_private, mut r#type: i32, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%lld\n\0".as_ptr()) as *const u8), atomic64_read((((((&raw mut (*(r#priv)).gpumem_mapped)) as *mut atomic64_t)) as *const atomic64_t)))) as i64);
}

// source line 293
unsafe extern "C" fn gpumem_unmapped_show(mut r#priv: *mut kgsl_process_private, mut r#type: i32, mut buf: *mut u8) -> i64 {
    let mut gpumem_total: u64 = ((atomic64_read((((((&raw mut ((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).cur)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    let mut gpumem_mapped: u64 = ((atomic64_read((((((&raw mut (*(r#priv)).gpumem_mapped)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    if ((gpumem_mapped) > (gpumem_total)) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), ((gpumem_total).wrapping_sub(gpumem_mapped)))) as i64);
}

// source line 310
unsafe extern "C" fn mem_entry_show(mut r#priv: *mut kgsl_process_private, mut r#type: i32, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%lld\n\0".as_ptr()) as *const u8), atomic64_read((((((&raw mut ((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).cur)) as *mut atomic64_t)) as *const atomic64_t)))) as i64);
}

// source line 322
unsafe extern "C" fn mem_entry_max_show(mut r#priv: *mut kgsl_process_private, mut r#type: i32, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), ((*((((&raw mut (*(r#priv)).stats)) as *mut __anon_rec_f0e69463cffa)).wrapping_offset((r#type) as isize))).max)) as i64);
}

// source line 327
unsafe extern "C" fn process_sysfs_show(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *mut u8) -> i64 {
    let mut pattr: *mut kgsl_process_attribute = to_process_attr(attr);
    return (((*(pattr)).show).unwrap_unchecked())(kobj, pattr, buf);
}

// source line 335
unsafe extern "C" fn process_sysfs_store(mut kobj: *mut kobject, mut attr: *mut attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut pattr: *mut kgsl_process_attribute = to_process_attr(attr);
    if ((*(pattr)).store).is_some() {
        return (((*(pattr)).store).unwrap_unchecked())(kobj, pattr, buf, ((count) as i64));
    }
    return ((((5 as i32)).wrapping_neg()) as i64);
}

// source line 346
unsafe extern "C" fn process_sysfs_release(mut kobj: *mut kobject) {
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_init_sysfs(mut device: *mut kgsl_device, mut private: *mut kgsl_process_private) {
    if (kobject_init_and_add((((&raw mut (*(private)).kobj)) as *mut kobject), (((((&raw mut (process_ktype))) as *mut kobj_type)) as *const kobj_type), (kgsl_driver).prockobj, ((b"%d\0".as_ptr()) as *const u8), pid_nr((*(private)).pid))) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to add sysfs for process %d\n\0".as_ptr()) as *const u8), pid_nr((*(private)).pid));
 };
    }
    kgsl_reclaim_proc_sysfs_init(private);
    if (kobject_init_and_add((((&raw mut (*(private)).kobj_memtype)) as *mut kobject), (((((&raw mut (ktype_memtype))) as *mut kobj_type)) as *const kobj_type), (((&raw mut (*(private)).kobj)) as *mut kobject), ((b"memtype\0".as_ptr()) as *const u8))) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Unable to add memtype sysfs for process %d\n\0".as_ptr()) as *const u8), pid_nr((*(private)).pid));
 };
    }
}

// source line 430
unsafe extern "C" fn memstat_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut val: u64 = (0 as u64);
    if (!((strcmp(((*(attr)).attr).name, ((b"vmalloc\0".as_ptr()) as *const u8))) != 0)) {
        val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).vmalloc)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
    } else {
        if (!((strcmp(((*(attr)).attr).name, ((b"vmalloc_max\0".as_ptr()) as *const u8))) != 0)) {
            val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).vmalloc_max)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
        } else {
            if (!((strcmp(((*(attr)).attr).name, ((b"page_alloc\0".as_ptr()) as *const u8))) != 0)) {
                val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).page_alloc)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
            } else {
                if (!((strcmp(((*(attr)).attr).name, ((b"page_alloc_max\0".as_ptr()) as *const u8))) != 0)) {
                    val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).page_alloc_max)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                } else {
                    if (!((strcmp(((*(attr)).attr).name, ((b"coherent\0".as_ptr()) as *const u8))) != 0)) {
                        val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).coherent)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                    } else {
                        if (!((strcmp(((*(attr)).attr).name, ((b"coherent_max\0".as_ptr()) as *const u8))) != 0)) {
                            val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).coherent_max)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                        } else {
                            if (!((strcmp(((*(attr)).attr).name, ((b"secure\0".as_ptr()) as *const u8))) != 0)) {
                                val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).secure)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                            } else {
                                if (!((strcmp(((*(attr)).attr).name, ((b"secure_max\0".as_ptr()) as *const u8))) != 0)) {
                                    val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).secure_max)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                                } else {
                                    if (!((strcmp(((*(attr)).attr).name, ((b"mapped\0".as_ptr()) as *const u8))) != 0)) {
                                        val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).mapped)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                                    } else {
                                        if (!((strcmp(((*(attr)).attr).name, ((b"mapped_max\0".as_ptr()) as *const u8))) != 0)) {
                                            val = ((atomic_long_read((((((&raw mut ((kgsl_driver).stats).mapped_max)) as *mut atomic64_t)) as *const atomic64_t))) as u64);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%llu\n\0".as_ptr()) as *const u8), val)) as i64);
}

// source line 459
unsafe extern "C" fn full_cache_threshold_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut thresh: u32 = (0 as u32);
    ret = kstrtou32(buf, (0 as u32), (((&raw mut (thresh))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    (kgsl_driver).full_cache_threshold = thresh;
    return ((count) as i64);
}

// source line 474
unsafe extern "C" fn full_cache_threshold_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (kgsl_driver).full_cache_threshold)) as i64);
}

// source line 514
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_init_sysfs() -> i32 {
    return sysfs_create_files((((&raw mut ((kgsl_driver).virtdev).kobj)) as *mut kobject), (((((&raw mut (drv_attr_list))) as *mut *const attribute)) as *const *const attribute));
}

// source line 519
unsafe extern "C" fn kgsl_paged_vmfault(mut memdesc: *mut kgsl_memdesc, mut vma: *mut vm_area_struct, mut vmf: *mut vm_fault) -> u32 {
    let mut pgoff: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut offset: u64 = (((((*(vma)).vm_pgoff) << (((12 as i32)) as u32))).wrapping_add((((*(vmf)).address).wrapping_sub((*(vma)).vm_start))));
    if ((offset) >= ((*(memdesc)).size)) {
        return (((2 as i32)) as u32);
    }
    pgoff = ((((offset) >> (((12 as i32)) as u32))) as i32);
    mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    if !((*((*(memdesc)).pages).wrapping_offset((pgoff) as isize))).is_null() {
        page = (*((*(memdesc)).pages).wrapping_offset((pgoff) as isize));
        get_page(page);
    } else {
        let mut r#priv: *mut kgsl_process_private = (*((((*(vma)).vm_private_data) as *mut kgsl_mem_entry))).r#priv;
        atomic_or((((4096 as u64)) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
        mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
        page = shmem_read_mapping_page_gfp((*((*(memdesc)).shmem_filp)).f_mapping, ((pgoff) as u64), kgsl_gfp_mask((0 as i32)));
        if __kforge_is_err(((page) as *const core::ffi::c_void)) {
            return (((2 as i32)) as u32);
        }
        kgsl_page_sync((*(memdesc)).dev, page, (4096 as u64), (0 as u32));
        mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
        if (!(!((*((*(memdesc)).pages).wrapping_offset((pgoff) as isize))).is_null())) {
            (*((*(memdesc)).pages).wrapping_offset((pgoff) as isize)) = page;
            atomic_dec((((&raw mut (*(r#priv)).unpinned_page_count)) as *mut atomic_t));
            get_page(page);
        }
    }
    mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    ret = ((vmf_insert_page(vma, (*(vmf)).address, page)) as i32);
    put_page(page);
    return ((ret) as u32);
}

// source line 569
unsafe extern "C" fn kgsl_paged_unmap_kernel(mut memdesc: *mut kgsl_memdesc) {
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_done: {
        mutex_lock((((&raw mut (kernel_map_global_lock))) as *mut mutex));
        if (!(!((*(memdesc)).hostptr).is_null())) {
            { let mut __ret_warn_on: i32 = (((!((!(((*(memdesc)).hostptr_count) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_35();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
            break '__lbl_done;
        }
        { let __lp = ((&raw mut (*(memdesc)).hostptr_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if ((*(memdesc)).hostptr_count) != 0 {
            break '__lbl_done;
        }
        vunmap((((*(memdesc)).hostptr) as *const core::ffi::c_void));
        atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).vmalloc)) as *mut atomic64_t));
        (*(memdesc)).hostptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    } // label: done
    mutex_unlock((((&raw mut (kernel_map_global_lock))) as *mut mutex));
}

// source line 592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_lock_sgt(mut sgt: *mut sg_table, mut size: u64) -> i32 {
    let mut dest_perms: i32 = (6 as i32);
    let mut source_vm: i32 = (3 as i32);
    let mut dest_vm: i32 = (10 as i32);
    let mut ret: i32 = 0 as i32;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = hyp_assign_table(sgt, (((((&raw mut (source_vm))) as *mut i32)) as *mut u32), (1 as i32), (((&raw mut (dest_vm))) as *mut i32), (((&raw mut (dest_perms))) as *mut i32), (1 as i32));
        }
        if !(((ret) == (((11 as i32)).wrapping_neg()))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        if ((ret) == (((99 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x013Failure to lock secure GPU memory 0x%llx bytes will not be recoverable\n\0".as_ptr()) as *const u8), size) };
        }
        return ret;
    }
    return (0 as i32);
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_unlock_sgt(mut sgt: *mut sg_table) -> i32 {
    let mut dest_perms: i32 = (7 as i32);
    let mut source_vm: i32 = (10 as i32);
    let mut dest_vm: i32 = (3 as i32);
    let mut ret: i32 = 0 as i32;
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            ret = hyp_assign_table(sgt, (((((&raw mut (source_vm))) as *mut i32)) as *mut u32), (1 as i32), (((&raw mut (dest_vm))) as *mut i32), (((&raw mut (dest_perms))) as *mut i32), (1 as i32));
        }
        if !(((ret) == (((11 as i32)).wrapping_neg()))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        return ret;
    }
    return (0 as i32);
}

// source line 641
unsafe extern "C" fn kgsl_paged_map_kernel(mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((*(memdesc)).size) > ((!((0 as u64))))) {
        return ((12 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (kernel_map_global_lock))) as *mut mutex));
    if (((!(!((*(memdesc)).hostptr).is_null()))) && ((((*(memdesc)).pages) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page))))) {
        let mut page_prot: pgprot_t = core::mem::zeroed::<pgprot_t>();
        let mut cache: u64 = ((kgsl_memdesc_get_cachemode(((memdesc) as *const kgsl_memdesc))) as u64);
        match ((cache) as i128) {
            2 => '__kf_sw_1: {
                page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((36028797018963968 as u64)));
__init };
                { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"WRITETHROUGH is deprecated for arm64\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_sharedmem_36();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((36028797018963968 as u64)));
__init };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((({ let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((36028797018963968 as u64)));
__init }).pgprot) & ((!((28 as u64)))))) | ((27021597764222984 as u64)));
__init };
                break '__kf_sw_1;
            },
        }
        (*(memdesc)).hostptr = vmap((*(memdesc)).pages, (*(memdesc)).page_count, (((1 as i32)) as u64), page_prot);
        if !((*(memdesc)).hostptr).is_null() {
            KGSL_STATS_ADD((*(memdesc)).size, (((&raw mut ((kgsl_driver).stats).vmalloc)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).vmalloc_max)) as *mut atomic64_t));
        } else {
            ret = ((12 as i32)).wrapping_neg();
        }
    }
    if !((*(memdesc)).hostptr).is_null() {
        { let __lp = ((&raw mut (*(memdesc)).hostptr_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    mutex_unlock((((&raw mut (kernel_map_global_lock))) as *mut mutex));
    return ret;
}

// source line 688
unsafe extern "C" fn kgsl_contiguous_vmfault(mut memdesc: *mut kgsl_memdesc, mut vma: *mut vm_area_struct, mut vmf: *mut vm_fault) -> u32 {
    let mut offset: u64 = 0 as u64;
    let mut pfn: u64 = 0 as u64;
    offset = (((((*(vmf)).address).wrapping_sub((*(vma)).vm_start))) >> (((12 as i32)) as u32));
    pfn = (((((*(memdesc)).physaddr) >> (((12 as i32)) as u32))).wrapping_add(offset));
    return vmf_insert_pfn(vma, (*(vmf)).address, pfn);
}

// source line 701
unsafe extern "C" fn _dma_cache_op(mut dev: *mut device, mut page: *mut page, mut op: u32) {
    let mut sgl: scatterlist = core::mem::zeroed::<scatterlist>();
    sg_init_table((((&raw mut (sgl))) as *mut scatterlist), (((1 as i32)) as u32));
    sg_set_page((((&raw mut (sgl))) as *mut scatterlist), page, (((4096 as u64)) as u32), (0 as u32));
    (*((((&raw mut (sgl))) as *mut scatterlist))).dma_address = ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32));
    match ((op) as i128) {
        2 => '__kf_sw_1: {
            dma_sync_sg_for_device(dev, (((&raw mut (sgl))) as *mut scatterlist), (1 as i32), (((1 as i32)) as u32));
            dma_sync_sg_for_cpu(dev, (((&raw mut (sgl))) as *mut scatterlist), (1 as i32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dma_sync_sg_for_device(dev, (((&raw mut (sgl))) as *mut scatterlist), (1 as i32), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            dma_sync_sg_for_device(dev, (((&raw mut (sgl))) as *mut scatterlist), (1 as i32), (((2 as i32)) as u32));
            dma_sync_sg_for_cpu(dev, (((&raw mut (sgl))) as *mut scatterlist), (1 as i32), (((2 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => {}
    }
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_cache_range_op(mut memdesc: *mut kgsl_memdesc, mut offset: u64, mut size: u64, mut op: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    if ((((*(memdesc)).flags) & ((2147483648 as u64)))) != 0 {
        return (0 as i32);
    }
    if ((((size) == ((0 as u64)))) || (((size) > ((((!((0 as u32)))) as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((offset).wrapping_add(size))) < (offset))) || (((((offset).wrapping_add(size))) < (size)))) {
        return ((34 as i32)).wrapping_neg();
    }
    if ((((offset).wrapping_add(size))) > ((*(memdesc)).size)) {
        return ((34 as i32)).wrapping_neg();
    }
    { let __old = size; let __nv = __old.wrapping_add(((offset) & ((!((4095 as u64)))))); size = __nv; __nv };
    { let __old = offset; let __nv = (__old & ((!((!((4095 as u64))))))); offset = __nv; __nv };
    if !((*(memdesc)).sgt).is_null() {
        let mut sg_iter: sg_page_iter = core::mem::zeroed::<sg_page_iter>();
        {
            __sg_page_iter_start((((&raw mut (sg_iter))) as *mut sg_page_iter), (*((*(memdesc)).sgt)).sgl, ((((((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))) >> (((12 as i32)) as u32))) as u32), ((offset) >> (((12 as i32)) as u32)));
            '__kf_loop_1: while __sg_page_iter_next((((&raw mut (sg_iter))) as *mut sg_page_iter)) {
                _dma_cache_op((*(memdesc)).dev, sg_page_iter_page((((&raw mut (sg_iter))) as *mut sg_page_iter)), op);
            }
        }
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(memdesc)).page_count))) { break '__kf_loop_2; }
            let mut cur: u64 = ((((i) << (((12 as i32)) as u32))) as u64);
            if ((((cur) < (offset))) || (((cur) >= (((offset).wrapping_add(size)))))) {
                continue '__kf_loop_2;
            }
            _dma_cache_op((*(memdesc)).dev, (*((*(memdesc)).pages).wrapping_offset((i) as isize)), op);
        }
    }
    return (0 as i32);
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_memdesc_init(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut flags: u64) {
    let mut mmu: *mut kgsl_mmu = (((&raw mut (*(device)).mmu)) as *mut kgsl_mmu);
    let mut align: u32 = 0 as u32;
    memset(((memdesc) as *mut core::ffi::c_void), (0 as i32), (208u64));
    if (!(kgsl_mmu_is_perprocess(mmu))) {
        { let __old = flags; let __nv = (__old & ((!((268435456 as u64))))); flags = __nv; __nv };
    }
    if (((flags) & ((8 as u64)))) != 0 {
        { let __old = flags; let __nv = (__old & ((!((268435456 as u64))))); flags = __nv; __nv };
    }
    if (!(kgsl_mmu_has_feature(device, (((3 as i32)) as u32)))) {
        { let __old = flags; let __nv = (__old & ((!((2147483648 as u64))))); flags = __nv; __nv };
        { let mut __ret_do_once: bool = true;
if ((core::hint::unlikely(__ret_do_once)) && (({ #[unsafe(link_section = ".data..once")]
#[used(compiler)]
static mut __already_done: bool = false;
let mut __ret_once: bool = ((0 as i32)) != 0;
if core::hint::unlikely((!(__already_done))) {
    __already_done = ((1 as i32)) != 0;
    __ret_once = ((1 as i32)) != 0;
}
((core::hint::unlikely(__ret_once)) as i64) }) != 0)) {
    { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"I/O coherency is not supported on this target\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_sharedmem_37();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    } else {
        { let __old = flags; let __nv = (__old | ((2147483648 as u64))); flags = __nv; __nv };
    }
    if (!(kgsl_cachemode_is_cached(flags))) {
        { let __old = flags; let __nv = (__old & ((!((2147483648 as u64))))); flags = __nv; __nv };
    }
    if (((((kgsl_mmu_has_feature(device, (((2 as i32)) as u32))) as i32)) != 0) || ((((flags) & ((8589934592 as u64)))) != 0)) {
        atomic_or((((1 as u64)) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    }
    if (((flags) & ((8 as u64)))) != 0 {
        atomic_or((((16 as u64)) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    }
    (*(memdesc)).flags = flags;
    if (!((((flags) & ((2147483648 as u64)))) != 0)) {
        (*(memdesc)).dev = (((&raw mut (kgsl_driver).virtdev)) as *mut device);
    }
    align = { let mut __UNIQUE_ID_x__733: u32 = kgsl_memdesc_get_align(((memdesc) as *const kgsl_memdesc));
let mut __UNIQUE_ID_y__734: u32 = (((12 as i32)) as u32);
(if ((__UNIQUE_ID_x__733) > (__UNIQUE_ID_y__734)) { __UNIQUE_ID_x__733 } else { __UNIQUE_ID_y__734 }) };
    kgsl_memdesc_set_align(memdesc, align);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(memdesc)).lock)) as *mut mutex), ((b"&memdesc->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
}

// source line 841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_free(mut memdesc: *mut kgsl_memdesc) {
    if (((!(!(memdesc).is_null()))) || ((!(((*(memdesc)).size) != 0)))) {
        return;
    }
    if (!(!((*(memdesc)).ops).is_null())) {
        return;
    }
    if ((*((*(memdesc)).ops)).put_gpuaddr).is_some() {
        (((*((*(memdesc)).ops)).put_gpuaddr).unwrap_unchecked())(memdesc);
    }
    if ((*((*(memdesc)).ops)).free).is_some() {
        (((*((*(memdesc)).ops)).free).unwrap_unchecked())(memdesc);
    }
}

// source line 858
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_readl(mut memdesc: *const kgsl_memdesc, mut dst: *mut u32, mut offsetbytes: u64) -> i32 {
    let mut src: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((((memdesc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_memdesc)))) || ((((*(memdesc)).hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || (((dst) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_38();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!((({ let __a: u64 = offsetbytes; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_39();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (({ let __a: u64 = offsetbytes; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!(((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((4u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_40();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((4u64))))) {
        return ((34 as i32)).wrapping_neg();
    }
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    src = ((((((*(memdesc)).hostptr) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void)) as *mut u32);
    (*(dst)) = (*(src));
    return (0 as i32);
}

// source line 887
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_writel(mut memdesc: *const kgsl_memdesc, mut offsetbytes: u64, mut src: u32) {
    if (((((IS_ERR_OR_NULL(((memdesc) as *const core::ffi::c_void))) as i32)) != 0) || (({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(memdesc)).hostptr).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_41();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((((offsetbytes) & ((3 as u64)))) == ((0 as u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_42();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((4u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_43();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    (*(((((((*(memdesc)).hostptr) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void)) as *mut u32))) = src;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_readq(mut memdesc: *const kgsl_memdesc, mut dst: *mut u64, mut offsetbytes: u64) -> i32 {
    let mut src: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    if ({ let mut __ret_warn_on: i32 = (((!((!(((((((memdesc) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const kgsl_memdesc)))) || ((((*(memdesc)).hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) || (((dst) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_44();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!((({ let __a: u64 = offsetbytes; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_45();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if (({ let __a: u64 = offsetbytes; let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != ((0 as u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    { let mut __ret_warn_on: i32 = (((!((!(((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((4u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_46();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((4u64))))) {
        return ((34 as i32)).wrapping_neg();
    }
    {
        {
        }
        core::arch::asm!("dsb ld", options(nostack));
    }
    src = ((((((*(memdesc)).hostptr) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void)) as *mut u64);
    (*(dst)) = (*(src));
    return (0 as i32);
}

// source line 937
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_sharedmem_writeq(mut memdesc: *const kgsl_memdesc, mut offsetbytes: u64, mut src: u64) {
    if (((((IS_ERR_OR_NULL(((memdesc) as *const core::ffi::c_void))) as i32)) != 0) || (({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(memdesc)).hostptr).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_47();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0)) {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(((((offsetbytes) & ((7 as u64)))) == ((0 as u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_48();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(((offsetbytes) > ((((*(memdesc)).size).wrapping_sub((8u64)))))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_49();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    (*(((((((*(memdesc)).hostptr) as *mut u8).wrapping_offset((offsetbytes) as isize) as *mut core::ffi::c_void)) as *mut u64))) = src;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_get_memory_usage(mut name: *mut u8, mut name_size: u64, mut memflags: u64) {
    let mut r#type: u32 = (({ {
    {
    }
}
{ { {
    {
    }
}
{
    {
    }
}
{
    {
    }
}
{
    {
    }
}
 };
((((((memflags) & ((((65280 as i32)) as u64)))) >> (((8 as i32)) as u32))) as i32) } }) as u32);
    let mut memtype: *mut kgsl_memtype = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_memtype);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(!((*((((&raw mut (memtype_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))).is_null()) { break '__kf_loop_1; }
            memtype = { {
}
((((((((*((((&raw mut (memtype_attrs))) as *mut *mut attribute)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_memtype) };
            if (((*(memtype)).r#type) == (r#type)) {
                sized_strscpy(name, ((*(memtype)).attr).name, name_size);
                return;
            }
        }
    }
    snprintf(name, name_size, ((b"VK/others(%3d)\0".as_ptr()) as *const u8), r#type);
}

// source line 974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_memdesc_sg_dma(mut memdesc: *mut kgsl_memdesc, mut addr: u64, mut size: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut page: *mut page = (((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())).wrapping_offset((((addr) >> (((12 as i32)) as u32))) as isize);
    (*(memdesc)).sgt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sg_table);
    if (((*(memdesc)).sgt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table))) {
        return ((12 as i32)).wrapping_neg();
    }
    ret = sg_alloc_table((*(memdesc)).sgt, (((1 as i32)) as u32), (3264 as u32));
    if (ret) != 0 {
        kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
        (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
        return ret;
    }
    sg_set_page((*((*(memdesc)).sgt)).sgl, page, ((size) as u32), (0 as u32));
    return (0 as i32);
}

// source line 995
unsafe extern "C" fn _kgsl_contiguous_free(mut memdesc: *mut kgsl_memdesc) {
    dma_free_attrs((*(memdesc)).dev, (*(memdesc)).size, (*(memdesc)).hostptr, (*(memdesc)).physaddr, (*(memdesc)).attrs);
    sg_free_table((*(memdesc)).sgt);
    kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
    (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
}

// source line 1007
unsafe extern "C" fn kgsl_contiguous_free(mut memdesc: *mut kgsl_memdesc) {
    if (!(!((*(memdesc)).hostptr).is_null())) {
        return;
    }
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).coherent)) as *mut atomic64_t));
    _kgsl_contiguous_free(memdesc);
}

// source line 1024
unsafe extern "C" fn _kgsl_shmem_alloc_page(mut memdesc: *mut kgsl_memdesc, mut order: u32) -> i32 {
    let mut pcount: i32 = 0 as i32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut gfp_mask: u32 = kgsl_gfp_mask(((order) as i32));
    if (fatal_signal_pending(get_current())) != 0 {
        return ((4 as i32)).wrapping_neg();
    }
    { let __old = gfp_mask; let __nv = (__old & ((!((((262144 as u64)) as u32))))); gfp_mask = __nv; __nv };
    page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof(gfp_mask, order);
    {
    }
} else {
    _res = alloc_pages_noprof(gfp_mask, order);
}
_res } };
    if ((page) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut page))) {
        if ((order) > ((((1 as i32)) as u32))) {
            return ((11 as i32)).wrapping_neg();
        } else {
            return ((12 as i32)).wrapping_neg();
        }
    }
    split_page(page, order);
    {
        pcount = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pcount; let __nv = (__old).wrapping_add(1); pcount = __nv; __old }; }
            if !(((pcount) < ((((1 as i32)) << ((order) as u32))))) { break '__kf_loop_1; }
            clear_highpage(((((page).wrapping_offset((pcount) as isize))) as *mut page));
            list_add_tail((((&raw mut ((*(page).wrapping_offset((pcount) as isize))).lru)) as *mut list_head), (((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head));
        }
    }
    return pcount;
}

// source line 1056
unsafe extern "C" fn kgsl_shmem_alloc_pages(mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    let mut size: u32 = 0 as u32;
    let mut align: u32 = 0 as u32;
    let mut order: u32 = 0 as u32;
    let mut len: u64 = (((*(memdesc)).size).wrapping_sub((((((*(memdesc)).page_count) as u64)) << (((12 as i32)) as u32))));
    if ((len) == ((4096 as u64))) {
        return (0 as i32);
    }
    align = (((20 as i32)) as u32);
    size = kgsl_get_page_size(len, align);
    order = ((get_order(((size) as u64))) as u32);
    '__kf_loop_1: while (len) != 0 {
        ret = _kgsl_shmem_alloc_page(memdesc, order);
        if ((ret) == (((11 as i32)).wrapping_neg())) {
            size = (((((4096 as u64)) << (({ let __old = order; let __nv = (__old).wrapping_sub(1); order = __nv; __nv }) as u32))) as u32);
            size = kgsl_get_page_size(((size) as u64), ((__ilog2_u32(size)) as u32));
            align = ((__ilog2_u32(size)) as u32);
            continue '__kf_loop_1;
        } else {
            if ((ret) <= ((0 as i32))) {
                return ((12 as i32)).wrapping_neg();
            }
        }
        { let __old = count; let __nv = __old.wrapping_add(ret); count = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_sub(((size) as u64)); len = __nv; __nv };
        size = kgsl_get_page_size(len, align);
        align = ((__ilog2_u32(size)) as u32);
        order = ((get_order(((size) as u64))) as u32);
    }
    return count;
}

// source line 1093
unsafe extern "C" fn kgsl_shmem_fill_page(mut ptr: *mut core::ffi::c_void, mut inode: *mut shmem_inode_info, mut folio: *mut *mut folio, mut order: i32) {
    let mut memdesc: *mut kgsl_memdesc = (((*(inode)).android_vendor_data1) as *mut kgsl_memdesc);
    if IS_ERR_OR_NULL(((memdesc) as *const core::ffi::c_void)) {
        return;
    }
    mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    if (list_empty((((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head)) as *const list_head))) != 0 {
        let mut ret: i32 = kgsl_shmem_alloc_pages(memdesc);
        if ((ret) <= ((0 as i32))) {
            mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
            return;
        }
    }
    if (!((list_empty((((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head)) as *const list_head))) != 0)) {
        (*(folio)) = { {
}
((((((((*((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut folio) };
        list_del(((folio::__fld_ptr_lru((((*(folio))) as *mut folio))) as *mut list_head));
    }
    mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
}

// source line 1118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_register_shmem_callback() {
    register_trace_android_rvh_shmem_get_folio(Some(kgsl_shmem_fill_page), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1123
unsafe extern "C" fn kgsl_alloc_secure(mut page_size: *mut i32, mut pages: *mut *mut page, mut align: *mut u32, mut dev: *mut device) -> i32 {
    let mut order: i32 = 0 as i32;
    let mut gfp_mask: u32 = 0 as u32;
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut j: i32 = 0 as i32;
    let mut pcount: i32 = 0 as i32;
    let mut size: u64 = 0 as u64;
    let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_eagain: {
        order = get_order((((*(page_size))) as u64));
        gfp_mask = kgsl_gfp_mask(order);
        page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
        pcount = (0 as i32);
        size = (0 as u64);
        page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof(gfp_mask, ((order) as u32));
    {
    }
} else {
    _res = alloc_pages_noprof(gfp_mask, ((order) as u32));
}
_res } };
        if (!(!(page).is_null())) {
            if ((order) > ((0 as i32))) {
                size = (((4096 as u64)) << (({ let __old = order; let __nv = (__old).wrapping_sub(1); order = __nv; __nv }) as u32));
                break '__lbl_eagain;
            } else {
                return ((12 as i32)).wrapping_neg();
            }
        }
        kgsl_zero_page(page, ((order) as u32), dev);
        {
            j = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                if !(((j) < ((((*(page_size))) >> (((12 as i32)) as u32))))) { break '__kf_loop_1; }
                (*(pages).wrapping_offset((pcount) as isize)) = (page).wrapping_offset((j) as isize);
                { let __old = pcount; let __nv = (__old).wrapping_add(1); pcount = __nv; __old };
            }
        }
        return pcount;
    } // label: eagain
    (*(page_size)) = ((kgsl_get_page_size(size, ((__ilog2_u64(size)) as u32))) as i32);
    (*(align)) = ((__ilog2_u32((((*(page_size))) as u32))) as u32);
    return ((11 as i32)).wrapping_neg();
    0 as i32
}

// source line 1157
unsafe extern "C" fn kgsl_free_secure(mut p: *mut page) {
    __free_pages(p, compound_order(((p) as *const page)));
}

// source line 1162
unsafe extern "C" fn kgsl_alloc_page(mut memdesc: *mut kgsl_memdesc, mut page_size: *mut i32, mut pages: *mut *mut page, mut pages_len: u32, mut align: *mut u32, mut page_off: u32) -> i32 {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut pcount: u32 = (((((((*(memdesc)).size) >> (((12 as i32)) as u32))).wrapping_sub((((*(memdesc)).page_count) as u64)))) as u32);
    if ((pages) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (fatal_signal_pending(get_current())) != 0 {
        return ((4 as i32)).wrapping_neg();
    }
    if (!(!((*(memdesc)).shmem_filp).is_null())) {
        return kgsl_alloc_secure(page_size, pages, align, (*(memdesc)).dev);
    }
    page = shmem_read_mapping_page_gfp((*((*(memdesc)).shmem_filp)).f_mapping, ((page_off) as u64), kgsl_gfp_mask((0 as i32)));
    if __kforge_is_err(((page) as *const core::ffi::c_void)) {
        return ((__kforge_ptr_err(((page) as *const core::ffi::c_void))) as i32);
    }
    if (((((*(memdesc)).size) == ((4096 as u64)))) || ((((list_empty((((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head)) as *const list_head))) != 0) && (((pcount) > ((((1 as i32)) as u32))))))) {
        clear_highpage(page);
    }
    kgsl_page_sync((*(memdesc)).dev, page, (4096 as u64), (((1 as i32)) as u32));
    (*(page_size)) = (((4096 as u64)) as i32);
    (*(pages)) = page;
    return (1 as i32);
}

// source line 1196
unsafe extern "C" fn kgsl_memdesc_file_setup(mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut ret: i32 = 0 as i32;
    if kgsl_memdesc_is_secured(((memdesc) as *const kgsl_memdesc)) {
        return (0 as i32);
    }
    let mut __kforge_lcl_0: [i32; 1] = core::mem::zeroed::<[i32; 1]>();
    (*(memdesc)).shmem_filp = shmem_file_setup(((b"kgsl-3d0\0".as_ptr()) as *const u8), (((*(memdesc)).size) as i64), __mk_vma_flags(core::mem::zeroed::<vma_flags_t>(), (((1 as i32)) as u64), { __kforge_lcl_0 = { let mut __init: [i32; 1] = core::mem::zeroed();
__init[0] = (21 as i32);
__init };
(((&raw mut (__kforge_lcl_0))) as *const i32) }));
    if __kforge_is_err((((*(memdesc)).shmem_filp) as *const core::ffi::c_void)) {
        ret = ((__kforge_ptr_err((((*(memdesc)).shmem_filp) as *const core::ffi::c_void))) as i32);
        (*(memdesc)).shmem_filp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
        return ret;
    }
    INIT_LIST_HEAD((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head));
    (*(SHMEM_I((*((*((*(memdesc)).shmem_filp)).f_mapping)).host))).android_vendor_data1 = ((memdesc) as u64);
    mapping_set_unevictable((*((*(memdesc)).shmem_filp)).f_mapping);
    return (0 as i32);
}

// source line 1224
unsafe extern "C" fn kgsl_free_page(mut memdesc: *mut kgsl_memdesc, mut p: *mut page) {
    if (!(!((*(memdesc)).shmem_filp).is_null())) {
        kgsl_free_secure(p);
        return;
    }
    put_page(p);
}

// source line 1232
unsafe extern "C" fn kgsl_memdesc_pagelist_cleanup(mut memdesc: *mut kgsl_memdesc) {
    let mut p: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut tmp: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut page_list: list_head = core::mem::zeroed::<list_head>();
    page_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (page_list))) as *mut list_head);
__init.prev = (((&raw mut (page_list))) as *mut list_head);
__init };
    if (!(!((*(memdesc)).shmem_filp).is_null())) {
        return;
    }
    mutex_lock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    list_replace_init((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head), (((&raw mut (page_list))) as *mut list_head));
    mutex_unlock((((&raw mut (*(memdesc)).lock)) as *mut mutex));
    {
        { { let __v: *mut page = { {
}
((((((((*((((&raw mut (page_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut page) }; p = __v; __v }; { let __v: *mut page = { {
}
(((((((((*(p)).lru).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut page) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut page = tmp; p = __v; __v }; { let __v: *mut page = { {
}
(((((((((*(tmp)).lru).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut page) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(p)).lru)) as *mut list_head)) as *const list_head), (((((&raw mut (page_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(p)).lru)) as *mut list_head));
            put_page(p);
        }
    }
}

// source line 1251
unsafe extern "C" fn _kgsl_free_pages(mut memdesc: *mut kgsl_memdesc) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        '__kf_loop_1: while ((((i) as u32)) < ((*(memdesc)).page_count)) {
            let mut n: i32 = 0 as i32;
            if (!(!((*((*(memdesc)).pages).wrapping_offset((i) as isize))).is_null())) {
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                continue '__kf_loop_1;
            }
            n = (((1 as i32)) << ((compound_order((((*((*(memdesc)).pages).wrapping_offset((i) as isize))) as *const page))) as u32));
            put_page((*((*(memdesc)).pages).wrapping_offset((i) as isize)));
            { let __old = i; let __nv = __old.wrapping_add(n); i = __nv; __nv };
        }
    }
    (*(memdesc)).page_count = (0 as u32);
    kvfree((((*(memdesc)).pages) as *const core::ffi::c_void));
    (*(memdesc)).pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    if (!(!((*(memdesc)).shmem_filp).is_null())) {
        return;
    }
    { let mut __ret_warn_on: i32 = (((!((!((!((list_empty((((((&raw mut (*(memdesc)).shmem_page_list)) as *mut list_head)) as *const list_head))) != 0))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"KGSL shmem page list is not empty\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_sharedmem_50();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    (*(SHMEM_I((*((*((*(memdesc)).shmem_filp)).f_mapping)).host))).android_vendor_data1 = (0 as u64);
    fput((*(memdesc)).shmem_filp);
}

// source line 1322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_page_sync(mut dev: *mut device, mut page: *mut page, mut size: u64, mut dir: u32) {
    let mut sg: scatterlist = core::mem::zeroed::<scatterlist>();
    if (!(!(dev).is_null())) {
        return;
    }
    sg_init_table((((&raw mut (sg))) as *mut scatterlist), (((1 as i32)) as u32));
    sg_set_page((((&raw mut (sg))) as *mut scatterlist), page, ((size) as u32), (0 as u32));
    (*((((&raw mut (sg))) as *mut scatterlist))).dma_address = ((((((((((page) as usize as isize).wrapping_sub((((((18446744068340842496 as u64)) as *mut page)).wrapping_offset(((((memstart_addr) >> (((12 as i32)) as u32))) as isize).wrapping_neg())) as usize as isize)) / (core::mem::size_of::<page>().max(1) as isize))) as i64)) as u64)) << (((12 as i32)) as u32));
    if ((((dir) == ((0 as u32)))) && (true)) {
        dma_sync_sg_for_device(dev, (((&raw mut (sg))) as *mut scatterlist), (1 as i32), (((1 as i32)) as u32));
        dma_sync_sg_for_cpu(dev, (((&raw mut (sg))) as *mut scatterlist), (1 as i32), (((2 as i32)) as u32));
    } else {
        dma_sync_sg_for_device(dev, (((&raw mut (sg))) as *mut scatterlist), (1 as i32), dir);
    }
}

// source line 1352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_zero_page(mut p: *mut page, mut order: u32, mut dev: *mut device) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((1 as i32)) << ((order) as u32))))) { break '__kf_loop_1; }
            let mut page: *mut page = (p).wrapping_offset((i) as isize);
            clear_highpage(page);
        }
    }
    kgsl_page_sync(dev, p, (((4096 as u64)) << ((order) as u32)), (((1 as i32)) as u32));
}

// source line 1366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_gfp_mask(mut page_order: i32) -> u32 {
    let mut gfp_mask: u32 = (((2 as u64)) as u32);
    if ((page_order) > ((0 as i32))) {
        { let __old = gfp_mask; let __nv = (__old | ((335872 as u32))); gfp_mask = __nv; __nv };
        { let __old = gfp_mask; let __nv = (__old & ((!((((3072 as u64)) as u32))))); gfp_mask = __nv; __nv };
    } else {
        { let __old = gfp_mask; let __nv = (__old | ((3264 as u32))); gfp_mask = __nv; __nv };
    }
    if kgsl_sharedmem_noretry_flag {
        { let __old = gfp_mask; let __nv = (__old | ((73728 as u32))); gfp_mask = __nv; __nv };
    }
    return gfp_mask;
}

// source line 1382
unsafe extern "C" fn _kgsl_alloc_pages(mut memdesc: *mut kgsl_memdesc, mut pages: *mut *mut *mut page) -> i32 {
    let mut count: i32 = 0 as i32;
    let mut npages: i32 = 0 as i32;
    let mut local: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut page_size: u32 = 0 as u32;
    let mut align: u32 = 0 as u32;
    let mut len: u64 = 0 as u64;
    let mut memwq_flush_done: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut n: i32 = 0 as i32;
    '__lbl_done: {
        count = (0 as i32);
        npages = (((((*(memdesc)).size) >> (((12 as i32)) as u32))) as i32);
        local = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut page);
        len = (*(memdesc)).size;
        memwq_flush_done = ((0 as i32)) != 0;
        if (!(!(local).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        count = kgsl_memdesc_file_setup(memdesc);
        if (count) != 0 {
            kvfree(((local) as *const core::ffi::c_void));
            return count;
        }
        align = (((20 as i32)) as u32);
        page_size = kgsl_get_page_size(len, align);
        '__kf_loop_1: while (len) != 0 {
            ret = kgsl_alloc_page(memdesc, (((((&raw mut (page_size))) as *mut u32)) as *mut i32), ((((local).wrapping_offset((count) as isize))) as *mut *mut page), ((npages) as u32), (((&raw mut (align))) as *mut u32), ((count) as u32));
            if ((ret) == (((11 as i32)).wrapping_neg())) {
                continue '__kf_loop_1;
            } else {
                if ((ret) <= ((0 as i32))) {
                    if ((((ret) == (((12 as i32)).wrapping_neg()))) && ((!(memwq_flush_done)))) {
                        { let mut _wq: *mut workqueue_struct = (kgsl_driver).lockless_workqueue;
__flush_workqueue(_wq);
 };
                        memwq_flush_done = ((1 as i32)) != 0;
                        continue '__kf_loop_1;
                    }
                    {
                        i = (0 as i32);
                        '__kf_loop_2: while ((i) < (count)) {
                            n = (((1 as i32)) << ((compound_order((((*(local).wrapping_offset((i) as isize))) as *const page))) as u32));
                            kgsl_free_page(memdesc, (*(local).wrapping_offset((i) as isize)));
                            { let __old = i; let __nv = __old.wrapping_add(n); i = __nv; __nv };
                        }
                    }
                    kvfree(((local) as *const core::ffi::c_void));
                    if (!(kgsl_sharedmem_noretry_flag)) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"_kgsl_alloc_pages\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013kgsl: out of memory: only allocated %lldKb of %lldKb requested\n\0".as_ptr()) as *const u8), (((((*(memdesc)).size).wrapping_sub(len))) >> (((10 as i32)) as u32)), (((*(memdesc)).size) >> (((10 as i32)) as u32))) };
}
 };
                    }
                    if !((*(memdesc)).shmem_filp).is_null() {
                        fput((*(memdesc)).shmem_filp);
                    }
                    count = ((12 as i32)).wrapping_neg();
                    break '__lbl_done;
                }
            }
            { let __old = count; let __nv = __old.wrapping_add(ret); count = __nv; __nv };
            { let __lp = ((&raw mut (*(memdesc)).page_count)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((ret) as u32)); *__lp = __nv; __nv };
            { let __old = npages; let __nv = __old.wrapping_sub(ret); npages = __nv; __nv };
            { let __old = len; let __nv = __old.wrapping_sub(((page_size) as u64)); len = __nv; __nv };
            page_size = kgsl_get_page_size(len, align);
        }
        (*(pages)) = local;
    } // label: done
    kgsl_memdesc_pagelist_cleanup(memdesc);
    return count;
    0 as i32
}

// source line 1456
unsafe extern "C" fn kgsl_free_pages(mut memdesc: *mut kgsl_memdesc) {
    kgsl_paged_unmap_kernel(memdesc);
    { let mut __ret_warn_on: i32 = (((!((!(!((*(memdesc)).hostptr).is_null()))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_51();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).page_alloc)) as *mut atomic64_t));
    _kgsl_free_pages(memdesc);
}

// source line 1470
unsafe extern "C" fn kgsl_free_system_pages(mut memdesc: *mut kgsl_memdesc) {
    let mut i: i32 = 0 as i32;
    kgsl_paged_unmap_kernel(memdesc);
    { let mut __ret_warn_on: i32 = (((!((!(!((*(memdesc)).hostptr).is_null()))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_52();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).page_alloc)) as *mut atomic64_t));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(memdesc)).page_count))) { break '__kf_loop_1; }
            __free_pages((*((*(memdesc)).pages).wrapping_offset((i) as isize)), ((get_order((4096 as u64))) as u32));
        }
    }
    (*(memdesc)).page_count = (0 as u32);
    kvfree((((*(memdesc)).pages) as *const core::ffi::c_void));
    (*(memdesc)).pages = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
}

// source line 1490
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_unmap_and_put_gpuaddr(mut memdesc: *mut kgsl_memdesc) {
    if (((!(((*(memdesc)).size) != 0))) || ((!(((*(memdesc)).gpuaddr) != 0)))) {
        return;
    }
    if ({ let mut __ret_warn_on: i32 = (((!((!(kgsl_memdesc_is_global(((memdesc) as *const kgsl_memdesc))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_53();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    if (((!(kgsl_memdesc_is_reclaimed(((memdesc) as *const kgsl_memdesc))))) && ((kgsl_mmu_unmap((*(memdesc)).pagetable, memdesc)) != 0)) {
        return;
    }
    kgsl_mmu_put_gpuaddr((*(memdesc)).pagetable, memdesc);
    (*(memdesc)).gpuaddr = (0 as u64);
    (*(memdesc)).pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
}

// source line 1521
unsafe extern "C" fn kgsl_free_pages_from_sgt(mut memdesc: *mut kgsl_memdesc) {
    let mut i: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    if ({ let mut __ret_warn_on: i32 = (((!((!((!(!((*(memdesc)).sgt).is_null()))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_kgsl_kgsl_sharedmem_54();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) }) != 0 {
        return;
    }
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*((*(memdesc)).sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((i) as u32)) < ((*((*(memdesc)).sgt)).nents))) { break '__kf_loop_1; }
            let mut p: *mut page = sg_page(sg);
            let mut next: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
            let mut count: u32 = 0 as u32;
            let mut j: u32 = (0 as u32);
            '__kf_loop_2: while ((((j) as u64)) < ({ let __a: u64 = (((*(sg)).length) as u64); let __b: u64 = (4096 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) {
                count = (((((1 as i32)) << ((compound_order(((p) as *const page))) as u32))) as u32);
                next = (p).wrapping_offset((count) as isize);
                kgsl_free_page(memdesc, p);
                p = next;
                { let __old = j; let __nv = __old.wrapping_add(count); j = __nv; __nv };
            }
        }
    }
    if !((*(memdesc)).shmem_filp).is_null() {
        fput((*(memdesc)).shmem_filp);
    }
}

// source line 1555
unsafe extern "C" fn kgsl_free_secure_system_pages(mut memdesc: *mut kgsl_memdesc) {
    let mut i: i32 = 0 as i32;
    let mut sg: *mut scatterlist = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scatterlist);
    let mut ret: i32 = 0 as i32;
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    ret = kgsl_unlock_sgt((*(memdesc)).sgt);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013kgsl: secure buf unlock failed: gpuaddr: %llx size: %llx ret: %d\n\0".as_ptr()) as *const u8), (*(memdesc)).gpuaddr, (*(memdesc)).size, ret) };
        return;
    }
    atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).secure)) as *mut atomic64_t));
    {
        { { let __v: i32 = (0 as i32); i = __v; __v }; { let __v: *mut scatterlist = (*((*(memdesc)).sgt)).sgl; sg = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; { let __v: *mut scatterlist = sg_next(sg); sg = __v; __v } }; }
            if !(((((i) as u32)) < ((*((*(memdesc)).sgt)).nents))) { break '__kf_loop_1; }
            let mut page: *mut page = sg_page(sg);
            __free_pages(page, ((get_order((4096 as u64))) as u32));
        }
    }
    sg_free_table((*(memdesc)).sgt);
    kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
    (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
}

// source line 1592
unsafe extern "C" fn kgsl_free_secure_pages(mut memdesc: *mut kgsl_memdesc) {
    let mut ret: i32 = 0 as i32;
    if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((8 as u64)))) != ((0 as u64))) {
        return;
    }
    ret = kgsl_unlock_sgt((*(memdesc)).sgt);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013kgsl: secure buf unlock failed: gpuaddr: %llx size: %llx ret: %d\n\0".as_ptr()) as *const u8), (*(memdesc)).gpuaddr, (*(memdesc)).size, ret) };
        return;
    }
    atomic_long_sub((((*(memdesc)).size) as i64), (((&raw mut ((kgsl_driver).stats).secure)) as *mut atomic64_t));
    kgsl_free_pages_from_sgt(memdesc);
    sg_free_table((*(memdesc)).sgt);
    kfree((((*(memdesc)).sgt) as *const core::ffi::c_void));
    (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
}

// source line 1622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_free_secure_page(mut page: *mut page) {
    let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
    let mut sgl: scatterlist = core::mem::zeroed::<scatterlist>();
    if (!(!(page).is_null())) {
        return;
    }
    (sgt).sgl = (((&raw mut (sgl))) as *mut scatterlist);
    (sgt).nents = (((1 as i32)) as u32);
    (sgt).orig_nents = (((1 as i32)) as u32);
    sg_init_table((((&raw mut (sgl))) as *mut scatterlist), (((1 as i32)) as u32));
    sg_set_page((((&raw mut (sgl))) as *mut scatterlist), page, (((4096 as u64)) as u32), (0 as u32));
    kgsl_unlock_sgt((((&raw mut (sgt))) as *mut sg_table));
    __free_pages(page, (0 as u32));
}

// source line 1640
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_alloc_secure_page() -> *mut page {
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut sgt: sg_table = core::mem::zeroed::<sg_table>();
    let mut sgl: scatterlist = core::mem::zeroed::<scatterlist>();
    let mut status: i32 = 0 as i32;
    page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
    {
    }
} else {
    _res = alloc_pages_noprof((69058 as u32), (0 as u32));
}
_res } };
    if (!(!(page).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    }
    (sgt).sgl = (((&raw mut (sgl))) as *mut scatterlist);
    (sgt).nents = (((1 as i32)) as u32);
    (sgt).orig_nents = (((1 as i32)) as u32);
    sg_init_table((((&raw mut (sgl))) as *mut scatterlist), (((1 as i32)) as u32));
    sg_set_page((((&raw mut (sgl))) as *mut scatterlist), page, (((4096 as u64)) as u32), (0 as u32));
    status = kgsl_lock_sgt((((&raw mut (sgt))) as *mut sg_table), (4096 as u64));
    if (status) != 0 {
        if ((status) == (((99 as i32)).wrapping_neg())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
        }
        __free_pages(page, (0 as u32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    }
    return page;
}

// source line 1707
unsafe extern "C" fn kgsl_system_alloc_pages(mut memdesc: *mut kgsl_memdesc, mut pages: *mut *mut *mut page) -> i32 {
    let mut local: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut i: i32 = 0 as i32;
    let mut npages: i32 = (((((*(memdesc)).size) >> (((12 as i32)) as u32))) as i32);
    local = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof(((npages) as u64), (8u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut page);
    if (!(!(local).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (npages))) { break '__kf_loop_1; }
            let mut gfp: u32 = (3522 as u32);
            if (!((fatal_signal_pending(get_current())) != 0)) {
                (*(local).wrapping_offset((i) as isize)) = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_pages_noprof(gfp, ((get_order((4096 as u64))) as u32));
    {
    }
} else {
    _res = alloc_pages_noprof(gfp, ((get_order((4096 as u64))) as u32));
}
_res } };
            } else {
                (*(local).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
            }
            if (!(!((*(local).wrapping_offset((i) as isize))).is_null())) {
                {
                    i = ((i).wrapping_sub((1 as i32)));
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                        if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                        __free_pages((*(local).wrapping_offset((i) as isize)), ((get_order((4096 as u64))) as u32));
                    }
                }
                kvfree(((local) as *const core::ffi::c_void));
                return ((12 as i32)).wrapping_neg();
            }
            kgsl_page_sync((*(memdesc)).dev, (*(local).wrapping_offset((i) as isize)), (4096 as u64), (((1 as i32)) as u32));
        }
    }
    (*(pages)) = local;
    (*(memdesc)).page_count = ((npages) as u32);
    return npages;
}

// source line 1741
unsafe extern "C" fn kgsl_alloc_secure_pages(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut count: i32 = 0 as i32;
    let mut sgt: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ret: i32 = 0 as i32;
    size = ((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    if (((!((size) != 0))) || (((size) > ((((!((0 as u32)))) as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    kgsl_memdesc_init(device, memdesc, flags);
    atomic_or(((r#priv) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    (*(memdesc)).size = size;
    if (((((r#priv) as u64)) & ((512 as u64)))) != 0 {
        (*(memdesc)).ops = (((&raw const (kgsl_secure_system_ops))) as *const kgsl_memdesc_ops);
        count = kgsl_system_alloc_pages(memdesc, (((&raw mut (pages))) as *mut *mut *mut page));
    } else {
        (*(memdesc)).ops = (((&raw const (kgsl_secure_page_ops))) as *const kgsl_memdesc_ops);
        count = _kgsl_alloc_pages(memdesc, (((&raw mut (pages))) as *mut *mut *mut page));
    }
    if ((count) < ((0 as i32))) {
        return count;
    }
    sgt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sg_table);
    if (!(!(sgt).is_null())) {
        (*(memdesc)).pages = pages;
        _kgsl_free_pages(memdesc);
        return ((12 as i32)).wrapping_neg();
    }
    ret = sg_alloc_table_from_pages(sgt, pages, ((count) as u32), (0 as u32), size, (3264 as u32));
    if (ret) != 0 {
        kfree(((sgt) as *const core::ffi::c_void));
        (*(memdesc)).pages = pages;
        _kgsl_free_pages(memdesc);
        return ret;
    }
    kvfree(((pages) as *const core::ffi::c_void));
    (*(memdesc)).sgt = sgt;
    ret = kgsl_lock_sgt(sgt, size);
    if (ret) != 0 {
        if ((ret) != (((99 as i32)).wrapping_neg())) {
            kgsl_free_pages_from_sgt(memdesc);
        }
        sg_free_table(sgt);
        kfree(((sgt) as *const core::ffi::c_void));
        (*(memdesc)).sgt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
        return ret;
    }
    KGSL_STATS_ADD(size, (((&raw mut ((kgsl_driver).stats).secure)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).secure_max)) as *mut atomic64_t));
    return (0 as i32);
}

// source line 1805
unsafe extern "C" fn kgsl_allocate_secure(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    return kgsl_alloc_secure_pages(device, memdesc, size, flags, r#priv);
}

// source line 1818
unsafe extern "C" fn kgsl_alloc_pages(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    let mut pages: *mut *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut page);
    let mut count: i32 = 0 as i32;
    size = ((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    if (((!((size) != 0))) || (((size) > ((((!((0 as u32)))) as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    kgsl_memdesc_init(device, memdesc, flags);
    atomic_or(((r#priv) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    (*(memdesc)).size = size;
    if (((((r#priv) as u64)) & ((512 as u64)))) != 0 {
        (*(memdesc)).ops = (((&raw const (kgsl_system_ops))) as *const kgsl_memdesc_ops);
        count = kgsl_system_alloc_pages(memdesc, (((&raw mut (pages))) as *mut *mut *mut page));
    } else {
        (*(memdesc)).ops = (((&raw const (kgsl_page_ops))) as *const kgsl_memdesc_ops);
        count = _kgsl_alloc_pages(memdesc, (((&raw mut (pages))) as *mut *mut *mut page));
    }
    if ((count) < ((0 as i32))) {
        return count;
    }
    (*(memdesc)).pages = pages;
    KGSL_STATS_ADD(size, (((&raw mut ((kgsl_driver).stats).page_alloc)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).page_alloc_max)) as *mut atomic64_t));
    return (0 as i32);
}

// source line 1852
unsafe extern "C" fn _kgsl_alloc_contiguous(mut dev: *mut device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut attrs: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut phys: u64 = 0 as u64;
    let mut ptr: *mut core::ffi::c_void = dma_alloc_attrs(dev, size, (((&raw mut (phys))) as *mut u64), (3264 as u32), attrs);
    if (!(!(ptr).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(memdesc)).size = size;
    (*(memdesc)).dev = dev;
    (*(memdesc)).hostptr = ptr;
    (*(memdesc)).physaddr = phys;
    (*(memdesc)).gpuaddr = phys;
    (*(memdesc)).attrs = attrs;
    ret = kgsl_memdesc_sg_dma(memdesc, phys, size);
    if (ret) != 0 {
        dma_free_attrs(dev, size, ptr, phys, attrs);
    }
    return ret;
}

// source line 1878
unsafe extern "C" fn kgsl_alloc_contiguous(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    size = ((((size).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))));
    if (((!((size) != 0))) || (((size) > ((((!((0 as u32)))) as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    kgsl_memdesc_init(device, memdesc, flags);
    atomic_or(((r#priv) as i32), (((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t));
    (*(memdesc)).ops = (((&raw const (kgsl_contiguous_ops))) as *const kgsl_memdesc_ops);
    ret = _kgsl_alloc_contiguous((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), memdesc, size, (0 as u64));
    if (!((ret) != 0)) {
        KGSL_STATS_ADD(size, (((&raw mut ((kgsl_driver).stats).coherent)) as *mut atomic64_t), (((&raw mut ((kgsl_driver).stats).coherent_max)) as *mut atomic64_t));
    }
    return ret;
}

// source line 1901
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_allocate_user(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    if ((((*(device)).mmu).r#type) == ((((1 as i32)) as u32))) {
        return kgsl_alloc_contiguous(device, memdesc, size, flags, r#priv);
    } else {
        if (((flags) & ((8 as u64)))) != 0 {
            return kgsl_allocate_secure(device, memdesc, size, flags, r#priv);
        }
    }
    return kgsl_alloc_pages(device, memdesc, size, flags, r#priv);
}

// source line 1913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_allocate_kernel(mut device: *mut kgsl_device, mut memdesc: *mut kgsl_memdesc, mut size: u64, mut flags: u64, mut r#priv: u32) -> i32 {
    let mut ret: i32 = kgsl_allocate_user(device, memdesc, size, flags, r#priv);
    if (ret) != 0 {
        return ret;
    }
    if ((*((*(memdesc)).ops)).map_kernel).is_some() {
        ret = (((*((*(memdesc)).ops)).map_kernel).unwrap_unchecked())(memdesc);
        if (ret) != 0 {
            kgsl_sharedmem_free(memdesc);
            return ret;
        }
    }
    return (0 as i32);
}

// source line 1933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_memdesc_init_fixed(mut device: *mut kgsl_device, mut pdev: *mut platform_device, mut resource: *const u8, mut memdesc: *mut kgsl_memdesc) -> i32 {
    let mut entry: [u32; 2] = core::mem::zeroed::<[u32; 2]>();
    if (of_property_read_u32_array(((((*(pdev)).dev).of_node) as *const device_node), resource, (((&raw mut (entry))) as *mut u32), (((2 as i32)) as u64))) != 0 {
        return ((19 as i32)).wrapping_neg();
    }
    kgsl_memdesc_init(device, memdesc, (0 as u64));
    (*(memdesc)).physaddr = (((*((((&raw mut (entry))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64);
    (*(memdesc)).size = (((*((((&raw mut (entry))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64);
    return kgsl_memdesc_sg_dma(memdesc, (((*((((&raw mut (entry))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as u64), (((*((((&raw mut (entry))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as u64));
}

// source line 1950
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_allocate_global_fixed(mut device: *mut kgsl_device, mut resource: *const u8, mut name: *const u8) -> *mut kgsl_memdesc {
    let mut gmd: *mut kgsl_global_memdesc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_global_memdesc);
    let mut ret: i32 = 0 as i32;
    if (!(!(gmd).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    ret = kgsl_memdesc_init_fixed(device, (*(device)).pdev, resource, (((&raw mut (*(gmd)).memdesc)) as *mut kgsl_memdesc));
    if (ret) != 0 {
        kfree(((gmd) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    atomic_set((((&raw mut ((*(gmd)).memdesc).r#priv)) as *mut atomic_t), (((2 as u64)) as i32));
    (*(gmd)).name = name;
    list_add_tail((((&raw mut (*(gmd)).node)) as *mut list_head), (((&raw mut (*(device)).globals)) as *mut list_head));
    kgsl_mmu_map_global(device, (((&raw mut (*(gmd)).memdesc)) as *mut kgsl_memdesc), (0 as u32));
    return (((&raw mut (*(gmd)).memdesc)) as *mut kgsl_memdesc);
}

// source line 1980
unsafe extern "C" fn kgsl_allocate_secure_global(mut device: *mut kgsl_device, mut size: u64, mut flags: u64, mut r#priv: u32, mut name: *const u8) -> *mut kgsl_memdesc {
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    let mut ret: i32 = 0 as i32;
    md = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_global_memdesc);
    if (!(!(md).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    { let __old = r#priv; let __nv = (__old | ((((514 as u64)) as u32))); r#priv = __nv; __nv };
    ret = kgsl_allocate_secure(device, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc), size, flags, r#priv);
    if (ret) != 0 {
        kfree(((md) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    (*(md)).name = name;
    list_add_tail((((&raw mut (*(md)).node)) as *mut list_head), (((&raw mut (*(device)).globals)) as *mut list_head));
    kgsl_mmu_map_global(device, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc), (0 as u32));
    kgsl_trace_gpu_mem_total(device, ((((*(md)).memdesc).size) as i64));
    return (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc);
}

// source line 2017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_allocate_global(mut device: *mut kgsl_device, mut size: u64, mut padding: u32, mut flags: u64, mut r#priv: u32, mut name: *const u8) -> *mut kgsl_memdesc {
    let mut ret: i32 = 0 as i32;
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    if (((flags) & ((8 as u64)))) != 0 {
        return kgsl_allocate_secure_global(device, size, flags, r#priv, name);
    }
    md = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((232u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut kgsl_global_memdesc);
    if (!(!(md).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    { let __old = r#priv; let __nv = (__old | ((((514 as u64)) as u32))); r#priv = __nv; __nv };
    ret = kgsl_allocate_kernel(device, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc), size, flags, r#priv);
    if (ret) != 0 {
        kfree(((md) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut kgsl_memdesc);
    }
    (*(md)).name = name;
    list_add_tail((((&raw mut (*(md)).node)) as *mut list_head), (((&raw mut (*(device)).globals)) as *mut list_head));
    kgsl_mmu_map_global(device, (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc), padding);
    kgsl_trace_gpu_mem_total(device, ((((*(md)).memdesc).size) as i64));
    return (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc);
}

// source line 2057
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_free_globals(mut device: *mut kgsl_device) {
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    let mut tmp: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    {
        { { let __v: *mut kgsl_global_memdesc = { {
}
((((((((*((((&raw mut (*(device)).globals)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; md = __v; __v }; { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(md)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut kgsl_global_memdesc = tmp; md = __v; __v }; { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(tmp)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(md)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).globals)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            kgsl_sharedmem_free((((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc));
            list_del((((&raw mut (*(md)).node)) as *mut list_head));
            kfree(((md) as *const core::ffi::c_void));
        }
    }
}

