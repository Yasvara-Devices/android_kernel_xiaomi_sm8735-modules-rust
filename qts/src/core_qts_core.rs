// ===========================================================================
// LAYER 1: Module Core Logic — qts_core
// Source: qcom/opensource/touch-drivers/qts/qts_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_qts_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut qts_data_entries: *mut qts_data_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data_entries);
    #[unsafe(no_mangle)]
    pub static mut active_panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    pub static mut trusted_touch_enable_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"trusted_touch_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(trusted_touch_enable_show);
__init.store = Some(trusted_touch_enable_store);
__init } };
    pub static mut trusted_touch_event_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"trusted_touch_event\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(trusted_touch_event_show);
__init.store = Some(trusted_touch_event_store);
__init } };
    pub static mut trusted_touch_type_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"trusted_touch_type\0".as_ptr()) as *const u8);
__init.attr.mode = (((436 as i32)) as u16);
__init.show = Some(trusted_touch_type_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut trusted_touch_device_path_attr: kobj_attribute = unsafe { { let mut __init: kobj_attribute = core::mem::zeroed();
__init.attr.name = ((b"trusted_touch_device_path\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(trusted_touch_device_path_show);
__init.store = (Option::<unsafe extern "C" fn(*mut kobject, *mut kobj_attribute, *const u8, u64) -> i64>::None);
__init } };
    pub static mut qts_attributes: [*mut attribute; 5] = unsafe { { let mut __init: [*mut attribute; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (trusted_touch_enable_attr).attr)) as *mut attribute);
__init[1] = (((&raw mut (trusted_touch_event_attr).attr)) as *mut attribute);
__init[2] = (((&raw mut (trusted_touch_type_attr).attr)) as *mut attribute);
__init[3] = (((&raw mut (trusted_touch_device_path_attr).attr)) as *mut attribute);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut qts_attribute_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (qts_attributes))) as *mut *mut attribute);
__init } };
}
use __globals::qts_data_entries;
pub use __globals::active_panel;
use __globals::trusted_touch_enable_attr;
use __globals::trusted_touch_event_attr;
use __globals::trusted_touch_type_attr;
use __globals::trusted_touch_device_path_attr;
use __globals::qts_attributes;
use __globals::qts_attribute_group;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qts_client_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qts_client_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qts_client_unregister: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qts_client_unregister ; .previous");

// source line 45
#[inline(always)]
unsafe extern "C" fn qts_get_spi_controller(mut spi_dev: *mut spi_device) -> *mut spi_controller {
    return (*(spi_dev)).controller;
}

// source line 51
unsafe extern "C" fn qts_vm_get_acl(mut vm_name: u32) -> *mut gh_acl_desc {
    let mut acl_desc: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut vmid: u16 = 0 as u16;
    ghd_rm_get_vmid(vm_name, (((&raw mut (vmid))) as *mut u16));
    acl_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_acl_desc);
    if (!(!(acl_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_acl_desc);
    }
    core::ptr::write_unaligned(((&raw mut (*(acl_desc)).n_acl_entries)) as *mut u32, (((1 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).vmid)) as *mut u16, vmid);
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(acl_desc)).acl_entries)) as *mut gh_acl_entry)).wrapping_offset(((0 as i32)) as isize))).perms)) as *mut u8, (((6 as u64)) as u8));
    return acl_desc;
}

// source line 74
unsafe extern "C" fn qts_vm_get_sgl(mut vm_info: *mut trusted_touch_vm_info) -> *mut gh_sgl_desc {
    let mut sgl_desc: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut i: i32 = 0 as i32;
    sgl_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((6 as u64)).wrapping_add((((((*(vm_info)).iomem_list_size) as u64)).wrapping_mul((16 as u64))))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((6 as u64)).wrapping_add((((((*(vm_info)).iomem_list_size) as u64)).wrapping_mul((16 as u64))))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_sgl_desc);
    if (!(!(sgl_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_sgl_desc);
    }
    (*(sgl_desc)).n_sgl_entries = (*(vm_info)).iomem_list_size;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(vm_info)).iomem_list_size))) { break '__kf_loop_1; }
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl_desc)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((i) as isize))).ipa_base)) as *mut u64, (((*((*(vm_info)).iomem_bases).wrapping_offset((i) as isize))) as u64));
            core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(sgl_desc)).sgl_entries)) as *mut gh_sgl_entry)).wrapping_offset((i) as isize))).size)) as *mut u64, (((*((*(vm_info)).iomem_sizes).wrapping_offset((i) as isize))) as u64));
        }
    }
    return sgl_desc;
}

// source line 94
unsafe extern "C" fn qts_populate_vm_info_iomem(mut qts_data: *mut qts_data) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut gpio: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut num_regs: i32 = 0 as i32;
    let mut num_sizes: i32 = 0 as i32;
    let mut num_gpios: i32 = 0 as i32;
    let mut list_size: i32 = 0 as i32;
    let mut res: resource = core::mem::zeroed::<resource>();
    let mut np: *mut device_node = (*((*(qts_data)).dev)).of_node;
    let mut vm_info: *mut trusted_touch_vm_info = (*(qts_data)).vm_info;
    num_regs = of_property_count_u32_elems(((np) as *const device_node), ((b"qts,trusted-touch-io-bases\0".as_ptr()) as *const u8));
    if ((num_regs) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Invalid number of IO regions specified\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    num_sizes = of_property_count_u32_elems(((np) as *const device_node), ((b"qts,trusted-touch-io-sizes\0".as_ptr()) as *const u8));
    if ((num_sizes) < ((0 as i32))) {
        { {
}
_printk(((b"\x013%s: Invalid number of IO regions specified\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_regs) != (num_sizes)) {
        { {
}
_printk(((b"\x013%s: IO bases and sizes array lengths mismatch\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    num_gpios = of_count_phandle_with_args(((np) as *const device_node), ((b"qts,trusted-touch-vm-gpio-list\0".as_ptr()) as *const u8), ((b"#gpio-cells\0".as_ptr()) as *const u8));
    if ((num_gpios) < ((0 as i32))) {
        { {
}
_printk(((b"\x014%s: Ignoring invalid trusted gpio list: %d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8), num_gpios) };
        num_gpios = (0 as i32);
    }
    list_size = ((num_regs).wrapping_add(num_gpios));
    (*(vm_info)).iomem_list_size = ((list_size) as u32);
    (*(vm_info)).iomem_bases = ((devm_kcalloc((*(qts_data)).dev, ((list_size) as u64), (4u64), (3264 as u32))) as *mut u32);
    if (!(!((*(vm_info)).iomem_bases).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(vm_info)).iomem_sizes = ((devm_kcalloc((*(qts_data)).dev, ((list_size) as u64), (4u64), (3264 as u32))) as *mut u32);
    if (!(!((*(vm_info)).iomem_sizes).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (num_gpios))) { break '__kf_loop_1; }
            gpio = of_get_named_gpio(((np) as *const device_node), ((b"qts,trusted-touch-vm-gpio-list\0".as_ptr()) as *const u8), i);
            if ((((gpio) < ((0 as i32)))) || ((!(gpio_is_valid(gpio))))) {
                { {
}
_printk(((b"\x013%s: Invalid gpio %d at position %d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8), gpio, i) };
                return gpio;
            }
            if (!(msm_gpio_get_pin_address(((gpio) as u32), (((&raw mut (res))) as *mut resource)))) {
                { {
}
_printk(((b"\x013%s: Failed to retrieve gpio-%d resource\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8), gpio) };
                return ((61 as i32)).wrapping_neg();
            }
            (*((*(vm_info)).iomem_bases).wrapping_offset((i) as isize)) = (((res).start) as u32);
            (*((*(vm_info)).iomem_sizes).wrapping_offset((i) as isize)) = ((resource_size((((((&raw mut (res))) as *mut resource)) as *const resource))) as u32);
        }
    }
    rc = of_property_read_u32_array(((np) as *const device_node), ((b"qts,trusted-touch-io-bases\0".as_ptr()) as *const u8), (((((*(vm_info)).iomem_bases).wrapping_offset((i) as isize))) as *mut u32), ((((list_size).wrapping_sub(i))) as u64));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to read trusted touch io bases:%d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    rc = of_property_read_u32_array(((np) as *const device_node), ((b"qts,trusted-touch-io-sizes\0".as_ptr()) as *const u8), (((((*(vm_info)).iomem_sizes).wrapping_offset((i) as isize))) as *mut u32), ((((list_size).wrapping_sub(i))) as u64));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to read trusted touch io sizes:%d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info_iomem\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    return (0 as i32);
}

// source line 170
unsafe extern "C" fn qts_populate_vm_info(mut qts_data: *mut qts_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vm_info: *mut trusted_touch_vm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut trusted_touch_vm_info);
    let mut np: *mut device_node = (*((*(qts_data)).dev)).of_node;
    vm_info = ((devm_kzalloc((*(qts_data)).dev, (72u64), (3264 as u32))) as *mut trusted_touch_vm_info);
    if (!(!(vm_info).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(qts_data)).vm_info = vm_info;
    (*(vm_info)).vm_name = (((2 as i32)) as u32);
    rc = of_property_read_u32(((np) as *const device_node), ((b"qts,trusted-touch-spi-irq\0".as_ptr()) as *const u8), (((&raw mut (*(vm_info)).hw_irq)) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to read trusted touch SPI irq:%d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    rc = qts_populate_vm_info_iomem(qts_data);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to read trusted touch mmio ranges:%d\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info\0".as_ptr()) as *const u8), rc) };
        return rc;
    }
    rc = of_property_read_string(((np) as *const device_node), ((b"qts,trusted-touch-type\0".as_ptr()) as *const u8), (((&raw mut (*(vm_info)).trusted_touch_type)) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x014%s: No trusted touch type selection mode\n\0".as_ptr()) as *const u8), ((b"qts_populate_vm_info\0".as_ptr()) as *const u8)) };
        (*(vm_info)).mem_tag = (((1 as i32)) as u32);
        (*(vm_info)).irq_label = (((1 as i32)) as u32);
        rc = (0 as i32);
    } else {
        if (!((strcmp((*(vm_info)).trusted_touch_type, ((b"primary\0".as_ptr()) as *const u8))) != 0)) {
            (*(vm_info)).mem_tag = (((1 as i32)) as u32);
            (*(vm_info)).irq_label = (((1 as i32)) as u32);
        } else {
            if (!((strcmp((*(vm_info)).trusted_touch_type, ((b"secondary\0".as_ptr()) as *const u8))) != 0)) {
                (*(vm_info)).mem_tag = (((2 as i32)) as u32);
                (*(vm_info)).irq_label = (((2 as i32)) as u32);
            }
        }
    }
    return (0 as i32);
}

// source line 212
unsafe extern "C" fn qts_vm_deinit(mut qts_data: *mut qts_data) {
    if !((*((*(qts_data)).vm_info)).mem_cookie).is_null() {
        gh_mem_notifier_unregister((*((*(qts_data)).vm_info)).mem_cookie);
    }
}

// source line 218
unsafe extern "C" fn qts_trusted_touch_get_vm_state(mut qts_data: *mut qts_data) -> i32 {
    return atomic_read((((((&raw mut (*((*(qts_data)).vm_info)).vm_state)) as *mut atomic_t)) as *const atomic_t));
}

// source line 223
unsafe extern "C" fn qts_trusted_touch_set_vm_state(mut qts_data: *mut qts_data, mut state: i32) {
    (0 as i32);
    atomic_set((((&raw mut (*((*(qts_data)).vm_info)).vm_state)) as *mut atomic_t), state);
}

// source line 758
unsafe extern "C" fn qts_trusted_touch_abort_pvm(mut qts_data: *mut qts_data) {
    let mut rc: i32 = (0 as i32);
    let mut vm_state: i32 = qts_trusted_touch_get_vm_state(qts_data);
    if ((vm_state) >= ((14 as i32))) {
        { {
}
_printk(((b"\x013%s: Invalid driver state: %d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_abort_pvm\0".as_ptr()) as *const u8), vm_state) };
        return;
    }
    let __kf_sw_s_1: usize = match ((vm_state) as i128) {
        8 => 0,
        9 => 1,
        5 => 2,
        6 => 3,
        10 => 4,
        3 => 5,
        4 => 6,
        7 => 7,
        11 => 8,
        2 => 9,
        1 => 10,
        12 => 11,
        0 => 12,
        13 => 13,
        _ => 14,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 3 {
            rc = gh_irq_reclaim((*((*(qts_data)).vm_info)).irq_label);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: failed to reclaim irq on pvm rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_abort_pvm\0".as_ptr()) as *const u8), rc) };
                return;
            }
        }
        if __kf_sw_s_1 <= 7 {
            if ((*((*(qts_data)).vm_info)).vm_mem_handle) != 0 {
                rc = ghd_rm_mem_reclaim((*((*(qts_data)).vm_info)).vm_mem_handle, (0 as u8));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: failed to reclaim iomem on pvm rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_abort_pvm\0".as_ptr()) as *const u8), rc) };
                    qts_trusted_touch_set_vm_state(qts_data, (7 as i32));
                    return;
                }
                (*((*(qts_data)).vm_info)).vm_mem_handle = (0 as u32);
            }
        }
        if __kf_sw_s_1 <= 9 {
            if (((*(qts_data)).vendor_ops).enable_touch_irq).is_some() {
                ((((*(qts_data)).vendor_ops).enable_touch_irq).unwrap_unchecked())((*(qts_data)).vendor_data, ((1 as i32)) != 0);
            }
        }
        if __kf_sw_s_1 <= 11 {
            qts_bus_put(qts_data);
        }
        if __kf_sw_s_1 <= 13 {
            atomic_set((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t), (0 as i32));
        }
    }
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_abort_status)) as *mut atomic_t), (0 as i32));
    qts_trusted_touch_set_vm_state(qts_data, (0 as i32));
}

// source line 819
unsafe extern "C" fn qts_clk_prepare_enable(mut qts_data: *mut qts_data) -> i32 {
    let mut ret: i32 = clk_prepare_enable((*(qts_data)).iface_clk);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013%s: error on clk_prepare_enable(iface_clk):%d\n\0".as_ptr()) as *const u8), ((b"qts_clk_prepare_enable\0".as_ptr()) as *const u8), ret) };
        return ret;
    }
    ret = clk_prepare_enable((*(qts_data)).core_clk);
    if (ret) != 0 {
        clk_disable_unprepare((*(qts_data)).iface_clk);
        { {
}
_printk(((b"\x013%s: error clk_prepare_enable(core_clk):%d\n\0".as_ptr()) as *const u8), ((b"qts_clk_prepare_enable\0".as_ptr()) as *const u8), ret) };
    }
    return ret;
}

// source line 837
unsafe extern "C" fn qts_clk_disable_unprepare(mut qts_data: *mut qts_data) {
    clk_disable_unprepare((*(qts_data)).core_clk);
    clk_disable_unprepare((*(qts_data)).iface_clk);
}

// source line 843
unsafe extern "C" fn qts_bus_get(mut qts_data: *mut qts_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (*(qts_data)).schedule_suspend {
        cancel_work_sync((((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct));
    }
    if (*(qts_data)).schedule_resume {
        cancel_work_sync((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct));
    }
    reinit_completion((((&raw mut (*(qts_data)).trusted_touch_powerdown)) as *mut completion));
    qts_enable_reg(qts_data, ((1 as i32)) != 0);
    if (((*(qts_data)).bus_type) == ((((1 as i32)) as u32))) {
        dev = ((*((*((*(qts_data)).client)).adapter)).dev).parent;
    } else {
        dev = ((*(qts_get_spi_controller((*(qts_data)).spi))).dev).parent;
    }
    mutex_lock((((&raw mut (*(qts_data)).qts_clk_io_ctrl_mutex)) as *mut mutex));
    rc = pm_runtime_get_sync(dev);
    if ((((((rc) >= ((0 as i32)))) && ((((*(qts_data)).core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk)))))) && ((((*(qts_data)).iface_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        rc = qts_clk_prepare_enable(qts_data);
        if (rc) != 0 {
            pm_runtime_put_sync(dev);
        }
    }
    mutex_unlock((((&raw mut (*(qts_data)).qts_clk_io_ctrl_mutex)) as *mut mutex));
    return rc;
}

// source line 875
unsafe extern "C" fn qts_bus_put(mut qts_data: *mut qts_data) {
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    if (((*(qts_data)).bus_type) == ((((1 as i32)) as u32))) {
        dev = ((*((*((*(qts_data)).client)).adapter)).dev).parent;
    } else {
        dev = ((*(qts_get_spi_controller((*(qts_data)).spi))).dev).parent;
    }
    mutex_lock((((&raw mut (*(qts_data)).qts_clk_io_ctrl_mutex)) as *mut mutex));
    if (((((*(qts_data)).core_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk)))) && ((((*(qts_data)).iface_clk) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut clk))))) {
        qts_clk_disable_unprepare(qts_data);
    }
    pm_runtime_put_sync(dev);
    mutex_unlock((((&raw mut (*(qts_data)).qts_clk_io_ctrl_mutex)) as *mut mutex));
    complete((((&raw mut (*(qts_data)).trusted_touch_powerdown)) as *mut completion));
    qts_enable_reg(qts_data, ((0 as i32)) != 0);
}

// source line 893
unsafe extern "C" fn qts_vm_get_vmid(mut vmid: u16) -> *mut gh_notify_vmid_desc {
    let mut vmid_desc: *mut gh_notify_vmid_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_notify_vmid_desc);
    vmid_desc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((8 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut gh_notify_vmid_desc);
    if (!(!(vmid_desc).is_null())) {
        return ((__kforge_err_ptr(((((12 as i32)) as i64)) as i64)) as *mut gh_notify_vmid_desc);
    }
    core::ptr::write_unaligned(((&raw mut (*(vmid_desc)).n_vmid_entries)) as *mut u16, (((1 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut ((*((((&raw mut (*(vmid_desc)).vmid_entries)) as *mut gh_notify_vmid_entry)).wrapping_offset(((0 as i32)) as isize))).vmid)) as *mut u16, vmid);
    return vmid_desc;
}

// source line 907
unsafe extern "C" fn qts_trusted_touch_pvm_vm_mode_disable(mut qts_data: *mut qts_data) {
    let mut rc: i32 = 0 as i32;
    '__lbl_error: {
        rc = (0 as i32);
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t), (1 as i32));
        if (atomic_read((((((&raw mut (*(qts_data)).trusted_touch_abort_status)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            qts_trusted_touch_abort_pvm(qts_data);
            return;
        }
        if ((qts_trusted_touch_get_vm_state(qts_data)) != ((9 as i32))) {
            { {
}
_printk(((b"\x016%s: all release notifications are not received yet\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_disable\0".as_ptr()) as *const u8)) };
        }
        if (((*(qts_data)).vendor_ops).pre_la_tui_disable).is_some() {
            ((((*(qts_data)).vendor_ops).pre_la_tui_disable).unwrap_unchecked())((*(qts_data)).vendor_data);
        }
        rc = ghd_rm_mem_reclaim((*((*(qts_data)).vm_info)).vm_mem_handle, (0 as u8));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: Trusted touch VM mem reclaim failed rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_disable\0".as_ptr()) as *const u8), rc) };
            break '__lbl_error;
        }
        qts_trusted_touch_set_vm_state(qts_data, (11 as i32));
        (*((*(qts_data)).vm_info)).vm_mem_handle = (0 as u32);
        (0 as i32);
        rc = gh_irq_reclaim((*((*(qts_data)).vm_info)).irq_label);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: failed to reclaim irq on pvm rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_disable\0".as_ptr()) as *const u8), rc) };
            break '__lbl_error;
        }
        qts_trusted_touch_set_vm_state(qts_data, (10 as i32));
        (0 as i32);
        if (((*(qts_data)).vendor_ops).enable_touch_irq).is_some() {
            ((((*(qts_data)).vendor_ops).enable_touch_irq).unwrap_unchecked())((*(qts_data)).vendor_data, ((1 as i32)) != 0);
        }
        qts_trusted_touch_set_vm_state(qts_data, (12 as i32));
        qts_bus_put(qts_data);
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t), (0 as i32));
        qts_trusted_touch_set_vm_state(qts_data, (13 as i32));
        qts_trusted_touch_set_vm_state(qts_data, (0 as i32));
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t), (0 as i32));
        if (((*(qts_data)).vendor_ops).post_la_tui_disable).is_some() {
            ((((*(qts_data)).vendor_ops).post_la_tui_disable).unwrap_unchecked())((*(qts_data)).vendor_data);
        }
        { {
}
_printk(((b"\x016%s: Irq, iomem are reclaimed and trusted touch disabled\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_disable\0".as_ptr()) as *const u8)) };
        return;
    } // label: error
    qts_trusted_touch_abort_handler(qts_data, ((6 as i32)).wrapping_neg());
}

// source line 966
unsafe extern "C" fn qts_vm_irq_on_release_callback(mut data: *mut core::ffi::c_void, mut notif_type: u64, mut label: u32) {
    let mut qts_data: *mut qts_data = ((data) as *mut qts_data);
    if ((notif_type) != ((((1443889170 as i32)) as u64))) {
        { {
}
_printk(((b"\x013%s: invalid notification type\n\0".as_ptr()) as *const u8), ((b"qts_vm_irq_on_release_callback\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((qts_trusted_touch_get_vm_state(qts_data)) == ((7 as i32))) {
        qts_trusted_touch_set_vm_state(qts_data, (9 as i32));
    } else {
        qts_trusted_touch_set_vm_state(qts_data, (8 as i32));
    }
}

// source line 983
unsafe extern "C" fn qts_vm_mem_on_release_handler(mut tag: u32, mut notif_type: u64, mut entry_data: *mut core::ffi::c_void, mut notif_msg: *mut core::ffi::c_void) {
    let mut release_payload: *mut gh_rm_notif_mem_released_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_rm_notif_mem_released_payload);
    let mut vm_info: *mut trusted_touch_vm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut trusted_touch_vm_info);
    let mut qts_data: *mut qts_data = ((entry_data) as *mut qts_data);
    vm_info = (*(qts_data)).vm_info;
    if (!(!(vm_info).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid vm_info\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_on_release_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((notif_type) != ((((1360003090 as i32)) as u64))) {
        { {
}
_printk(((b"\x013%s: Invalid notification type\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_on_release_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((tag) != ((*(vm_info)).mem_tag)) {
        { {
}
_printk(((b"\x013%s: Invalid tag\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_on_release_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    if (((!(!(entry_data).is_null()))) || ((!(!(notif_msg).is_null())))) {
        { {
}
_printk(((b"\x013%s: Invalid data or notification message\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_on_release_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    release_payload = ((notif_msg) as *mut gh_rm_notif_mem_released_payload);
    if ((core::ptr::read_unaligned(((&raw mut (*(release_payload)).mem_handle)) as *const u32)) != ((*(vm_info)).vm_mem_handle)) {
        { {
}
_printk(((b"\x013%s: Invalid mem handle detected\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_on_release_handler\0".as_ptr()) as *const u8)) };
        return;
    }
    if ((qts_trusted_touch_get_vm_state(qts_data)) == ((8 as i32))) {
        qts_trusted_touch_set_vm_state(qts_data, (9 as i32));
    } else {
        qts_trusted_touch_set_vm_state(qts_data, (7 as i32));
    }
}

// source line 1024
unsafe extern "C" fn qts_vm_mem_lend(mut qts_data: *mut qts_data) -> i32 {
    let mut acl_desc: *mut gh_acl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_acl_desc);
    let mut sgl_desc: *mut gh_sgl_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_sgl_desc);
    let mut vmid_desc: *mut gh_notify_vmid_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_notify_vmid_desc);
    let mut mem_handle: u32 = 0 as u32;
    let mut trusted_vmid: u16 = 0 as u16;
    let mut rc: i32 = 0 as i32;
    '__lbl_sgl_error: {
        '__lbl_error: {
            '__lbl_vmid_error: {
                rc = (0 as i32);
                acl_desc = qts_vm_get_acl((((2 as i32)) as u32));
                if __kforge_is_err(((acl_desc) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013%s: Failed to get acl of IO memories for Trusted touch\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_lend\0".as_ptr()) as *const u8)) };
                    rc = ((__kforge_ptr_err(((acl_desc) as *const core::ffi::c_void))) as i32);
                    return rc;
                }
                sgl_desc = qts_vm_get_sgl((*(qts_data)).vm_info);
                if __kforge_is_err(((sgl_desc) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013%s: Failed to get sgl of IO memories for Trusted touch\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_lend\0".as_ptr()) as *const u8)) };
                    rc = ((__kforge_ptr_err(((sgl_desc) as *const core::ffi::c_void))) as i32);
                    break '__lbl_sgl_error;
                }
                rc = ghd_rm_mem_lend((((1 as i32)) as u8), (0 as u8), (((7 as i32)) as u32), acl_desc, sgl_desc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut gh_mem_attr_desc), (((&raw mut (mem_handle))) as *mut u32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: Failed to lend IO memories for Trusted touch rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_lend\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_error;
                }
                (0 as i32);
                qts_trusted_touch_set_vm_state(qts_data, (3 as i32));
                ghd_rm_get_vmid((((2 as i32)) as u32), (((&raw mut (trusted_vmid))) as *mut u16));
                vmid_desc = qts_vm_get_vmid(trusted_vmid);
                rc = gh_rm_mem_notify(mem_handle, (((1 as u64)) as u8), (*((*(qts_data)).vm_info)).mem_tag, vmid_desc);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013%s: Failed to notify mem lend to hypervisor rc:%d\n\0".as_ptr()) as *const u8), ((b"qts_vm_mem_lend\0".as_ptr()) as *const u8), rc) };
                    break '__lbl_vmid_error;
                }
                qts_trusted_touch_set_vm_state(qts_data, (4 as i32));
                (*((*(qts_data)).vm_info)).vm_mem_handle = mem_handle;
            } // label: vmid_error
            kfree(((vmid_desc) as *const core::ffi::c_void));
        } // label: error
        kfree(((sgl_desc) as *const core::ffi::c_void));
    } // label: sgl_error
    kfree(((acl_desc) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1092
unsafe extern "C" fn qts_trusted_touch_pvm_vm_mode_enable(mut qts_data: *mut qts_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vm_info: *mut trusted_touch_vm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut trusted_touch_vm_info);
    let mut lend_irq: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_abort_handler: {
            rc = (0 as i32);
            vm_info = (*(qts_data)).vm_info;
            atomic_set((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t), (1 as i32));
            mutex_lock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
            if (((*(qts_data)).vendor_ops).pre_la_tui_enable).is_some() {
                ((((*(qts_data)).vendor_ops).pre_la_tui_enable).unwrap_unchecked())((*(qts_data)).vendor_data);
            }
            if ((qts_bus_get(qts_data)) < ((0 as i32))) {
                { {
}
_printk(((b"\x013%s: qts_bus_get failed\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_enable\0".as_ptr()) as *const u8)) };
                rc = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            qts_trusted_touch_set_vm_state(qts_data, (1 as i32));
            if (((*(qts_data)).vendor_ops).enable_touch_irq).is_some() {
                ((((*(qts_data)).vendor_ops).enable_touch_irq).unwrap_unchecked())((*(qts_data)).vendor_data, ((0 as i32)) != 0);
            }
            qts_trusted_touch_set_vm_state(qts_data, (2 as i32));
            if (((((*(qts_data)).irq) <= ((0 as i32)))) && ((((*(qts_data)).vendor_ops).get_irq_num).is_some())) {
                (*(qts_data)).irq = ((((*(qts_data)).vendor_ops).get_irq_num).unwrap_unchecked())((*(qts_data)).vendor_data);
            }
            if (((*(qts_data)).irq) > ((0 as i32))) {
                synchronize_irq((((*(qts_data)).irq) as u32));
            }
            if (atomic_read((((((&raw mut (*(qts_data)).delayed_pvm_probe_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                if (((*(qts_data)).vendor_ops).get_irq_num).is_some() {
                    (*(qts_data)).irq = ((((*(qts_data)).vendor_ops).get_irq_num).unwrap_unchecked())((*(qts_data)).vendor_data);
                }
                atomic_set((((&raw mut (*(qts_data)).delayed_tvm_probe_pending)) as *mut atomic_t), (0 as i32));
            }
            lend_irq = (*(qts_data)).irq;
            rc = gh_irq_lend_v2((*(vm_info)).irq_label, (*(vm_info)).vm_name, lend_irq, Some(qts_vm_irq_on_release_callback), ((qts_data) as *mut core::ffi::c_void));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to lend irq\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_enable\0".as_ptr()) as *const u8)) };
                break '__lbl_abort_handler;
            }
            (0 as i32);
            qts_trusted_touch_set_vm_state(qts_data, (5 as i32));
            rc = gh_irq_lend_notify((*(vm_info)).irq_label);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to notify irq\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_enable\0".as_ptr()) as *const u8)) };
                break '__lbl_abort_handler;
            }
            qts_trusted_touch_set_vm_state(qts_data, (6 as i32));
            rc = qts_vm_mem_lend(qts_data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Failed to lend memory\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_enable\0".as_ptr()) as *const u8)) };
                qts_trusted_touch_set_vm_state(qts_data, (6 as i32));
                break '__lbl_abort_handler;
            }
            (0 as i32);
            qts_trusted_touch_set_vm_state(qts_data, (6 as i32));
            if (((*(qts_data)).vendor_ops).post_la_tui_enable).is_some() {
                ((((*(qts_data)).vendor_ops).post_la_tui_enable).unwrap_unchecked())((*(qts_data)).vendor_data);
            }
            mutex_unlock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
            atomic_set((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t), (1 as i32));
            { {
}
_printk(((b"\x016%s: Irq, iomem are lent and trusted touch enabled\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_pvm_vm_mode_enable\0".as_ptr()) as *const u8)) };
            return rc;
        } // label: abort_handler
        qts_trusted_touch_abort_handler(qts_data, ((1 as i32)).wrapping_neg());
    } // label: error
    mutex_unlock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1221
unsafe extern "C" fn qts_handle_trusted_touch_pvm(mut qts_data: *mut qts_data, mut value: i32) -> i32 {
    let mut err: i32 = (0 as i32);
    match ((value) as i128) {
        0 => '__kf_sw_1: {
            if ((((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) && (((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_abort_status)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
                { {
}
_printk(((b"\x013%s: Trusted touch is already disabled\n\0".as_ptr()) as *const u8), ((b"qts_handle_trusted_touch_pvm\0".as_ptr()) as *const u8)) };
                break '__kf_sw_1;
            }
            if ((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                qts_trusted_touch_pvm_vm_mode_disable(qts_data);
            } else {
                { {
}
_printk(((b"\x013%s: Unsupported trusted touch mode\n\0".as_ptr()) as *const u8), ((b"qts_handle_trusted_touch_pvm\0".as_ptr()) as *const u8)) };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if (atomic_read((((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                { {
}
_printk(((b"\x013%s: Trusted touch usecase underway\n\0".as_ptr()) as *const u8), ((b"qts_handle_trusted_touch_pvm\0".as_ptr()) as *const u8)) };
                err = ((16 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
            if ((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
                err = qts_trusted_touch_pvm_vm_mode_enable(qts_data);
            } else {
                { {
}
_printk(((b"\x013%s: Unsupported trusted touch mode\n\0".as_ptr()) as *const u8), ((b"qts_handle_trusted_touch_pvm\0".as_ptr()) as *const u8)) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s: unsupported value: %d\n\0".as_ptr()) as *const u8), ((b"qts_handle_trusted_touch_pvm\0".as_ptr()) as *const u8), value) };
            err = ((22 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    return err;
}

// source line 1264
unsafe extern "C" fn qts_trusted_touch_event_notify(mut qts_data: *mut qts_data, mut event: i32) {
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_event)) as *mut atomic_t), event);
    sysfs_notify((((&raw mut (*((*(qts_data)).dev)).kobj)) as *mut kobject), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"trusted_touch_event\0".as_ptr()) as *const u8));
}

// source line 1270
unsafe extern "C" fn qts_trusted_touch_abort_handler(mut qts_data: *mut qts_data, mut error: i32) {
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_abort_status)) as *mut atomic_t), error);
    { {
}
_printk(((b"\x016%s: TUI session aborted with failure:%d\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_abort_handler\0".as_ptr()) as *const u8), error) };
    qts_trusted_touch_event_notify(qts_data, error);
}

// source line 1285
unsafe extern "C" fn qts_vm_init(mut qts_data: *mut qts_data) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vm_info: *mut trusted_touch_vm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut trusted_touch_vm_info);
    let mut mem_cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_fail: {
        '__lbl_init_fail: {
            rc = (0 as i32);
            rc = qts_populate_vm_info(qts_data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013%s: Cannot setup vm pipeline\n\0".as_ptr()) as *const u8), ((b"qts_vm_init\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_fail;
            }
            vm_info = (*(qts_data)).vm_info;
            mem_cookie = gh_mem_notifier_register((*(vm_info)).mem_tag, Some(qts_vm_mem_on_release_handler), ((qts_data) as *mut core::ffi::c_void));
            if (!(!(mem_cookie).is_null())) {
                { {
}
_printk(((b"\x013%s: Failed to register on release mem notifier\n\0".as_ptr()) as *const u8), ((b"qts_vm_init\0".as_ptr()) as *const u8)) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_init_fail;
            }
            (*(vm_info)).mem_cookie = mem_cookie;
            qts_trusted_touch_set_vm_state(qts_data, (0 as i32));
            return rc;
        } // label: init_fail
        qts_vm_deinit(qts_data);
    } // label: fail
    return rc;
    0 as i32
}

// source line 1329
unsafe extern "C" fn qts_dt_parse_trusted_touch_info(mut qts_data: *mut qts_data) {
    let mut np: *mut device_node = (*((*(qts_data)).dev)).of_node;
    let mut rc: i32 = (0 as i32);
    let mut selection: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut environment: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    rc = of_property_read_string(((np) as *const device_node), ((b"qts,trusted-touch-mode\0".as_ptr()) as *const u8), (((&raw mut (selection))) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: No trusted touch mode selection made\n\0".as_ptr()) as *const u8), ((b"qts_dt_parse_trusted_touch_info\0".as_ptr()) as *const u8)) };
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t), (1 as i32));
        return;
    }
    if (!((strcmp(selection, ((b"vm_mode\0".as_ptr()) as *const u8))) != 0)) {
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t), (0 as i32));
        (0 as i32);
    } else {
        atomic_set((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t), (1 as i32));
        { {
}
_printk(((b"\x013%s: Invalid trusted_touch mode\n\0".as_ptr()) as *const u8), ((b"qts_dt_parse_trusted_touch_info\0".as_ptr()) as *const u8)) };
    }
    rc = of_property_read_string(((np) as *const device_node), ((b"qts,touch-environment\0".as_ptr()) as *const u8), (((&raw mut (environment))) as *mut *const u8));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: No trusted touch mode environment\n\0".as_ptr()) as *const u8), ((b"qts_dt_parse_trusted_touch_info\0".as_ptr()) as *const u8)) };
    }
    (*(qts_data)).touch_environment = environment;
    (*(qts_data)).tui_supported = ((1 as i32)) != 0;
    (0 as i32);
}

// source line 1364
unsafe extern "C" fn qts_trusted_touch_init(mut qts_data: *mut qts_data) {
    let mut rc: i32 = (0 as i32);
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_initialized)) as *mut atomic_t), (0 as i32));
    qts_dt_parse_trusted_touch_info(qts_data);
    if ((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
        return;
    }
    init_completion((((&raw mut (*(qts_data)).trusted_touch_powerdown)) as *mut completion));
    (*(qts_data)).core_clk = devm_clk_get((*((*(qts_data)).dev)).parent, ((b"m-ahb\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(qts_data)).core_clk) as *const core::ffi::c_void)) {
        (*(qts_data)).core_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        { {
}
_printk(((b"\x013%s: core_clk is not defined\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_init\0".as_ptr()) as *const u8)) };
    }
    (*(qts_data)).iface_clk = devm_clk_get((*((*(qts_data)).dev)).parent, ((b"se-clk\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(qts_data)).iface_clk) as *const core::ffi::c_void)) {
        (*(qts_data)).iface_clk = (core::ptr::null_mut::<core::ffi::c_void>() as *mut clk);
        { {
}
_printk(((b"\x013%s: iface_clk is not defined\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_init\0".as_ptr()) as *const u8)) };
    }
    if ((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_mode)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        rc = qts_vm_init(qts_data);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013%s: Failed to init VM\n\0".as_ptr()) as *const u8), ((b"qts_trusted_touch_init\0".as_ptr()) as *const u8)) };
        }
    }
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_initialized)) as *mut atomic_t), (1 as i32));
}

// source line 1400
unsafe extern "C" fn qts_ts_is_primary(mut kobj: *mut kobject) -> bool {
    let mut path: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_primary: bool = false;
    if (!(!(kobj).is_null())) {
        return ((1 as i32)) != 0;
    }
    path = kobject_get_path(((kobj) as *const kobject), (3264 as u32));
    if !(strstr(((path) as *const u8), ((b"primary\0".as_ptr()) as *const u8))).is_null() {
        is_primary = ((1 as i32)) != 0;
    } else {
        is_primary = ((0 as i32)) != 0;
    }
    kfree(((path) as *const core::ffi::c_void));
    return is_primary;
}

// source line 1420
unsafe extern "C" fn qts_adjust_irq_flags(mut in_irq_flag: u32, mut out_irq_flag: *mut u32, mut out_irq_accept_flag: *mut u32) {
    if ((((in_irq_flag) == ((((8 as i32)) as u32)))) || (((in_irq_flag) == ((((4 as i32)) as u32))))) {
        (*(out_irq_flag)) = (((4 as i32)) as u32);
        (*(out_irq_accept_flag)) = (((4 as i32)) as u32);
    } else {
        (*(out_irq_flag)) = (((1 as i32)) as u32);
        (*(out_irq_accept_flag)) = (((1 as i32)) as u32);
    }
}

// source line 1434
unsafe extern "C" fn trusted_touch_enable_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t)) as *const atomic_t)))) as i64);
}

// source line 1446
unsafe extern "C" fn trusted_touch_enable_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut value: u64 = 0 as u64;
    let mut err: i32 = (0 as i32);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    if ((count) > ((((2 as i32)) as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    err = kstrtoul(buf, (((10 as i32)) as u32), (((&raw mut (value))) as *mut u64));
    if ((err) != ((0 as i32))) {
        return ((err) as i64);
    }
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    if (!((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_initialized)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    { {
}
_printk(((b"\x016%s: TUI trusted_touch_enable:%lu\n\0".as_ptr()) as *const u8), ((b"trusted_touch_enable_store\0".as_ptr()) as *const u8), value) };
    err = qts_handle_trusted_touch_pvm(qts_data, ((value) as i32));
    if (err) != 0 {
        { {
}
_printk(((b"\x013%s: Failed to handle trusted touch in pvm\n\0".as_ptr()) as *const u8), ((b"trusted_touch_enable_store\0".as_ptr()) as *const u8)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    err = ((count) as i32);
    return ((err) as i64);
}

// source line 1485
unsafe extern "C" fn trusted_touch_event_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    return ((scnprintf(buf, (4096 as u64), ((b"%d\0".as_ptr()) as *const u8), atomic_read((((((&raw mut (*(qts_data)).trusted_touch_event)) as *mut atomic_t)) as *const atomic_t)))) as i64);
}

// source line 1497
unsafe extern "C" fn trusted_touch_event_store(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut value: u64 = 0 as u64;
    let mut err: i32 = (0 as i32);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    if ((count) > ((((2 as i32)) as u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    err = kstrtoul(buf, (((10 as i32)) as u32), (((&raw mut (value))) as *mut u64));
    if ((err) != ((0 as i32))) {
        return ((err) as i64);
    }
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    if (!((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_initialized)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    if (value) != 0 {
        return ((((5 as i32)).wrapping_neg()) as i64);
    }
    atomic_set((((&raw mut (*(qts_data)).trusted_touch_event)) as *mut atomic_t), ((value) as i32));
    return ((count) as i64);
}

// source line 1525
unsafe extern "C" fn trusted_touch_type_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    return ((scnprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), (*((*(qts_data)).vm_info)).trusted_touch_type)) as i64);
}

// source line 1535
unsafe extern "C" fn trusted_touch_device_path_show(mut kobj: *mut kobject, mut attr: *mut kobj_attribute, mut buf: *mut u8) -> i64 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut path: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut idx: u32 = (((if (((qts_ts_is_primary(kobj)) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32);
    let mut ret: i32 = 0 as i32;
    qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((idx) as isize))) as *mut qts_data);
    if ((!(qts_data).is_null()) && (!((*(qts_data)).dev).is_null())) {
        path = kobject_get_path((((((&raw mut (*((*(qts_data)).dev)).kobj)) as *mut kobject)) as *const kobject), (3264 as u32));
    }
    ret = scnprintf(buf, (4096 as u64), ((b"%s\0".as_ptr()) as *const u8), (if !(path).is_null() { path } else { ((b"\0".as_ptr()) as *mut u8) }));
    kfree(((path) as *const core::ffi::c_void));
    return ((ret) as i64);
}

// source line 1579
unsafe extern "C" fn qts_create_sysfs(mut qts_data: *mut qts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut qts_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    let mut client_kobj: *mut kobject = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kobject);
    qts_kobj = (((&raw mut (*((*(qts_data_entries)).qts_kset)).kobj)) as *mut kobject);
    if (((*(qts_data)).client_type) == ((0 as u32))) {
        client_kobj = kobject_create_and_add(((b"primary\0".as_ptr()) as *const u8), qts_kobj);
        if (!(!(client_kobj).is_null())) {
            { {
}
_printk(((b"\x013%s: primary kobject_create_and_add failed\n\0".as_ptr()) as *const u8), ((b"qts_create_sysfs\0".as_ptr()) as *const u8)) };
            return ((12 as i32)).wrapping_neg();
        }
        ret = sysfs_create_group(client_kobj, (((((&raw mut (qts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013%s: [EX]: sysfs_create_group() failed!!\n\0".as_ptr()) as *const u8), ((b"qts_create_sysfs\0".as_ptr()) as *const u8)) };
            sysfs_remove_group(client_kobj, (((((&raw mut (qts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
            return ((12 as i32)).wrapping_neg();
        }
    } else {
        if (((*(qts_data)).client_type) == ((((1 as i32)) as u32))) {
            client_kobj = kobject_create_and_add(((b"secondary\0".as_ptr()) as *const u8), qts_kobj);
            if (!(!(client_kobj).is_null())) {
                { {
}
_printk(((b"\x013%s: secondary kobject_create_and_add failed\n\0".as_ptr()) as *const u8), ((b"qts_create_sysfs\0".as_ptr()) as *const u8)) };
                return ((12 as i32)).wrapping_neg();
            }
            ret = sysfs_create_group(client_kobj, (((((&raw mut (qts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
            if (ret) != 0 {
                { {
}
_printk(((b"\x013%s: [EX]: sysfs_create_group() failed!!\n\0".as_ptr()) as *const u8), ((b"qts_create_sysfs\0".as_ptr()) as *const u8)) };
                sysfs_remove_group(client_kobj, (((((&raw mut (qts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
                return ((12 as i32)).wrapping_neg();
            }
        }
    }
    (0 as i32);
    return ret;
}

// source line 1621
unsafe extern "C" fn qts_ts_check_dt(mut np: *mut device_node) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut panel: *mut drm_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel);
    count = of_count_phandle_with_args(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    if ((count) <= ((0 as i32))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            node = of_parse_phandle(((np) as *const device_node), ((b"panel\0".as_ptr()) as *const u8), i);
            panel = of_drm_find_panel(((node) as *const device_node));
            of_node_put(node);
            if (!(__kforge_is_err(((panel) as *const core::ffi::c_void)))) {
                active_panel = panel;
                return (0 as i32);
            }
        }
    }
    return ((__kforge_ptr_err(((panel) as *const core::ffi::c_void))) as i32);
}

// source line 1644
unsafe extern "C" fn qts_power_source_init(mut qts_data: *mut qts_data) {
    (*(qts_data)).vdd = regulator_get((*(qts_data)).dev, ((b"vdd\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(qts_data)).vdd) as *const core::ffi::c_void)) {
        (0 as i32);
    }
    (*(qts_data)).avdd = regulator_get((*(qts_data)).dev, ((b"avdd\0".as_ptr()) as *const u8));
    if IS_ERR_OR_NULL((((*(qts_data)).avdd) as *const core::ffi::c_void)) {
        (0 as i32);
    }
}

// source line 1656
unsafe extern "C" fn qts_enable_reg(mut qts_data: *mut qts_data, mut enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_error_avdd_en: {
            ret = (0 as i32);
            if IS_ERR_OR_NULL((((*(qts_data)).vdd) as *const core::ffi::c_void)) {
                { {
}
_printk(((b"\x013%s: vdd is invalid\n\0".as_ptr()) as *const u8), ((b"qts_enable_reg\0".as_ptr()) as *const u8)) };
                return ret;
            }
            if enable {
                ret = regulator_enable((*(qts_data)).vdd);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: enable vdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"qts_enable_reg\0".as_ptr()) as *const u8), ret) };
                    break '__lbl_error;
                }
                if (!(IS_ERR_OR_NULL((((*(qts_data)).avdd) as *const core::ffi::c_void)))) {
                    ret = regulator_enable((*(qts_data)).avdd);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: enable avdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"qts_enable_reg\0".as_ptr()) as *const u8), ret) };
                        break '__lbl_error_avdd_en;
                    }
                }
            } else {
                ret = regulator_disable((*(qts_data)).vdd);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013%s: disable vdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"qts_enable_reg\0".as_ptr()) as *const u8), ret) };
                }
                if (!(IS_ERR_OR_NULL((((*(qts_data)).avdd) as *const core::ffi::c_void)))) {
                    ret = regulator_disable((*(qts_data)).avdd);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013%s: disable avdd regulator failed,ret=%d\n\0".as_ptr()) as *const u8), ((b"qts_enable_reg\0".as_ptr()) as *const u8), ret) };
                    }
                }
            }
            (0 as i32);
            return ret;
        } // label: error_avdd_en
        regulator_disable((*(qts_data)).vdd);
    } // label: error
    return ret;
    0 as i32
}

// source line 1702
unsafe extern "C" fn qts_ts_suspend(mut qts_data: *mut qts_data) {
    let mut rc: i32 = (0 as i32);
    if (*(qts_data)).suspended {
        { {
}
_printk(((b"\x014%s: already in suspend state\n\0".as_ptr()) as *const u8), ((b"qts_ts_suspend\0".as_ptr()) as *const u8)) };
        return;
    }
    if (*(qts_data)).tui_supported {
        if (((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t)) as *const atomic_t))) != 0) || ((atomic_read((((((&raw mut (*(qts_data)).trusted_touch_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
            wait_for_completion_interruptible((((&raw mut (*(qts_data)).trusted_touch_powerdown)) as *mut completion));
        }
    }
    mutex_lock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
    rc = ((((*(qts_data)).vendor_ops).suspend).unwrap_unchecked())((*(qts_data)).vendor_data);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: suspend failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"qts_ts_suspend\0".as_ptr()) as *const u8), rc) };
    }
    (*(qts_data)).suspended = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
}

// source line 1726
unsafe extern "C" fn qts_ts_resume(mut qts_data: *mut qts_data) {
    let mut rc: i32 = (0 as i32);
    if (!((*(qts_data)).suspended)) {
        { {
}
_printk(((b"\x014%s: Already in awake state\n\0".as_ptr()) as *const u8), ((b"qts_ts_resume\0".as_ptr()) as *const u8)) };
        return;
    }
    if (*(qts_data)).tui_supported {
        if (atomic_read((((((&raw mut (*(qts_data)).trusted_touch_transition)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            wait_for_completion_interruptible((((&raw mut (*(qts_data)).trusted_touch_powerdown)) as *mut completion));
        }
    }
    mutex_lock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
    rc = ((((*(qts_data)).vendor_ops).resume).unwrap_unchecked())((*(qts_data)).vendor_data);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s: resume failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"qts_ts_resume\0".as_ptr()) as *const u8), rc) };
    }
    (*(qts_data)).suspended = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex));
}

// source line 1749
unsafe extern "C" fn qts_resume_work(mut work: *mut work_struct) {
    let mut qts_data: *mut qts_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qts_data) };
    qts_ts_resume(qts_data);
}

// source line 1757
unsafe extern "C" fn qts_suspend_work(mut work: *mut work_struct) {
    let mut qts_data: *mut qts_data = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qts_data) };
    qts_ts_suspend(qts_data);
}

// source line 1765
unsafe extern "C" fn qts_panel_notifier_callback(mut tag: u32, mut notification: *mut panel_event_notification, mut client_data: *mut core::ffi::c_void) {
    let mut qts_data: *mut qts_data = ((client_data) as *mut qts_data);
    if (!(!(notification).is_null())) {
        { {
}
_printk(((b"\x013%s: Invalid notification\n\0".as_ptr()) as *const u8), ((b"qts_panel_notifier_callback\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    match (((*(notification)).notif_type) as i128) {
        2 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                (0 as i32);
            } else {
                if (*(qts_data)).schedule_resume {
                    queue_work((*(qts_data)).ts_workqueue, (((&raw mut (*(qts_data)).resume_work)) as *mut work_struct));
                } else {
                    qts_ts_resume(qts_data);
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            if ((*(notification)).notif_data).early_trigger {
                if (*(qts_data)).schedule_resume {
                    cancel_work_sync((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct));
                }
                if (*(qts_data)).schedule_suspend {
                    queue_work((*(qts_data)).ts_workqueue, (((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct));
                } else {
                    qts_ts_suspend(qts_data);
                }
            } else {
                (0 as i32);
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (0 as i32);
            break '__kf_sw_1;
        },
    }
}

// source line 1822
unsafe extern "C" fn qts_ts_register_for_panel_events(mut qts_data: *mut qts_data) {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((*(qts_data)).client_type) != ((0 as u32))) {
        { {
}
_printk(((b"\x013%s: Invalid touch type\n\0".as_ptr()) as *const u8), ((b"qts_ts_register_for_panel_events\0".as_ptr()) as *const u8)) };
        return;
    }
    cookie = panel_event_notifier_register((((1 as i32)) as u32), (0 as u32), (*(qts_data)).panel, Some(qts_panel_notifier_callback), ((qts_data) as *mut core::ffi::c_void));
    if (!(!(cookie).is_null())) {
        { {
}
_printk(((b"\x013%s: Failed to register for panel events\n\0".as_ptr()) as *const u8), ((b"qts_ts_register_for_panel_events\0".as_ptr()) as *const u8)) };
        return;
    }
    (0 as i32);
    (*(qts_data)).notifier_cookie = cookie;
}

// source line 1844
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qts_client_register(mut qts_vendor_data: *mut qts_vendor_data) -> i32 {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    let mut dp: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_qts_register_end: {
        rc = (0 as i32);
        if (!(!(qts_data_entries).is_null())) {
            (0 as i32);
            qts_data_entries = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((960u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((960u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qts_data_entries);
            if (!(!(qts_data_entries).is_null())) {
                { {
}
_printk(((b"\x013%s: mem allocation failed\n\0".as_ptr()) as *const u8), ((b"qts_client_register\0".as_ptr()) as *const u8)) };
                return ((517 as i32)).wrapping_neg();
            }
            {
                __mutex_init((((&raw mut (*(qts_data_entries)).qts_data_entries_lock)) as *mut mutex), ((b"&qts_data_entries->qts_data_entries_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            (*(qts_data_entries)).qts_kset = kset_create_and_add(((b"qts\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const kset_uevent_ops), kernel_kobj);
            if (!(!((*(qts_data_entries)).qts_kset).is_null())) {
                { {
}
_printk(((b"\x013%s: qts kset create failed\n\0".as_ptr()) as *const u8), ((b"qts_client_register\0".as_ptr()) as *const u8)) };
                return ((12 as i32)).wrapping_neg();
            }
        }
        mutex_lock((((&raw mut (*(qts_data_entries)).qts_data_entries_lock)) as *mut mutex));
        if (((*(qts_vendor_data)).bus_type) == ((((1 as i32)) as u32))) {
            dp = ((*((*(qts_vendor_data)).client)).dev).of_node;
        } else {
            dp = ((*((*(qts_vendor_data)).spi)).dev).of_node;
        }
        rc = qts_ts_check_dt(dp);
        if (rc) != 0 {
            (0 as i32);
            break '__lbl_qts_register_end;
        }
        (0 as i32);
        qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset(((*(qts_vendor_data)).client_type) as isize))) as *mut qts_data);
        (*(qts_data)).client = (*(qts_vendor_data)).client;
        (*(qts_data)).spi = (*(qts_vendor_data)).spi;
        if (((*(qts_vendor_data)).bus_type) == ((((1 as i32)) as u32))) {
            (*(qts_data)).dev = (((&raw mut (*((*(qts_data)).client)).dev)) as *mut device);
        } else {
            (*(qts_data)).dev = (((&raw mut (*((*(qts_data)).spi)).dev)) as *mut device);
        }
        (*(qts_data)).bus_type = (*(qts_vendor_data)).bus_type;
        (*(qts_data)).client_type = (*(qts_vendor_data)).client_type;
        (*(qts_data)).dp = dp;
        (*(qts_data)).vendor_data = (*(qts_vendor_data)).vendor_data;
        (*(qts_data)).panel = active_panel;
        (*(qts_data)).vendor_ops = (*(qts_vendor_data)).qts_vendor_ops;
        (*(qts_data)).schedule_suspend = (*(qts_vendor_data)).schedule_suspend;
        (*(qts_data)).schedule_resume = (*(qts_vendor_data)).schedule_resume;
        (*(qts_data)).suspended = ((1 as i32)) != 0;
        (*(qts_data)).irq_gpio = (*(qts_vendor_data)).irq_gpio;
        (*(qts_data)).reset_gpio = (*(qts_vendor_data)).reset_gpio;
        qts_adjust_irq_flags((*(qts_vendor_data)).irq_gpio_flags, (((&raw mut (*(qts_data)).irq_gpio_flags)) as *mut u32), (((&raw mut (*(qts_data)).irq_accept_flags)) as *mut u32));
        qts_trusted_touch_init(qts_data);
        {
            __mutex_init((((&raw mut (*(qts_data)).qts_clk_io_ctrl_mutex)) as *mut mutex), ((b"&(qts_data->qts_clk_io_ctrl_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        if (*(qts_data)).tui_supported {
            qts_create_sysfs(qts_data);
        }
        {
            __mutex_init((((&raw mut (*(qts_data)).transition_lock)) as *mut mutex), ((b"&qts_data->transition_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        qts_ts_register_for_panel_events(qts_data);
        (*(qts_vendor_data)).notifier_cookie = (*(qts_data)).notifier_cookie;
        atomic_set((((&raw mut (*(qts_data)).delayed_pvm_probe_pending)) as *mut atomic_t), (1 as i32));
        qts_power_source_init(qts_data);
        (*(qts_data)).ts_workqueue = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"qts_wq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"qts_wq\0".as_ptr()) as *mut u8));
}
_res__3 } };
        if (!(!((*(qts_data)).ts_workqueue).is_null())) {
            { {
}
_printk(((b"\x013%s: create qts workqueue fail\n\0".as_ptr()) as *const u8), ((b"qts_client_register\0".as_ptr()) as *const u8)) };
        }
        if ((!((*(qts_data)).ts_workqueue).is_null()) && (((((*(qts_data)).schedule_resume) as i32)) != 0)) {
            {
                __init_work((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(qts_data)).resume_work)) as *mut work_struct))).func = Some(qts_resume_work);
            }
        }
        if ((!((*(qts_data)).ts_workqueue).is_null()) && (((((*(qts_data)).schedule_suspend) as i32)) != 0)) {
            {
                __init_work((((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(qts_data)).suspend_work)) as *mut work_struct))).func = Some(qts_suspend_work);
            }
        }
    } // label: qts_register_end
    (0 as i32);
    mutex_unlock((((&raw mut (*(qts_data_entries)).qts_data_entries_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qts_client_unregister() {
    let mut qts_data: *mut qts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data);
    (0 as i32);
    if (!(!(qts_data_entries).is_null())) {
        return;
    }
    if !((*(qts_data_entries)).qts_kset).is_null() {
        kset_unregister((*(qts_data_entries)).qts_kset);
        (*(qts_data_entries)).qts_kset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kset);
    }
    {
        let mut i: i32 = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            qts_data = (((((((&raw mut (*(qts_data_entries)).info)) as *mut qts_data)).wrapping_offset((i) as isize))) as *mut qts_data);
            if (!(IS_ERR_OR_NULL((((*(qts_data)).notifier_cookie) as *const core::ffi::c_void)))) {
                panel_event_notifier_unregister((*(qts_data)).notifier_cookie);
            }
            if !((*(qts_data)).vm_info).is_null() {
                qts_vm_deinit(qts_data);
                (*(qts_data)).vm_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut trusted_touch_vm_info);
            }
        }
    }
    kfree(((qts_data_entries) as *const core::ffi::c_void));
    qts_data_entries = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qts_data_entries);
}

