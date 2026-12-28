// ===========================================================================
// LAYER 1: Module Core Logic — kgsl_util
// Source: qcom/opensource/graphics-kernel/kgsl_util.c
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
    pub static mut kgsl_va_minidump_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.priority = (((2147483647 as u32)) as i32);
__init.notifier_call = Some(kgsl_va_minidump_callback);
__init } };
}
use __globals::kgsl_va_minidump_nb;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_genpd_is_enabled(mut dev: *mut device) -> bool {
    let mut genpd: *mut generic_pm_domain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut generic_pm_domain);
    if (((((IS_ERR_OR_NULL(((dev) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(dev)).pm_domain) as *const core::ffi::c_void))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    genpd = pd_to_genpd((*(dev)).pm_domain);
    return (({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(genpd)).status)) as *mut u32)) as *const u32)) as *const u32) }) == ((0 as u32)));
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_of_clk_by_name(mut clks: *mut clk_bulk_data, mut count: i32, mut id: *const u8) -> *mut clk {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((!(clks).is_null()) && (((i) < (count))))) { break '__kf_loop_1; }
            if (!((strcmp(((*(clks).wrapping_offset((i) as isize))).id, id)) != 0)) {
                return ((*(clks).wrapping_offset((i) as isize))).clk;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_regulator_set_voltage(mut dev: *mut device, mut reg: *mut regulator, mut voltage: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if IS_ERR_OR_NULL(((reg) as *const core::ffi::c_void)) {
        return (0 as i32);
    }
    ret = regulator_set_voltage(reg, ((voltage) as i32), (((2147483647 as u32)) as i32));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Regulator set voltage:%d failed:%d\n\0".as_ptr()) as *const u8), voltage, ret);
 };
    }
    return ret;
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_clk_set_rate(mut clks: *mut clk_bulk_data, mut num_clks: i32, mut id: *const u8, mut rate: u64) -> i32 {
    let mut clk: *mut clk = kgsl_of_clk_by_name(clks, num_clks, id);
    if (!(!(clk).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    return clk_set_rate(clk, rate);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_scm_gpu_init_regs(mut dev: *mut device, mut gpu_req: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (!((gpu_req) != 0)) {
        return ((95 as i32)).wrapping_neg();
    }
    ret = qcom_scm_kgsl_init_regs(gpu_req);
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Scm call for requests:0x%x failed with ret:: %d\n\0".as_ptr()) as *const u8), gpu_req, ret);
 };
    }
    return ret;
}

// source line 103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_zap_shader_load(mut dev: *mut device, mut name: *const u8) -> i32 {
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut mem_np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut fw: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut mem_region: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut mem_phys: u64 = 0 as u64;
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut mem_size: i64 = 0 as i64;
    let mut ret: i32 = 0 as i32;
    '__lbl_out: {
        mem_region = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        np = of_get_child_by_name((((*(dev)).of_node) as *const device_node), ((b"zap-shader\0".as_ptr()) as *const u8));
        if (!(!(np).is_null())) {
            { {
}
_dev_err(((dev) as *const device), ((b"zap-shader node not found. Please update the device tree\n\0".as_ptr()) as *const u8));
 };
            return ((19 as i32)).wrapping_neg();
        }
        mem_np = of_parse_phandle(((np) as *const device_node), ((b"memory-region\0".as_ptr()) as *const u8), (0 as i32));
        of_node_put(np);
        if (!(!(mem_np).is_null())) {
            { {
}
_dev_err(((dev) as *const device), ((b"Couldn't parse the mem-region from the zap-shader node\n\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        ret = of_address_to_resource(mem_np, (0 as i32), (((&raw mut (res))) as *mut resource));
        of_node_put(mem_np);
        if (ret) != 0 {
            return ret;
        }
        ret = request_firmware((((&raw mut (fw))) as *mut *const firmware), name, dev);
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Couldn't load the firmware %s\n\0".as_ptr()) as *const u8), name);
 };
            return ret;
        }
        mem_size = qcom_mdt_get_size(fw);
        if ((mem_size) < ((0 as i64))) {
            ret = ((mem_size) as i32);
            break '__lbl_out;
        }
        if ((((mem_size) as u64)) > (resource_size((((((&raw mut (res))) as *mut resource)) as *const resource)))) {
            ret = ((7 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        mem_phys = (res).start;
        mem_region = memremap(mem_phys, ((mem_size) as u64), (((4 as i32)) as u64));
        if (!(!(mem_region).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        ret = qcom_mdt_load(dev, fw, name, (13 as i32), mem_region, mem_phys, ((mem_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        if (ret) != 0 {
            { {
}
_dev_err(((dev) as *const device), ((b"Error %d while loading the MDT\n\0".as_ptr()) as *const u8), ret);
 };
            break '__lbl_out;
        }
        ret = qcom_scm_pas_auth_and_reset((((13 as i32)) as u32));
    } // label: out
    if !(mem_region).is_null() {
        memunmap(mem_region);
    }
    release_firmware(fw);
    return ret;
    0 as i32
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_zap_shader_unload(mut dev: *mut device) -> i32 {
    let mut ret: i32 = qcom_scm_pas_shutdown_retry((((13 as i32)) as u32));
    if (ret) != 0 {
        { {
}
_dev_err(((dev) as *const device), ((b"Error %d while PAS shutdown\n\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hwlock(mut lock: *mut cpu_gpu_lock) -> i32 {
    let mut timeout: u64 = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((1000 as i32)) as u32))));
    (*(lock)).cpu_req = (((1 as i32)) as u32);
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*(lock)).turn = (0 as u32);
    {
        {
        }
        core::arch::asm!("dsb sy", options(nostack));
    }
    '__kf_loop_1: while ((((*(lock)).gpu_req) != 0) && ((((*(lock)).turn) == ((0 as u32))))) {
        cpu_relax();
        {
            {
            }
            core::arch::asm!("dsb ld", options(nostack));
        }
        if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((timeout).wrapping_sub(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)))) as i64)) < ((0 as i64))))) {
            break '__kf_loop_1;
        }
    }
    if ((((*(lock)).gpu_req) != 0) && ((((*(lock)).turn) == ((0 as u32))))) {
        return ((16 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_hwunlock(mut lock: *mut cpu_gpu_lock) {
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (*(lock)).cpu_req = (0 as u32);
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_to_minidump(mut name: *mut u8, mut virt_addr: u64, mut phy_addr: u64, mut size: u64) {
    let mut md_entry: md_region = { let mut __init: md_region = core::mem::zeroed();
__init };
    let mut ret: i32 = 0 as i32;
    if (!(msm_minidump_enabled())) {
        return;
    }
    scnprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((name) as *const u8));
    (md_entry).virt_addr = virt_addr;
    (md_entry).phys_addr = phy_addr;
    (md_entry).size = size;
    ret = msm_minidump_add_region((((((&raw mut (md_entry))) as *mut md_region)) as *const md_region));
    if ((((ret) < ((0 as i32)))) && (((ret) != (((17 as i32)).wrapping_neg())))) {
        { {
}
_printk(((b"\x013kgsl: Failed to register %s with minidump:%d\n\0".as_ptr()) as *const u8), name, ret) };
    }
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_remove_from_minidump(mut name: *mut u8, mut virt_addr: u64, mut phy_addr: u64, mut size: u64) {
    let mut md_entry: md_region = { let mut __init: md_region = core::mem::zeroed();
__init };
    let mut ret: i32 = 0 as i32;
    if (!(msm_minidump_enabled())) {
        return;
    }
    scnprintf((((&raw mut (md_entry).name)) as *mut u8), (13u64), ((name) as *const u8));
    (md_entry).virt_addr = virt_addr;
    (md_entry).phys_addr = phy_addr;
    (md_entry).size = size;
    ret = msm_minidump_remove_region((((((&raw mut (md_entry))) as *mut md_region)) as *const md_region));
    if ((((ret) < ((0 as i32)))) && (((ret) != (((2 as i32)).wrapping_neg())))) {
        { {
}
_printk(((b"\x013kgsl: Failed to remove %s from minidump\n\0".as_ptr()) as *const u8), name) };
    }
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_add_va_to_minidump(mut dev: *mut device, mut name: *const u8, mut ptr: *mut core::ffi::c_void, mut size: u64) -> i32 {
    let mut entry: va_md_entry = { let mut __init: va_md_entry = core::mem::zeroed();
__init.vaddr = (0 as u64);
__init };
    let mut ret: i32 = 0 as i32;
    scnprintf((((&raw mut (entry).owner)) as *mut u8), (32u64), name);
    (entry).vaddr = ((ptr) as u64);
    (entry).size = ((size) as u32);
    ret = qcom_va_md_add_region((((&raw mut (entry))) as *mut va_md_entry));
    if ((ret) < ((0 as i32))) {
        { {
}
_dev_err(((dev) as *const device), ((b"Failed to register %s with va_minidump: %d\n\0".as_ptr()) as *const u8), name, ret);
 };
    }
    return ret;
}

// source line 282
unsafe extern "C" fn kgsl_add_driver_data_to_va_minidump(mut device: *mut kgsl_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut pt: *mut kgsl_pagetable = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_pagetable);
    let mut ctxt: *mut adreno_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_context);
    let mut p: *mut kgsl_process_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_process_private);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    ret = kgsl_add_va_to_minidump((*(device)).dev, ((b"kgsl_driver\0".as_ptr()) as *const u8), (((((&raw mut (kgsl_driver))) as *mut kgsl_driver)) as *mut core::ffi::c_void), (1208u64));
    if (ret) != 0 {
        return ret;
    }
    if !((*(device)).scratch).is_null() {
        ret = kgsl_add_va_to_minidump((*(device)).dev, ((b"kgsl_scratch\0".as_ptr()) as *const u8), (*((*(device)).scratch)).hostptr, (*((*(device)).scratch)).size);
        if (ret) != 0 {
            return ret;
        }
    }
    ret = kgsl_add_va_to_minidump((*(device)).dev, ((b"kgsl_memstore\0".as_ptr()) as *const u8), (*((*(device)).memstore)).hostptr, (*((*(device)).memstore)).size);
    if (ret) != 0 {
        return ret;
    }
    spin_lock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
    {
        ctxt = { {
}
((((((((*((((&raw mut (*(adreno_dev)).active_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_context = { {
}
(((((((((*(ctxt)).active_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1592 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_context) }; ctxt = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ctxt)).active_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(adreno_dev)).active_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            snprintf((((&raw mut (name))) as *mut u8), (32u64), ((b"kgsl_adreno_ctx_%d\0".as_ptr()) as *const u8), ((*(ctxt)).base).id);
            ret = kgsl_add_va_to_minidump((*(device)).dev, (((((&raw mut (name))) as *mut u8)) as *const u8), ((ctxt) as *mut core::ffi::c_void), (2080u64));
            if (ret) != 0 {
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock((((&raw mut (*(adreno_dev)).active_list_lock)) as *mut spinlock));
    _raw_read_lock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    {
        p = { {
}
((((((((*((((&raw mut (kgsl_driver).process_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut kgsl_process_private = { {
}
(((((((((*(p)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((80 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_process_private) }; p = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(p)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).process_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            snprintf((((&raw mut (name))) as *mut u8), (32u64), ((b"kgsl_proc_priv_%d\0".as_ptr()) as *const u8), pid_nr((*(p)).pid));
            ret = kgsl_add_va_to_minidump((*(device)).dev, (((((&raw mut (name))) as *mut u8)) as *const u8), ((p) as *mut core::ffi::c_void), (584u64));
            if (ret) != 0 {
                break '__kf_loop_2;
            }
        }
    }
    _raw_read_unlock((((&raw mut (kgsl_driver).proclist_lock)) as *mut rwlock));
    spin_lock((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock));
    {
        pt = { {
}
((((((((*((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut kgsl_pagetable = { {
}
(((((((((*(pt)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut kgsl_pagetable) }; pt = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pt)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (kgsl_driver).pagetable_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            snprintf((((&raw mut (name))) as *mut u8), (32u64), ((b"kgsl_pgtable_%d\0".as_ptr()) as *const u8), (*(pt)).name);
            ret = kgsl_add_va_to_minidump((*(device)).dev, (((((&raw mut (name))) as *mut u8)) as *const u8), ((pt) as *mut core::ffi::c_void), (192u64));
            if (ret) != 0 {
                break '__kf_loop_3;
            }
        }
    }
    spin_unlock((((&raw mut (kgsl_driver).ptlock)) as *mut spinlock));
    return ret;
}

// source line 342
unsafe extern "C" fn kgsl_va_minidump_callback(mut nb: *mut notifier_block, mut action: u64, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut adreno_dev: *mut adreno_device = { {
}
((((((((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut gpudev: *const adreno_gpudev = (*((*(adreno_dev)).gpucore)).gpudev;
    if (kgsl_add_driver_data_to_va_minidump((*((((&raw mut (kgsl_driver).devp)) as *mut *mut kgsl_device)).wrapping_offset(((0 as i32)) as isize)))) != 0 {
        return (32770 as i32);
    }
    if ((((*(gpudev)).add_to_va_minidump).unwrap_unchecked())(adreno_dev)) != 0 {
        return (32770 as i32);
    }
    return (1 as i32);
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_qcom_va_md_register(mut device: *mut kgsl_device) {
    let mut ret: i32 = 0 as i32;
    if (!(qcom_va_md_enabled())) {
        return;
    }
    ret = qcom_va_md_register(((b"KGSL\0".as_ptr()) as *const u8), (((&raw mut (kgsl_va_minidump_nb))) as *mut notifier_block));
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to register notifier with va_minidump: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn kgsl_qcom_va_md_unregister(mut device: *mut kgsl_device) {
    let mut ret: i32 = 0 as i32;
    if (!(qcom_va_md_enabled())) {
        return;
    }
    ret = qcom_va_md_unregister(((b"KGSL\0".as_ptr()) as *const u8), (((&raw mut (kgsl_va_minidump_nb))) as *mut notifier_block));
    if (ret) != 0 {
        { {
}
_dev_err((((*(device)).dev) as *const device), ((b"Failed to unregister notifier with va_minidump: %d\n\0".as_ptr()) as *const u8), ret);
 };
    }
}

