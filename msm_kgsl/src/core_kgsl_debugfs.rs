// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_debugfs
// Source: qcom/opensource/graphics-kernel/kgsl_debugfs.c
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
    pub static mut kgsl_debugfs_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    #[unsafe(no_mangle)]
    pub static mut mempools_debugfs: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut proc_d_debugfs: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static _isdb_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_isdb_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static globals_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(globals_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static _pool_size_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_pool_size_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _reserved_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_reserved_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static _page_count_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(_page_count_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static process_mem_seq_fops: seq_operations = unsafe { { let mut __init: seq_operations = core::mem::zeroed();
__init.start = Some(process_mem_seq_start);
__init.stop = Some(process_mem_seq_stop);
__init.next = Some(process_mem_seq_next);
__init.show = Some(process_mem_seq_show);
__init } };
    pub static process_mem_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(process_mem_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(process_mem_release);
__init } };
    pub static vbo_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(vbo_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(process_mem_release);
__init } };
}
pub use __globals::kgsl_debugfs_dir;
pub use __globals::mempools_debugfs;
use __globals::proc_d_debugfs;
use __globals::_isdb_fops;
use __globals::globals_fops;
use __globals::_pool_size_fops;
use __globals::_reserved_fops;
use __globals::_page_count_fops;
use __globals::process_mem_seq_fops;
use __globals::process_mem_fops;
use __globals::vbo_fops;

// source line 18
unsafe extern "C" fn kgsl_qdss_gfx_register_probe(mut device: *mut kgsl_device) {
    let mut res: *mut resource = platform_get_resource_byname((*(device)).pdev, (((512 as i32)) as u32), ((b"qdss_gfx\0".as_ptr()) as *const u8));
    if ((res) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut resource))) {
        return;
    }
    (*(device)).qdss_gfx_virt = devm_ioremap((((&raw mut (*((*(device)).pdev)).dev)) as *mut device), (*(res)).start, resource_size(((res) as *const resource)));
    if (((*(device)).qdss_gfx_virt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { {
}
_dev_warn((((*(device)).dev) as *const device), ((b"qdss_gfx ioremap failed\n\0".as_ptr()) as *const u8));
 };
    }
}

// source line 35
unsafe extern "C" fn _isdb_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    if (((*(device)).qdss_gfx_virt) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        kgsl_qdss_gfx_register_probe(device);
    }
    (*(device)).set_isdb_breakpoint = ((if (val) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    return (0 as i32);
}

// source line 46
unsafe extern "C" fn _isdb_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    (*(val)) = (((if ((((*(device)).set_isdb_breakpoint) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u64);
    return (0 as i32);
}

// source line 129
unsafe extern "C" fn _isdb_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_isdb_get), Some(_isdb_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 56
unsafe extern "C" fn globals_show(mut s: *mut seq_file, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = (((*(s)).private) as *mut kgsl_device);
    let mut md: *mut kgsl_global_memdesc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_global_memdesc);
    {
        md = { {
}
((((((((*((((&raw mut (*(device)).globals)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut kgsl_global_memdesc = { {
}
(((((((((*(md)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((216 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_global_memdesc) }; md = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(md)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(device)).globals)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut memdesc: *mut kgsl_memdesc = (((&raw mut (*(md)).memdesc)) as *mut kgsl_memdesc);
            let mut flags: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((64 as u64)))) != ((0 as u64))) { (112 as i32) } else { (45 as i32) })) as u8);
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((if (!(((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((16777216 as u64)))) != ((0 as u64))))) { (119 as i32) } else { (45 as i32) })) as u8);
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((if (((kgsl_memdesc_is_secured(((memdesc) as *const kgsl_memdesc))) as i32)) != 0 { (115 as i32) } else { (45 as i32) })) as u8);
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((256 as u64)))) != ((0 as u64))) { (114 as i32) } else { (45 as i32) })) as u8);
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((if ((((((atomic_read((((((&raw mut (*(memdesc)).r#priv)) as *mut atomic_t)) as *const atomic_t))) as u64)) & ((128 as u64)))) != ((0 as u64))) { (117 as i32) } else { (45 as i32) })) as u8);
            (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (0 as u8);
            seq_printf(s, ((b"0x%pK-0x%pK %16llu %5s %s\n\0".as_ptr()) as *const u8), (((*(memdesc)).gpuaddr) as *mut u64), (((((((*(memdesc)).gpuaddr).wrapping_add((*(memdesc)).size))).wrapping_sub((((1 as i32)) as u64)))) as *mut u64), (*(memdesc)).size, (((&raw mut (flags))) as *mut u8), (*(md)).name);
        }
    }
    return (0 as i32);
}

// source line 136
unsafe extern "C" fn globals_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(globals_show), (*(inode)).i_private);
}

// source line 84
unsafe extern "C" fn _pool_size_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    (*(val)) = ((kgsl_pool_size_total()) as u64);
    return (0 as i32);
}

// source line 140
unsafe extern "C" fn _pool_size_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(_pool_size_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 142
unsafe extern "C" fn _reserved_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(kgsl_pool_reserved_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 144
unsafe extern "C" fn _page_count_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(kgsl_pool_page_count_get), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 97
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_pool_init_debugfs(mut pool_debugfs: *mut dentry, mut name: *mut u8, mut pool: *mut core::ffi::c_void) {
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pool_debugfs = debugfs_create_dir(((name) as *const u8), mempools_debugfs);
    if IS_ERR_OR_NULL(((pool_debugfs) as *const core::ffi::c_void)) {
        { let mut __ret_warn_on: i32 = (((!((!(((pool_debugfs) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to create debugfs dir for %s\n\0".as_ptr()) as *const u8), name);
    __kabi_asm_msm_kgsl_kgsl_debugfs_66();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        pool_debugfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return;
    }
    dentry = debugfs_create_file_full(((b"reserved\0".as_ptr()) as *const u8), (((292 as i32)) as u16), pool_debugfs, pool, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_reserved_fops))) as *const file_operations));
    { let mut __ret_warn_on: i32 = (((!((!(IS_ERR_OR_NULL(((dentry) as *const core::ffi::c_void))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to create 'reserved' file for %s\n\0".as_ptr()) as *const u8), name);
    __kabi_asm_msm_kgsl_kgsl_debugfs_67();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    dentry = debugfs_create_file_full(((b"count\0".as_ptr()) as *const u8), (((292 as i32)) as u16), pool_debugfs, pool, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_page_count_fops))) as *const file_operations));
    { let mut __ret_warn_on: i32 = (((!((!(IS_ERR_OR_NULL(((dentry) as *const core::ffi::c_void))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to create 'count' file for %s\n\0".as_ptr()) as *const u8), name);
    __kabi_asm_msm_kgsl_kgsl_debugfs_68();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 124
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_debugfs_init(mut device: *mut kgsl_device) {
    let mut snapshot_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    if IS_ERR_OR_NULL(((kgsl_debugfs_dir) as *const core::ffi::c_void)) {
        return;
    }
    (*(device)).d_debugfs = debugfs_create_dir((*(device)).name, kgsl_debugfs_dir);
    debugfs_create_file_full(((b"globals\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(device)).d_debugfs, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (globals_fops))) as *const file_operations));
    snapshot_dir = debugfs_create_dir(((b"snapshot\0".as_ptr()) as *const u8), kgsl_debugfs_dir);
    debugfs_create_file_full(((b"break_isdb\0".as_ptr()) as *const u8), (((420 as i32)) as u16), snapshot_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_isdb_fops))) as *const file_operations));
}

// source line 142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_device_debugfs_close(mut device: *mut kgsl_device) {
    debugfs_remove((*(device)).d_debugfs);
}

// source line 147
unsafe extern "C" fn memtype_str(mut memtype: i32) -> *const u8 {
    if ((memtype) == ((0 as i32))) {
        return ((b"gpumem\0".as_ptr()) as *const u8);
    } else {
        if ((memtype) == ((3 as i32))) {
            return ((b"usermem\0".as_ptr()) as *const u8);
        } else {
            if ((memtype) == ((4 as i32))) {
                return ((b"ion\0".as_ptr()) as *const u8);
            }
        }
    }
    return ((b"unknown\0".as_ptr()) as *const u8);
}

// source line 159
unsafe extern "C" fn get_alignflag(mut m: *const kgsl_memdesc) -> u8 {
    let mut align: u32 = kgsl_memdesc_get_align(m);
    if ((align) >= ((((20 as i32)) as u32))) {
        return (((76 as i32)) as u8);
    } else {
        if ((align) >= ((((16 as i32)) as u32))) {
            return (((108 as i32)) as u8);
        }
    }
    return (((45 as i32)) as u8);
}

// source line 170
unsafe extern "C" fn get_cacheflag(mut m: *const kgsl_memdesc) -> u8 {
    static table: [u8; 4] = unsafe { { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((45 as i32)) as u8);
__init[1] = (((117 as i32)) as u8);
__init[3] = (((98 as i32)) as u8);
__init[2] = (((116 as i32)) as u8);
__init } };
    return (*((((&raw const (table))) as *const u8)).wrapping_offset((kgsl_memdesc_get_cachemode(m)) as isize));
}

// source line 183
unsafe extern "C" fn print_mem_entry(mut data: *mut core::ffi::c_void, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut s: *mut seq_file = ((data) as *mut seq_file);
    let mut entry: *mut kgsl_mem_entry = ((ptr) as *mut kgsl_mem_entry);
    let mut flags: [u8; 11] = core::mem::zeroed::<[u8; 11]>();
    let mut usage: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut m: *mut kgsl_memdesc = (((&raw mut (*(entry)).memdesc)) as *mut kgsl_memdesc);
    let mut usermem_type: u32 = kgsl_memdesc_usermem_type(((m) as *const kgsl_memdesc));
    let mut egl_surface_count: i32 = (0 as i32);
    let mut egl_image_count: i32 = (0 as i32);
    let mut inode_number: u64 = (0 as u64);
    let mut map_count: u32 = ((atomic_read((((((&raw mut (*(entry)).map_count)) as *mut atomic_t)) as *const atomic_t))) as u32);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((if (((kgsl_memdesc_is_global(((m) as *const kgsl_memdesc))) as i32)) != 0 { (103 as i32) } else { (45 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((45 as i32)) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((if (!(((((*(m)).flags) & ((16777216 as u64)))) != 0)) { (119 as i32) } else { (45 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = get_alignflag(((m) as *const kgsl_memdesc));
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = get_cacheflag(((m) as *const kgsl_memdesc));
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((if (((kgsl_memdesc_use_cpu_map(((m) as *const kgsl_memdesc))) as i32)) != 0 { (112 as i32) } else { (45 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((6 as i32)) as isize)) = (((if (map_count) != 0 { (89 as i32) } else { (78 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((7 as i32)) as isize)) = (((if (((kgsl_memdesc_is_secured(((m) as *const kgsl_memdesc))) as i32)) != 0 { (115 as i32) } else { (45 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((8 as i32)) as isize)) = (((45 as i32)) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((9 as i32)) as isize)) = (((if ((((*(m)).flags) & ((17179869184 as u64)))) != 0 { (118 as i32) } else { (45 as i32) })) as u8);
    (*((((&raw mut (flags))) as *mut u8)).wrapping_offset(((10 as i32)) as isize)) = (0 as u8);
    kgsl_get_memory_usage((((&raw mut (usage))) as *mut u8), (16u64), (*(m)).flags);
    if ((usermem_type) == ((((4 as i32)) as u32))) {
        kgsl_get_egl_counts(entry, (((&raw mut (egl_surface_count))) as *mut i32), (((&raw mut (egl_image_count))) as *mut i32));
        inode_number = kgsl_get_dmabuf_inode_number(entry);
    }
    seq_printf(s, ((b"%pK %pK %16llu %5d %10s %10s %16s %5d %10d %6d %6d %10lu\0".as_ptr()) as *const u8), (((*(m)).gpuaddr) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (*(m)).size, (*(entry)).id, (((&raw mut (flags))) as *mut u8), memtype_str(((usermem_type) as i32)), (((&raw mut (usage))) as *mut u8), (if !((*(m)).sgt).is_null() { (*((*(m)).sgt)).nents } else { (0 as u32) }), map_count, egl_surface_count, egl_image_count, inode_number);
    if (((((*((((&raw mut (*(entry)).metadata)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
        seq_printf(s, ((b" %s\0".as_ptr()) as *const u8), (((&raw mut (*(entry)).metadata)) as *mut u8));
    }
    seq_putc(s, (((10 as i32)) as u8));
    return (0 as i32);
}

// source line 235
unsafe extern "C" fn process_mem_seq_find(mut s: *mut seq_file, mut ptr: *mut core::ffi::c_void, mut pos: i64) -> *mut kgsl_mem_entry {
    let mut entry: *mut kgsl_mem_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut id: i32 = 0 as i32;
    let mut temp_pos: i64 = 0 as i64;
    '__lbl_found: {
        entry = ((ptr) as *mut kgsl_mem_entry);
        private = (((*(s)).private) as *mut kgsl_process_private);
        id = (0 as i32);
        temp_pos = (((1 as i32)) as i64);
        if ((entry) != ((((((1 as i32)) as *mut core::ffi::c_void)) as *mut kgsl_mem_entry))) {
            id = (((((*(entry)).id).wrapping_add((((1 as i32)) as u32)))) as i32);
        }
        spin_lock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
        {
            entry = ((idr_get_next((((&raw mut (*(private)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { { let __old = id; let __nv = (__old).wrapping_add(1); id = __nv; __old }; { let __v: *mut kgsl_mem_entry = ((idr_get_next((((&raw mut (*(private)).mem_idr)) as *mut idr), (((&raw mut (id))) as *mut i32))) as *mut kgsl_mem_entry); entry = __v; __v } }; { let __old = temp_pos; let __nv = (__old).wrapping_add(1); temp_pos = __nv; __old } }; }
                if !(!(entry).is_null()) { break '__kf_loop_1; }
                if ((((temp_pos) == (pos))) && (!(kgsl_mem_entry_get(entry)).is_null())) {
                    spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
                    break '__lbl_found;
                }
            }
        }
        spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry);
    } // label: found
    if ((ptr) != ((((1 as i32)) as *mut core::ffi::c_void))) {
        kgsl_mem_entry_put(((ptr) as *mut kgsl_mem_entry));
    }
    return entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_mem_entry)
}

// source line 266
unsafe extern "C" fn process_mem_seq_start(mut s: *mut seq_file, mut pos: *mut i64) -> *mut core::ffi::c_void {
    let mut seq_file_offset: i64 = (*(pos));
    if ((seq_file_offset) == ((0 as i64))) {
        return (((1 as i32)) as *mut core::ffi::c_void);
    } else {
        return ((process_mem_seq_find(s, (((1 as i32)) as *mut core::ffi::c_void), seq_file_offset)) as *mut core::ffi::c_void);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 277
unsafe extern "C" fn process_mem_seq_stop(mut s: *mut seq_file, mut ptr: *mut core::ffi::c_void) {
    if ((!(ptr).is_null()) && (((ptr) != ((((1 as i32)) as *mut core::ffi::c_void))))) {
        kgsl_mem_entry_put(((ptr) as *mut kgsl_mem_entry));
    }
}

// source line 283
unsafe extern "C" fn process_mem_seq_next(mut s: *mut seq_file, mut ptr: *mut core::ffi::c_void, mut pos: *mut i64) -> *mut core::ffi::c_void {
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return ((process_mem_seq_find(s, ptr, (((1 as i32)) as i64))) as *mut core::ffi::c_void);
}

// source line 290
unsafe extern "C" fn process_mem_seq_show(mut s: *mut seq_file, mut ptr: *mut core::ffi::c_void) -> i32 {
    if ((ptr) == ((((1 as i32)) as *mut core::ffi::c_void))) {
        seq_printf(s, ((b"%16s %16s %16s %5s %10s %10s %16s %5s %10s %6s %6s %10s\n\0".as_ptr()) as *const u8), ((b"gpuaddr\0".as_ptr()) as *mut u8), ((b"useraddr\0".as_ptr()) as *mut u8), ((b"size\0".as_ptr()) as *mut u8), ((b"id\0".as_ptr()) as *mut u8), ((b"flags\0".as_ptr()) as *mut u8), ((b"type\0".as_ptr()) as *mut u8), ((b"usage\0".as_ptr()) as *mut u8), ((b"sglen\0".as_ptr()) as *mut u8), ((b"mapcnt\0".as_ptr()) as *mut u8), ((b"eglsrf\0".as_ptr()) as *mut u8), ((b"eglimg\0".as_ptr()) as *mut u8), ((b"inode\0".as_ptr()) as *mut u8));
        return (0 as i32);
    } else {
        return print_mem_entry(((s) as *mut core::ffi::c_void), ptr);
    }
    0 as i32
}

// source line 308
unsafe extern "C" fn process_mem_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pid: i32 = (((((*(inode)).i_private) as u64)) as i32);
    let mut s: *mut seq_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut seq_file);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    private = kgsl_process_private_find(pid);
    if (!(!(private).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = seq_open(file, (((&raw const (process_mem_seq_fops))) as *const seq_operations));
    if (ret) != 0 {
        kgsl_process_private_put(private);
    } else {
        s = (((*(file)).private_data) as *mut seq_file);
        (*(s)).private = ((private) as *mut core::ffi::c_void);
    }
    return ret;
}

// source line 331
unsafe extern "C" fn process_mem_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut private: *mut kgsl_process_private = (((*((((*(file)).private_data) as *mut seq_file))).private) as *mut kgsl_process_private);
    if !(private).is_null() {
        kgsl_process_private_put(private);
    }
    return seq_release(inode, file);
}

// source line 350
unsafe extern "C" fn print_vbo_ranges(mut id: i32, mut ptr: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) -> i32 {
    kgsl_memdesc_print_vbo_ranges(((ptr) as *mut kgsl_mem_entry), ((data) as *mut seq_file));
    return (0 as i32);
}

// source line 356
unsafe extern "C" fn vbo_print(mut s: *mut seq_file, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut private: *mut kgsl_process_private = (((*(s)).private) as *mut kgsl_process_private);
    seq_puts(s, ((b"id    child range\n\0".as_ptr()) as *const u8));
    spin_lock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
    idr_for_each((((((&raw mut (*(private)).mem_idr)) as *mut idr)) as *const idr), Some(print_vbo_ranges), ((s) as *mut core::ffi::c_void));
    spin_unlock((((&raw mut (*(private)).mem_lock)) as *mut spinlock));
    return (0 as i32);
}

// source line 369
unsafe extern "C" fn vbo_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut pid: i32 = (((((*(inode)).i_private) as u64)) as i32);
    let mut private: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut ret: i32 = 0 as i32;
    private = kgsl_process_private_find(pid);
    if (!(!(private).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    ret = single_open(file, Some(vbo_print), ((private) as *mut core::ffi::c_void));
    if (ret) != 0 {
        kgsl_process_private_put(private);
    }
    return ret;
}

// source line 404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_process_init_debugfs(mut private: *mut kgsl_process_private) {
    let mut name: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    snprintf((((&raw mut (name))) as *mut u8), (16u64), ((b"%d\0".as_ptr()) as *const u8), pid_nr((*(private)).pid));
    (*(private)).debug_root = debugfs_create_dir((((((&raw mut (name))) as *mut u8)) as *const u8), proc_d_debugfs);
    if __kforge_is_err((((*(private)).debug_root) as *const core::ffi::c_void)) {
        { let mut __ret_do_once: bool = (!((!(!(((b"Unable to create debugfs dir for %s\n\0".as_ptr()) as *mut u8)).is_null()))));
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
    __warn_printk((((((&raw mut (name))) as *mut u8)) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_debugfs_69();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
        (*(private)).debug_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        return;
    }
    dentry = debugfs_create_file_full(((b"mem\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(private)).debug_root, ((((pid_nr((*(private)).pid)) as u64)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (process_mem_fops))) as *const file_operations));
    if __kforge_is_err(((dentry) as *const core::ffi::c_void)) {
        { let mut __ret_do_once: bool = (!((!(!(((b"Unable to create 'mem' file for %s\n\0".as_ptr()) as *mut u8)).is_null()))));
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
    __warn_printk((((((&raw mut (name))) as *mut u8)) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_debugfs_70();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}
((core::hint::unlikely(__ret_do_once)) as i64) };
    }
    debugfs_create_file_full(((b"vbos\0".as_ptr()) as *const u8), (((292 as i32)) as u16), (*(private)).debug_root, ((((pid_nr((*(private)).pid)) as u64)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (vbo_fops))) as *const file_operations));
}

// source line 429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_core_debugfs_init() {
    let mut debug_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    kgsl_debugfs_dir = debugfs_create_dir(((b"kgsl\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
    if IS_ERR_OR_NULL(((kgsl_debugfs_dir) as *const core::ffi::c_void)) {
        return;
    }
    debug_dir = debugfs_create_dir(((b"debug\0".as_ptr()) as *const u8), kgsl_debugfs_dir);
    proc_d_debugfs = debugfs_create_dir(((b"proc\0".as_ptr()) as *const u8), kgsl_debugfs_dir);
    debugfs_create_bool(((b"strict_memory\0".as_ptr()) as *const u8), (((420 as i32)) as u16), debug_dir, (((&raw mut (kgsl_sharedmem_noretry_flag))) as *mut bool));
    mempools_debugfs = debugfs_create_dir(((b"mempools\0".as_ptr()) as *const u8), kgsl_debugfs_dir);
    if IS_ERR_OR_NULL(((mempools_debugfs) as *const core::ffi::c_void)) {
        return;
    }
    dentry = debugfs_create_file_full(((b"pool_size\0".as_ptr()) as *const u8), (((292 as i32)) as u16), mempools_debugfs, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (_pool_size_fops))) as *const file_operations));
    { let mut __ret_warn_on: i32 = (((!((!(IS_ERR_OR_NULL(((dentry) as *const core::ffi::c_void))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"Unable to create 'pool_size' file for mempools\n\0".as_ptr()) as *const u8));
    __kabi_asm_msm_kgsl_kgsl_debugfs_71();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
}

// source line 456
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_core_debugfs_close() {
    debugfs_remove(kgsl_debugfs_dir);
}

