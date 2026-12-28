// ===========================================================================
// LAYER 1: Module Core Logic — ipa_nat
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_nat.c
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
    pub static mut sram_compatible: bool = false;
    pub static ipa3_nat_ipv6ct_remap_vm_ops: vm_operations_struct = unsafe { { let mut __init: vm_operations_struct = core::mem::zeroed();
__init.fault = Some(ipa3_nat_ipv6ct_vma_fault_remap);
__init } };
    pub static ipa3_nat_ipv6ct_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa3_nat_ipv6ct_open);
__init.mmap = Some(ipa3_nat_ipv6ct_mmap);
__init } };
}
use __globals::sram_compatible;
use __globals::ipa3_nat_ipv6ct_remap_vm_ops;
use __globals::ipa3_nat_ipv6ct_fops;

// source line 65
unsafe extern "C" fn ipa3_nat_ipv6ct_vma_fault_remap(mut vmf: *mut vm_fault) -> u32 {
    (*(vmf)).page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_vma_fault_remap\0".as_ptr()) as *const u8), (69 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_vma_fault_remap\0".as_ptr()) as *const u8), (69 as i32));
                }
            }
        }
    }
    return (((2 as i32)) as u32);
}

// source line 79
#[inline(always)]
unsafe extern "C" fn ipa3_nat_mem_in_as_str(mut nmi: u32) -> *const u8 {
    match ((nmi) as i128) {
        0 => '__kf_sw_1: {
            return ((b"IPA_NAT_MEM_IN_DDR\0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"IPA_NAT_MEM_IN_SRAM\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"INVALID_MEM_TYPE\0".as_ptr()) as *const u8);
}

// source line 114
unsafe extern "C" fn ipa3_nat_ipv6ct_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_open\0".as_ptr()) as *const u8), (118 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_open\0".as_ptr()) as *const u8), (118 as i32));
                }
            }
        }
    }
    dev = { {
}
((((((((*(inode)).i_cdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_nat_ipv6ct_common_mem) };
    (*(filp)).private_data = ((dev) as *mut core::ffi::c_void);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_open\0".as_ptr()) as *const u8), (122 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_open\0".as_ptr()) as *const u8), (122 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 127
unsafe extern "C" fn ipa3_nat_ipv6ct_mmap(mut filp: *mut file, mut vma: *mut vm_area_struct) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut vsize: u64 = 0 as u64;
    let mut cb: *mut ipa_smmu_cb_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_smmu_cb_ctx);
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut nmi: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        '__lbl_unlock: {
            dev = (((*(filp)).private_data) as *mut ipa3_nat_ipv6ct_common_mem);
            vsize = (((*(vma)).vm_end).wrapping_sub((*(vma)).vm_start));
            cb = ipa3_get_smmu_ctx((0 as u32));
            result = (0 as i32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (141 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (141 as i32));
                        }
                    }
                }
            }
            if (!((*(dev)).is_dev_init)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Attempt to mmap %s before dev init\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (145 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Attempt to mmap %s before dev init\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (145 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Attempt to mmap %s before dev init\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (145 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
            if ((((!(cb).is_null()) && (!((*(cb)).dev).is_null()))) && ((((!((*(cb)).valid))) || ((!(dev_is_dma_coherent((*(cb)).dev))))))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Either smmu valid=%u and/or DMA coherent=%u false\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (158 as i32), (((*(cb)).valid) as i32), (((!(dev_is_dma_coherent((*(cb)).dev)))) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Either smmu valid=%u and/or DMA coherent=%u false\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (158 as i32), (((*(cb)).valid) as i32), (((!(dev_is_dma_coherent((*(cb)).dev)))) as i32));
                            }
                        }
                    }
                }
                (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222988 as u64)));
__init };
            }
            if (*(dev)).is_nat_mem {
                nm_ptr = ((dev) as *mut ipa3_nat_mem);
                nmi = (*(nm_ptr)).last_alloc_loc;
                if (!(((((nmi) >= ((0 as u32)))) && (((nmi) < ((((2 as i32)) as u32))))))) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (170 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (170 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (170 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_unlock;
                }
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
                if (!(!((*(mld_ptr)).vaddr).is_null())) {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (180 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (180 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (180 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_unlock;
                }
                if (*(mld_ptr)).is_mapped {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (187 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (187 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (187 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_unlock;
                }
                if ((nmi) == ((((1 as i32)) as u32))) {
                    if (((((*(dev)).phys_mem_size) == ((0 as u32)))) || ((((((*(dev)).phys_mem_size) as u64)) > (vsize)))) {
                        {
                            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d %s err vsize(0x%lX) phys_mem_size(0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (197 as i32), (((&raw mut (*(dev)).name)) as *mut u8), vsize, (*(dev)).phys_mem_size) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s err vsize(0x%lX) phys_mem_size(0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (197 as i32), (((&raw mut (*(dev)).name)) as *mut u8), vsize, (*(dev)).phys_mem_size);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s err vsize(0x%lX) phys_mem_size(0x%X)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (197 as i32), (((&raw mut (*(dev)).name)) as *mut u8), vsize, (*(dev)).phys_mem_size);
                                    }
                                }
                            }
                        }
                        result = ((22 as i32)).wrapping_neg();
                        break '__lbl_unlock;
                    }
                }
                (*(mld_ptr)).base_address = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Mapping V4 NAT: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (206 as i32), ipa3_nat_mem_in_as_str(nmi));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Mapping V4 NAT: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (206 as i32), ipa3_nat_mem_in_as_str(nmi));
                            }
                        }
                    }
                }
                if ((nmi) == ((0 as u32))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d map sz=0x%zx -> vma size=0x%08lx\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (212 as i32), (*(mld_ptr)).table_alloc_size, vsize);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d map sz=0x%zx -> vma size=0x%08lx\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (212 as i32), (*(mld_ptr)).table_alloc_size, vsize);
                                }
                            }
                        }
                    }
                    result = dma_mmap_attrs((*(ipa3_ctx)).pdev, vma, (*(mld_ptr)).vaddr, (*(mld_ptr)).dma_handle, (*(mld_ptr)).table_alloc_size, (0 as u64));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (225 as i32), result) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (225 as i32), result);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (225 as i32), result);
                                    }
                                }
                            }
                        }
                        break '__lbl_unlock;
                    }
                    (*(mld_ptr)).base_address = (*(mld_ptr)).vaddr;
                } else {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d map phys_mem_size(0x%08X) -> vma sz(0x%08lX)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (234 as i32), (*(dev)).phys_mem_size, vsize);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d map phys_mem_size(0x%08X) -> vma sz(0x%08lX)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (234 as i32), (*(dev)).phys_mem_size, vsize);
                                }
                            }
                        }
                    }
                    (*(vma)).vm_page_prot = { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = ((((((*(vma)).vm_page_prot).pgprot) & ((!((28 as u64)))))) | ((27021597764222988 as u64)));
__init };
                    result = vm_iomap_memory(vma, (*(mld_ptr)).phys_addr, (((*(dev)).phys_mem_size) as u64));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d vm_iomap_memory failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (243 as i32), result) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d vm_iomap_memory failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (243 as i32), result);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d vm_iomap_memory failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (243 as i32), result);
                                    }
                                }
                            }
                        }
                        break '__lbl_unlock;
                    }
                    (*(mld_ptr)).base_address = (*(mld_ptr)).vaddr;
                }
                (*(mld_ptr)).is_mapped = ((1 as i32)) != 0;
            } else {
                if (!(!((*(dev)).vaddr).is_null())) {
                    {
                        { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (257 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (257 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Attempt to mmap %s before the memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (257 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_unlock;
                }
                if (*(dev)).is_mapped {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (264 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (264 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s already mapped, only 1 mapping supported\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (264 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    result = ((22 as i32)).wrapping_neg();
                    break '__lbl_unlock;
                }
                (*(dev)).base_address = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Mapping V6 CT: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (272 as i32), ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Mapping V6 CT: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (272 as i32), ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d map sz=0x%zx -> vma size=0x%08lx\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (276 as i32), (*(dev)).table_alloc_size, vsize);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d map sz=0x%zx -> vma size=0x%08lx\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (276 as i32), (*(dev)).table_alloc_size, vsize);
                            }
                        }
                    }
                }
                result = dma_mmap_attrs((*(ipa3_ctx)).pdev, vma, (*(dev)).vaddr, (*(dev)).dma_handle, (*(dev)).table_alloc_size, (0 as u64));
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (287 as i32), result) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (287 as i32), result);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d dma_mmap_coherent failed. Err:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (287 as i32), result);
                                }
                            }
                        }
                    }
                    break '__lbl_unlock;
                }
                (*(dev)).base_address = (*(dev)).vaddr;
                (*(dev)).is_mapped = ((1 as i32)) != 0;
            }
            (*(vma)).vm_ops = (((&raw const (ipa3_nat_ipv6ct_remap_vm_ops))) as *const vm_operations_struct);
        } // label: unlock
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (302 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_mmap\0".as_ptr()) as *const u8), (302 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 316
unsafe extern "C" fn ipa3_nat_ipv6ct_allocate_tmp_memory() -> *mut ipa3_nat_ipv6ct_tmp_mem {
    let mut tmp_mem: *mut ipa3_nat_ipv6ct_tmp_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
    let mut gfp_flags: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_bail_tmp_mem: {
        gfp_flags = (3520 as u32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_tmp_memory\0".as_ptr()) as *const u8), (321 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_tmp_memory\0".as_ptr()) as *const u8), (321 as i32));
                    }
                }
            }
        }
        tmp_mem = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_nat_ipv6ct_tmp_mem);
        if ((tmp_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
        }
        (*(tmp_mem)).vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((128 as i32)) as u64), (((&raw mut (*(tmp_mem)).dma_handle)) as *mut u64), gfp_flags);
        if (((*(tmp_mem)).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            break '__lbl_bail_tmp_mem;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA successfully allocated temp memory\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_tmp_memory\0".as_ptr()) as *const u8), (333 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA successfully allocated temp memory\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_tmp_memory\0".as_ptr()) as *const u8), (333 as i32));
                    }
                }
            }
        }
        return tmp_mem;
    } // label: bail_tmp_mem
    kfree(((tmp_mem) as *const core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem)
}

// source line 341
unsafe extern "C" fn ipa3_nat_ipv6ct_init_device(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut name: *const u8, mut phys_mem_size: u32, mut phys_mem_ofst: u32, mut tmp_mem: *mut ipa3_nat_ipv6ct_tmp_mem) -> i32 {
    let mut result: i32 = 0 as i32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_bail: {
        '__lbl_alloc_chrdev_region_fail: {
            '__lbl_device_create_fail: {
                '__lbl_cdev_add_fail: {
                    result = (0 as i32);
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: Init of %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (350 as i32), name);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: Init of %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (350 as i32), name);
                                }
                            }
                        }
                    }
                    {
                        __mutex_init((((&raw mut (*(dev)).lock)) as *mut mutex), ((b"&dev->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    (*(dev)).is_nat_mem = ((((dev) as *mut core::ffi::c_void)) == ((((((&raw mut (*(ipa3_ctx)).nat_mem)) as *mut ipa3_nat_mem)) as *mut core::ffi::c_void)));
                    (*(dev)).is_ipv6ct_mem = ((((dev) as *mut core::ffi::c_void)) == ((((((&raw mut (*(ipa3_ctx)).ipv6ct_mem)) as *mut ipa3_ipv6ct_mem)) as *mut core::ffi::c_void)));
                    if ((strnlen(name, (((15 as i32)) as u64))) == ((((15 as i32)) as u64))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d device name is too long\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (358 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d device name is too long\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (358 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d device name is too long\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (358 as i32));
                                    }
                                }
                            }
                        }
                        result = ((19 as i32)).wrapping_neg();
                        break '__lbl_bail;
                    }
                    sized_strscpy((((&raw mut (*(dev)).name)) as *mut u8), name, (((15 as i32)) as u64));
                    (*(dev)).class = class_create(name);
                    if __kforge_is_err((((*(dev)).class) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d unable to create the class for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (368 as i32), name) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unable to create the class for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (368 as i32), name);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unable to create the class for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (368 as i32), name);
                                    }
                                }
                            }
                        }
                        result = ((19 as i32)).wrapping_neg();
                        break '__lbl_bail;
                    }
                    result = alloc_chrdev_region((((&raw mut (*(dev)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), name);
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d alloc_chrdev_region err. for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (376 as i32), name) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alloc_chrdev_region err. for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (376 as i32), name);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alloc_chrdev_region err. for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (376 as i32), name);
                                    }
                                }
                            }
                        }
                        result = ((19 as i32)).wrapping_neg();
                        break '__lbl_alloc_chrdev_region_fail;
                    }
                    (*(dev)).dev = device_create((((*(dev)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(dev)).dev_num, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), name);
                    if __kforge_is_err((((*(dev)).dev) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (384 as i32), __kforge_ptr_err((((*(dev)).dev) as *const core::ffi::c_void))) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (384 as i32), __kforge_ptr_err((((*(dev)).dev) as *const core::ffi::c_void)));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (384 as i32), __kforge_ptr_err((((*(dev)).dev) as *const core::ffi::c_void)));
                                    }
                                }
                            }
                        }
                        result = ((19 as i32)).wrapping_neg();
                        break '__lbl_device_create_fail;
                    }
                    cdev_init((((&raw mut (*(dev)).cdev)) as *mut cdev), (((&raw const (ipa3_nat_ipv6ct_fops))) as *const file_operations));
                    ((*(dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                    mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
                    result = cdev_add((((&raw mut (*(dev)).cdev)) as *mut cdev), (*(dev)).dev_num, (((1 as i32)) as u32));
                    if (result) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (398 as i32), (result).wrapping_neg()) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (398 as i32), (result).wrapping_neg());
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (398 as i32), (result).wrapping_neg());
                                    }
                                }
                            }
                        }
                        break '__lbl_cdev_add_fail;
                    }
                    (*(dev)).tmp_mem = tmp_mem;
                    (*(dev)).phys_mem_size = phys_mem_size;
                    (*(dev)).phys_mem_ofst = phys_mem_ofst;
                    (*(dev)).is_dev_init = ((1 as i32)) != 0;
                    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa dev %s added successfully. major:%d minor:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (410 as i32), name, (((*(dev)).dev_num) >> (((20 as i32)) as u32)), (((*(dev)).dev_num) & ((1048575 as u32))));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa dev %s added successfully. major:%d minor:%d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (410 as i32), name, (((*(dev)).dev_num) >> (((20 as i32)) as u32)), (((*(dev)).dev_num) & ((1048575 as u32))));
                                }
                            }
                        }
                    }
                    result = (0 as i32);
                    break '__lbl_bail;
                } // label: cdev_add_fail
                mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
                device_destroy((((*(dev)).class) as *const class), (*(dev)).dev_num);
            } // label: device_create_fail
            unregister_chrdev_region((*(dev)).dev_num, (((1 as i32)) as u32));
        } // label: alloc_chrdev_region_fail
        class_destroy((((*(dev)).class) as *const class));
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (427 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device\0".as_ptr()) as *const u8), (427 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 432
unsafe extern "C" fn ipa3_nat_ipv6ct_destroy_device(mut dev: *mut ipa3_nat_ipv6ct_common_mem) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_destroy_device\0".as_ptr()) as *const u8), (435 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_destroy_device\0".as_ptr()) as *const u8), (435 as i32));
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
    if !((*(dev)).tmp_mem).is_null() {
        if ((*(ipa3_ctx)).nat_mem).is_tmp_mem_allocated {
            dma_free_coherent((*(ipa3_ctx)).pdev, (((128 as i32)) as u64), (*((*(dev)).tmp_mem)).vaddr, (*((*(dev)).tmp_mem)).dma_handle);
            kfree((((*(dev)).tmp_mem) as *const core::ffi::c_void));
            (*(dev)).tmp_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
            ((*(ipa3_ctx)).nat_mem).is_tmp_mem_allocated = ((0 as i32)) != 0;
        }
        (*(dev)).tmp_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
    }
    device_destroy((((*(dev)).class) as *const class), (*(dev)).dev_num);
    unregister_chrdev_region((*(dev)).dev_num, (((1 as i32)) as u32));
    class_destroy((((*(dev)).class) as *const class));
    (*(dev)).is_dev_init = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_destroy_device\0".as_ptr()) as *const u8), (463 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_destroy_device\0".as_ptr()) as *const u8), (463 as i32));
                }
            }
        }
    }
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_ipv6ct_init_devices() -> i32 {
    let mut tmp_mem: *mut ipa3_nat_ipv6ct_tmp_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem);
    let mut result: i32 = 0 as i32;
    '__lbl_fail_init_nat_dev: {
        '__lbl_fail_init_ipv6ct_dev: {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (478 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (478 as i32));
                        }
                    }
                }
            }
            tmp_mem = ipa3_nat_ipv6ct_allocate_tmp_memory();
            if ((tmp_mem) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unable to allocate tmp_mem\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (487 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unable to allocate tmp_mem\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (487 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unable to allocate tmp_mem\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (487 as i32));
                            }
                        }
                    }
                }
                return ((12 as i32)).wrapping_neg();
            }
            ((*(ipa3_ctx)).nat_mem).is_tmp_mem_allocated = ((1 as i32)) != 0;
            if (ipa3_nat_ipv6ct_init_device((((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem), ((b"ipaNatTable\0".as_ptr()) as *const u8), (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_size, (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_ofst, tmp_mem)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unable to create nat device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (498 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unable to create nat device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (498 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unable to create nat device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (498 as i32));
                            }
                        }
                    }
                }
                result = ((19 as i32)).wrapping_neg();
                break '__lbl_fail_init_nat_dev;
            }
            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32)))) && ((ipa3_nat_ipv6ct_init_device((((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem), ((b"ipaIpv6CTTable\0".as_ptr()) as *const u8), (0 as u32), (0 as u32), tmp_mem)) != 0)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d unable to create IPv6CT device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (510 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unable to create IPv6CT device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (510 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unable to create IPv6CT device\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_devices\0".as_ptr()) as *const u8), (510 as i32));
                            }
                        }
                    }
                }
                result = ((19 as i32)).wrapping_neg();
                break '__lbl_fail_init_ipv6ct_dev;
            }
            return (0 as i32);
        } // label: fail_init_ipv6ct_dev
        ipa3_nat_ipv6ct_destroy_device((((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem));
    } // label: fail_init_nat_dev
    if ((((tmp_mem) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_tmp_mem)))) && ((((((*(ipa3_ctx)).nat_mem).is_tmp_mem_allocated) as i32)) != 0)) {
        dma_free_coherent((*(ipa3_ctx)).pdev, (((128 as i32)) as u64), (*(tmp_mem)).vaddr, (*(tmp_mem)).dma_handle);
        kfree(((tmp_mem) as *const core::ffi::c_void));
        ((*(ipa3_ctx)).nat_mem).is_tmp_mem_allocated = ((0 as i32)) != 0;
    }
    return result;
    0 as i32
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_ipv6ct_destroy_devices() {
    ipa3_nat_ipv6ct_destroy_device((((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem));
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        ipa3_nat_ipv6ct_destroy_device((((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem));
    }
}

// source line 541
unsafe extern "C" fn ipa3_nat_ipv6ct_allocate_mem(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut table_alloc: *mut ipa_ioc_nat_ipv6ct_table_alloc, mut nat_type: u32) -> i32 {
    let mut gfp_flags: u32 = 0 as u32;
    let mut nat_entry_size: u64 = 0 as u64;
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut tmp_ptr: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        gfp_flags = (3520 as u32);
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: Requested alloc size %zu for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (556 as i32), (*(table_alloc)).size, (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: Requested alloc size %zu for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (556 as i32), (*(table_alloc)).size, (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
            }
        }
        if (!(((*(table_alloc)).size) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid Parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (559 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid Parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (559 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid Parameters\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (559 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!((*(dev)).is_dev_init)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d %s hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (565 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (565 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (565 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((((((*(dev)).is_nat_mem) as i32)) != 0) && (((nat_type) != ((0 as u32)))))) || (((((((*(dev)).is_ipv6ct_mem) as i32)) != 0) && (((nat_type) != ((((3 as i32)) as u32))))))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d %s dev type(%s) and nat_type(%s) mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (575 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (if ((((*(dev)).is_nat_mem) as i32)) != 0 { ((b"V4\0".as_ptr()) as *mut u8) } else { ((b"V6\0".as_ptr()) as *mut u8) }), ipahal_nat_type_str(nat_type)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s dev type(%s) and nat_type(%s) mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (575 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (if ((((*(dev)).is_nat_mem) as i32)) != 0 { ((b"V4\0".as_ptr()) as *mut u8) } else { ((b"V6\0".as_ptr()) as *mut u8) }), ipahal_nat_type_str(nat_type));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s dev type(%s) and nat_type(%s) mismatch\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (575 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (if ((((*(dev)).is_nat_mem) as i32)) != 0 { ((b"V4\0".as_ptr()) as *mut u8) } else { ((b"V6\0".as_ptr()) as *mut u8) }), ipahal_nat_type_str(nat_type));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ipahal_nat_entry_size(nat_type, (((&raw mut (nat_entry_size))) as *mut u64));
        if (((*(table_alloc)).size) > ((((((8192 as i32)) as u64)).wrapping_mul(nat_entry_size)))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Trying allocate more size = %zu, Max allowed = %zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (585 as i32), (*(table_alloc)).size, (((((8192 as i32)) as u64)).wrapping_mul(nat_entry_size))) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Trying allocate more size = %zu, Max allowed = %zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (585 as i32), (*(table_alloc)).size, (((((8192 as i32)) as u64)).wrapping_mul(nat_entry_size)));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Trying allocate more size = %zu, Max allowed = %zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (585 as i32), (*(table_alloc)).size, (((((8192 as i32)) as u64)).wrapping_mul(nat_entry_size)));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((nat_type) == ((0 as u32))) {
            nm_ptr = ((dev) as *mut ipa3_nat_mem);
            if (((((sram_compatible) as i32)) != 0) && ((((*(table_alloc)).size) <= ((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_size) as u64))))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d V4 NAT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (601 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((((1 as i32)) as u32)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d V4 NAT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (601 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((((1 as i32)) as u32)));
                            }
                        }
                    }
                }
                if (*(nm_ptr)).sram_in_use {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (604 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (604 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (604 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                (*(mld_ptr)).table_alloc_size = (*(table_alloc)).size;
                (*(mld_ptr)).phys_addr = (((((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_ofst))) as u64);
                (*(mld_ptr)).io_vaddr = __ioremap_prot((*(mld_ptr)).phys_addr, (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_size) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
                if (((*(mld_ptr)).io_vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (625 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (625 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ioremap failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (625 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                tmp_ptr = (((*(mld_ptr)).io_vaddr) as u64);
                (*(mld_ptr)).vaddr = ((tmp_ptr) as *mut core::ffi::c_void);
                (*(nm_ptr)).sram_in_use = ((1 as i32)) != 0;
                (*(nm_ptr)).last_alloc_loc = (((1 as i32)) as u32);
            } else {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d V4 NAT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (644 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d V4 NAT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (644 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                    }
                }
                if (*(nm_ptr)).ddr_in_use {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (647 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (647 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Memory already allocated\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (647 as i32));
                                }
                            }
                        }
                    }
                    result = ((1 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                (*(mld_ptr)).table_alloc_size = (*(table_alloc)).size;
                (*(mld_ptr)).vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (*(mld_ptr)).table_alloc_size, (((&raw mut (*(mld_ptr)).dma_handle)) as *mut u64), gfp_flags);
                if (((*(mld_ptr)).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (664 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (664 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (664 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
                (*(nm_ptr)).ddr_in_use = ((1 as i32)) != 0;
                (*(nm_ptr)).last_alloc_loc = (0 as u32);
            }
        } else {
            if ((nat_type) == ((((3 as i32)) as u32))) {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d V6 CT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (677 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d V6 CT with size 0x%08lX will reside in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (677 as i32), (*(table_alloc)).size, ipa3_nat_mem_in_as_str((0 as u32)));
                            }
                        }
                    }
                }
                (*(dev)).table_alloc_size = (*(table_alloc)).size;
                (*(dev)).vaddr = dma_alloc_coherent((*(ipa3_ctx)).pdev, (*(dev)).table_alloc_size, (((&raw mut (*(dev)).dma_handle)) as *mut u64), gfp_flags);
                if (((*(dev)).vaddr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (689 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (689 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d memory alloc failed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (689 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
            }
        }
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (697 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_allocate_mem\0".as_ptr()) as *const u8), (697 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_allocate_nat_device(mut mem: *mut ipa_ioc_nat_alloc_mem) -> i32 {
    let mut result: i32 = 0 as i32;
    let mut tmp: ipa_ioc_nat_ipv6ct_table_alloc = core::mem::zeroed::<ipa_ioc_nat_ipv6ct_table_alloc>();
    '__lbl_bail: {
        (tmp).size = (*(mem)).size;
        (tmp).offset = (0 as i64);
        result = ipa3_allocate_nat_table((((&raw mut (tmp))) as *mut ipa_ioc_nat_ipv6ct_table_alloc));
        if (result) != 0 {
            break '__lbl_bail;
        }
        (*(mem)).offset = (tmp).offset;
    } // label: bail
    return result;
    0 as i32
}

// source line 738
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_allocate_nat_table(mut table_alloc: *mut ipa_ioc_nat_ipv6ct_table_alloc) -> i32 {
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut result: i32 = 0 as i32;
    let mut gfp_flags: u32 = 0 as u32;
    let mut pdn_entry_size: u64 = 0 as u64;
    let mut pdn_mem_ptr: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    '__lbl_bail: {
        '__lbl_fail_alloc_pdn: {
            nm_ptr = (((&raw mut (*(ipa3_ctx)).nat_mem)) as *mut ipa3_nat_mem);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d table size:%lu offset:%lu\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (747 as i32), (*(table_alloc)).size, (*(table_alloc)).offset);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d table size:%lu offset:%lu\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (747 as i32), (*(table_alloc)).size, (*(table_alloc)).offset);
                        }
                    }
                }
            }
            mutex_lock((((&raw mut ((*(nm_ptr)).dev).lock)) as *mut mutex));
            result = ipa3_nat_ipv6ct_allocate_mem((((&raw mut (*(nm_ptr)).dev)) as *mut ipa3_nat_ipv6ct_common_mem), table_alloc, (0 as u32));
            if (result) != 0 {
                break '__lbl_bail;
            }
            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32)))) && (((((*(nm_ptr)).pdn_mem).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                gfp_flags = (3520 as u32);
                pdn_mem_ptr = (((&raw mut (*(nm_ptr)).pdn_mem)) as *mut ipa_mem_buffer);
                ipahal_nat_entry_size((((2 as i32)) as u32), (((&raw mut (pdn_entry_size))) as *mut u64));
                (*(pdn_mem_ptr)).size = ((((pdn_entry_size).wrapping_mul(((ipa3_get_max_pdn()) as u64)))) as u32);
                if (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).pdn_config_size) < ((*(pdn_mem_ptr)).size)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d number of PDN entries exceeds SRAM available space\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (773 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of PDN entries exceeds SRAM available space\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (773 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of PDN entries exceeds SRAM available space\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (773 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_alloc_pdn;
                }
                (*(pdn_mem_ptr)).base = dma_alloc_coherent((*(ipa3_ctx)).pdev, (((*(pdn_mem_ptr)).size) as u64), (((&raw mut (*(pdn_mem_ptr)).phys_base)) as *mut u64), gfp_flags);
                if (((*(pdn_mem_ptr)).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to allocate PDN memory\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (786 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to allocate PDN memory\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (786 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to allocate PDN memory\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (786 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_alloc_pdn;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA NAT dev allocated PDN memory successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (791 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA NAT dev allocated PDN memory successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (791 as i32));
                            }
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA NAT dev init successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (794 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA NAT dev init successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (794 as i32));
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut ((*(nm_ptr)).dev).lock)) as *mut mutex));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (798 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_nat_table\0".as_ptr()) as *const u8), (798 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        } // label: fail_alloc_pdn
        mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((*(nm_ptr)).last_alloc_loc) as isize))) as *mut ipa3_nat_mem_loc_data);
        if (((*(nm_ptr)).last_alloc_loc) == ((0 as u32))) {
            if !((*(mld_ptr)).vaddr).is_null() {
                dma_free_coherent((*(ipa3_ctx)).pdev, (*(mld_ptr)).table_alloc_size, (*(mld_ptr)).vaddr, (*(mld_ptr)).dma_handle);
                (*(mld_ptr)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
        if (((*(nm_ptr)).last_alloc_loc) == ((((1 as i32)) as u32))) {
            if !((*(mld_ptr)).io_vaddr).is_null() {
                iounmap((((*(mld_ptr)).io_vaddr) as *mut core::ffi::c_void));
                (*(mld_ptr)).io_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(mld_ptr)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut ((*(nm_ptr)).dev).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 839
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_allocate_ipv6ct_table(mut table_alloc: *mut ipa_ioc_nat_ipv6ct_table_alloc) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (844 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (844 as i32));
                    }
                }
            }
        }
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (847 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (847 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (847 as i32));
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (((*(ipa3_ctx)).ipv6ct_mem).dev).lock)) as *mut mutex));
        result = ipa3_nat_ipv6ct_allocate_mem((((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem), table_alloc, (((3 as i32)) as u32));
        if (result) != 0 {
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA IPv6CT dev init successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (861 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA IPv6CT dev init successfully\n\0".as_ptr()) as *const u8), ((b"ipa3_allocate_ipv6ct_table\0".as_ptr()) as *const u8), (861 as i32));
                    }
                }
            }
        }
    } // label: bail
    mutex_unlock((((&raw mut (((*(ipa3_ctx)).ipv6ct_mem).dev).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 868
unsafe extern "C" fn ipa3_nat_ipv6ct_check_table_params(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut nmi: u32, mut offset: u32, mut entries_num: u16, mut nat_type: u32) -> i32 {
    let mut entry_size: u64 = 0 as u64;
    let mut table_size: u64 = 0 as u64;
    let mut orig_alloc_size: u64 = 0 as u64;
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        ret = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (882 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (882 as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d v4(%u) v6(%u) nmi(%s) ofst(%u) ents(%u) nt(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (891 as i32), (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32), ipa3_nat_mem_in_as_str(nmi), offset, ((entries_num) as i32), ipahal_nat_type_str(nat_type));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d v4(%u) v6(%u) nmi(%s) ofst(%u) ents(%u) nt(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (891 as i32), (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32), ipa3_nat_mem_in_as_str(nmi), offset, ((entries_num) as i32), ipahal_nat_type_str(nat_type));
                    }
                }
            }
        }
        if (*(dev)).is_ipv6ct_mem {
            orig_alloc_size = (*(dev)).table_alloc_size;
            if ((((offset) as u64)) > ((((((!((0 as u32)))) as u64)).wrapping_sub((*(dev)).dma_handle)))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (898 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (898 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (898 as i32));
                            }
                        }
                    }
                }
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (900 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(dev)).dma_handle)) as *mut u64), offset) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (900 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(dev)).dma_handle)) as *mut u64), offset);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (900 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(dev)).dma_handle)) as *mut u64), offset);
                            }
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        } else {
            nm_ptr = ((dev) as *mut ipa3_nat_mem);
            mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
            orig_alloc_size = (*(mld_ptr)).table_alloc_size;
            if ((nmi) == ((0 as u32))) {
                if ((((offset) as u64)) > ((((((!((0 as u32)))) as u64)).wrapping_sub((*(mld_ptr)).dma_handle)))) {
                    {
                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (914 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (914 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed due to integer overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (914 as i32));
                                }
                            }
                        }
                    }
                    {
                        { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (916 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(mld_ptr)).dma_handle)) as *mut u64), offset) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (916 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(mld_ptr)).dma_handle)) as *mut u64), offset);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s dma_handle: 0x%pa offset: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (916 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (((&raw mut (*(mld_ptr)).dma_handle)) as *mut u64), offset);
                                }
                            }
                        }
                    }
                    ret = ((1 as i32)).wrapping_neg();
                    break '__lbl_bail;
                }
            }
        }
        ret = ipahal_nat_entry_size(nat_type, (((&raw mut (entry_size))) as *mut u64));
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to retrieve size of entry for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (927 as i32), ipahal_nat_type_str(nat_type)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to retrieve size of entry for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (927 as i32), ipahal_nat_type_str(nat_type));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to retrieve size of entry for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (927 as i32), ipahal_nat_type_str(nat_type));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        table_size = ((entry_size).wrapping_mul(((entries_num) as u64)));
        if ((((offset) as u64)) > ((((((!((0 as u32)))) as u64)).wrapping_sub(table_size)))) {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Detected overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (935 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Detected overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (935 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Detected overflow\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (935 as i32));
                        }
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((((offset) as u64)).wrapping_add(table_size))) > (orig_alloc_size)) {
            {
                { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Table offset not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (942 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table offset not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (942 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table offset not valid\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (942 as i32));
                        }
                    }
                }
            }
            {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d offset:%d entries:%d table_size:%zu mem_size:%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (944 as i32), offset, ((entries_num) as i32), table_size, orig_alloc_size) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d offset:%d entries:%d table_size:%zu mem_size:%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (944 as i32), offset, ((entries_num) as i32), table_size, orig_alloc_size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d offset:%d entries:%d table_size:%zu mem_size:%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (944 as i32), offset, ((entries_num) as i32), table_size, orig_alloc_size);
                        }
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (950 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_check_table_params\0".as_ptr()) as *const u8), (950 as i32));
                }
            }
        }
    }
    return ret;
    0 as i32
}

// source line 955
#[inline(always)]
unsafe extern "C" fn ipa3_nat_ipv6ct_create_init_cmd(mut table_init_cmd: *mut ipahal_imm_cmd_nat_ipv6ct_init_common, mut is_shared: bool, mut base_addr: u64, mut tbl_index: u8, mut base_table_offset: u32, mut expn_table_offset: u32, mut table_entries: u16, mut expn_table_entries: u16, mut table_name: *const u8) {
    (*(table_init_cmd)).base_table_addr_shared = is_shared;
    (*(table_init_cmd)).expansion_table_addr_shared = is_shared;
    (*(table_init_cmd)).base_table_addr = ((base_addr).wrapping_add(((base_table_offset) as u64)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s base table offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (970 as i32), table_name, base_table_offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s base table offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (970 as i32), table_name, base_table_offset);
                }
            }
        }
    }
    (*(table_init_cmd)).expansion_table_addr = ((base_addr).wrapping_add(((expn_table_offset) as u64)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expn table offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (973 as i32), table_name, expn_table_offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expn table offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (973 as i32), table_name, expn_table_offset);
                }
            }
        }
    }
    (*(table_init_cmd)).table_index = tbl_index;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s table index:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (976 as i32), table_name, ((tbl_index) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s table index:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (976 as i32), table_name, ((tbl_index) as i32));
                }
            }
        }
    }
    (*(table_init_cmd)).size_base_table = table_entries;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s base table size:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (979 as i32), table_name, ((table_entries) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s base table size:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (979 as i32), table_name, ((table_entries) as i32));
                }
            }
        }
    }
    (*(table_init_cmd)).size_expansion_table = expn_table_entries;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expansion table size:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (983 as i32), table_name, ((expn_table_entries) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expansion table size:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_init_cmd\0".as_ptr()) as *const u8), (983 as i32), table_name, ((expn_table_entries) as i32));
                }
            }
        }
    }
}

// source line 986
#[inline(always)]
unsafe extern "C" fn chk_sram_offset_alignment(mut addr: u64, mut mask: u32) -> bool {
    if (((addr) & (((mask) as u64)))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d sram addr(%luK) is not properly aligned\n\0".as_ptr()) as *const u8), ((b"chk_sram_offset_alignment\0".as_ptr()) as *const u8), (991 as i32), addr) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d sram addr(%luK) is not properly aligned\n\0".as_ptr()) as *const u8), ((b"chk_sram_offset_alignment\0".as_ptr()) as *const u8), (991 as i32), addr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d sram addr(%luK) is not properly aligned\n\0".as_ptr()) as *const u8), ((b"chk_sram_offset_alignment\0".as_ptr()) as *const u8), (991 as i32), addr);
                    }
                }
            }
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 997
#[inline(always)]
unsafe extern "C" fn ipa3_nat_ipv6ct_init_device_structure(mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut nmi: u32, mut base_table_offset: u32, mut expn_table_offset: u32, mut table_entries: u16, mut expn_table_entries: u16, mut index_offset: u32, mut index_expn_offset: u32, mut focus_change: u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_p: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    '__lbl_done: {
        ret = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1010 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1010 as i32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d v4(%u) v6(%u) nmi(%s) bto(%u) eto(%u) t_ents(%u) et_ents(%u) io(%u) ieo(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1022 as i32), (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32), ipa3_nat_mem_in_as_str(nmi), base_table_offset, expn_table_offset, ((table_entries) as i32), ((expn_table_entries) as i32), index_offset, index_expn_offset);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d v4(%u) v6(%u) nmi(%s) bto(%u) eto(%u) t_ents(%u) et_ents(%u) io(%u) ieo(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1022 as i32), (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32), ipa3_nat_mem_in_as_str(nmi), base_table_offset, expn_table_offset, ((table_entries) as i32), ((expn_table_entries) as i32), index_offset, index_expn_offset);
                    }
                }
            }
        }
        if (*(dev)).is_ipv6ct_mem {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d v6\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1026 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d v6\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1026 as i32));
                        }
                    }
                }
            }
            (*(dev)).base_table_addr = ((((*(dev)).base_address) as *mut u8)).wrapping_offset((base_table_offset) as isize);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s base_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1032 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).base_table_addr);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s base_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1032 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).base_table_addr);
                        }
                    }
                }
            }
            (*(dev)).expansion_table_addr = ((((*(dev)).base_address) as *mut u8)).wrapping_offset((expn_table_offset) as isize);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expansion_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1038 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).expansion_table_addr);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expansion_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1038 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(dev)).expansion_table_addr);
                        }
                    }
                }
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1041 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((table_entries) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1041 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((table_entries) as i32));
                        }
                    }
                }
            }
            (*(dev)).table_entries = ((table_entries) as u32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expn_table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1046 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((expn_table_entries) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expn_table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1046 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((expn_table_entries) as i32));
                        }
                    }
                }
            }
            (*(dev)).expn_table_entries = ((expn_table_entries) as u32);
        } else {
            if (*(dev)).is_nat_mem {
                nm_ptr = ((dev) as *mut ipa3_nat_mem);
                mld_p = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d v4\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1056 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d v4\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1056 as i32));
                            }
                        }
                    }
                }
                (*(nm_ptr)).active_table = nmi;
                (*(mld_p)).base_table_addr = ((((*(mld_p)).base_address) as *mut u8)).wrapping_offset((base_table_offset) as isize);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s base_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1064 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(mld_p)).base_table_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s base_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1064 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(mld_p)).base_table_addr);
                            }
                        }
                    }
                }
                (*(mld_p)).expansion_table_addr = ((((*(mld_p)).base_address) as *mut u8)).wrapping_offset((expn_table_offset) as isize);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expansion_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1070 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(mld_p)).expansion_table_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expansion_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1070 as i32), (((&raw mut (*(dev)).name)) as *mut u8), (*(mld_p)).expansion_table_addr);
                            }
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1073 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((table_entries) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1073 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((table_entries) as i32));
                            }
                        }
                    }
                }
                (*(mld_p)).table_entries = ((table_entries) as u32);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s expn_table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1078 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((expn_table_entries) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s expn_table_entries: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1078 as i32), (((&raw mut (*(dev)).name)) as *mut u8), ((expn_table_entries) as i32));
                            }
                        }
                    }
                }
                (*(mld_p)).expn_table_entries = ((expn_table_entries) as u32);
                (*(mld_p)).index_table_addr = ((((*(mld_p)).base_address) as *mut u8)).wrapping_offset((index_offset) as isize);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1086 as i32), (*(mld_p)).index_table_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index_table_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1086 as i32), (*(mld_p)).index_table_addr);
                            }
                        }
                    }
                }
                (*(mld_p)).index_table_expansion_addr = ((((*(mld_p)).base_address) as *mut u8)).wrapping_offset((index_expn_offset) as isize);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index_table_expansion_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1092 as i32), (*(mld_p)).index_table_expansion_addr);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index_table_expansion_addr: 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1092 as i32), (*(mld_p)).index_table_expansion_addr);
                            }
                        }
                    }
                }
                if ((nmi) == ((0 as u32))) {
                    if (focus_change) != 0 {
                        { let __lp = ((&raw mut (*(nm_ptr)).switch2ddr_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                } else {
                    if (((((((!(chk_sram_offset_alignment((((*(mld_p)).base_table_addr) as u64), (((31 as i32)) as u32))))) || ((!(chk_sram_offset_alignment((((*(mld_p)).expansion_table_addr) as u64), (((31 as i32)) as u32))))))) || ((!(chk_sram_offset_alignment((((*(mld_p)).index_table_addr) as u64), (((3 as i32)) as u32))))))) || ((!(chk_sram_offset_alignment((((*(mld_p)).index_table_expansion_addr) as u64), (((3 as i32)) as u32)))))) {
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_done;
                    }
                    if (focus_change) != 0 {
                        { let __lp = ((&raw mut (*(nm_ptr)).switch2sram_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
        }
    } // label: done
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1125 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_init_device_structure\0".as_ptr()) as *const u8), (1125 as i32));
                }
            }
        }
    }
    return ret;
    0 as i32
}

// source line 1130
unsafe extern "C" fn ipa3_nat_create_init_cmd(mut init: *mut ipa_ioc_v4_nat_init, mut is_shared: bool, mut base_addr: u64, mut cmd: *mut ipahal_imm_cmd_ip_v4_nat_init) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1136 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1136 as i32));
                }
            }
        }
    }
    ipa3_nat_ipv6ct_create_init_cmd((((&raw mut (*(cmd)).table_init)) as *mut ipahal_imm_cmd_nat_ipv6ct_init_common), is_shared, base_addr, (*(init)).tbl_index, (*(init)).ipv4_rules_offset, (*(init)).expn_rules_offset, (*(init)).table_entries, (*(init)).expn_table_entries, (((((&raw mut (((*(ipa3_ctx)).nat_mem).dev).name)) as *mut u8)) as *const u8));
    (*(cmd)).index_table_addr_shared = is_shared;
    (*(cmd)).index_table_expansion_addr_shared = is_shared;
    (*(cmd)).index_table_addr = ((base_addr).wrapping_add((((*(init)).index_offset) as u64)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index_offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1154 as i32), (*(init)).index_offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index_offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1154 as i32), (*(init)).index_offset);
                }
            }
        }
    }
    (*(cmd)).index_table_expansion_addr = ((base_addr).wrapping_add((((*(init)).index_expn_offset) as u64)));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d index_expn_offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1158 as i32), (*(init)).index_expn_offset);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d index_expn_offset:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1158 as i32), (*(init)).index_expn_offset);
                }
            }
        }
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
        (*(cmd)).public_addr_info = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).pdn_config_ofst;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pdn config base:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1166 as i32), (*(cmd)).public_addr_info);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pdn config base:0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1166 as i32), (*(cmd)).public_addr_info);
                    }
                }
            }
        }
    } else {
        (*(cmd)).public_addr_info = (*(init)).ip_addr;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Public IP address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1169 as i32), (((&raw mut (*(cmd)).public_addr_info)) as *mut u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Public IP address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1169 as i32), (((&raw mut (*(cmd)).public_addr_info)) as *mut u32));
                    }
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1172 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_init_cmd\0".as_ptr()) as *const u8), (1172 as i32));
                }
            }
        }
    }
}

// source line 1175
unsafe extern "C" fn ipa3_nat_create_modify_pdn_cmd(mut mem_cmd: *mut ipahal_imm_cmd_dma_shared_mem, mut zero_mem: bool) -> i32 {
    let mut pdn_entry_size: u64 = 0 as u64;
    let mut mem_size: u64 = 0 as u64;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_modify_pdn_cmd\0".as_ptr()) as *const u8), (1180 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_modify_pdn_cmd\0".as_ptr()) as *const u8), (1180 as i32));
                }
            }
        }
    }
    ipahal_nat_entry_size((((2 as i32)) as u32), (((&raw mut (pdn_entry_size))) as *mut u64));
    mem_size = ((pdn_entry_size).wrapping_mul(((ipa3_get_max_pdn()) as u64)));
    if (!(!((((*(ipa3_ctx)).nat_mem).pdn_mem).base).is_null())) {
        return ((14 as i32)).wrapping_neg();
    }
    if (((((zero_mem) as i32)) != 0) && (!((((*(ipa3_ctx)).nat_mem).pdn_mem).base).is_null())) {
        memset((((*(ipa3_ctx)).nat_mem).pdn_mem).base, (0 as i32), mem_size);
    }
    (*(mem_cmd)).is_read = ((0 as i32)) != 0;
    (*(mem_cmd)).skip_pipeline_clear = ((0 as i32)) != 0;
    (*(mem_cmd)).pipeline_clear_options = (0 as u32);
    (*(mem_cmd)).size = ((mem_size) as u32);
    (*(mem_cmd)).system_addr = (((*(ipa3_ctx)).nat_mem).pdn_mem).phys_base;
    (*(mem_cmd)).local_addr = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).pdn_config_ofst));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_modify_pdn_cmd\0".as_ptr()) as *const u8), (1201 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_create_modify_pdn_cmd\0".as_ptr()) as *const u8), (1201 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1205
unsafe extern "C" fn ipa3_nat_send_init_cmd(mut cmd: *mut ipahal_imm_cmd_ip_v4_nat_init, mut zero_pdn_table: bool) -> i32 {
    let mut desc: [ipa3_desc; 4] = core::mem::zeroed::<[ipa3_desc; 4]>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 4] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 4]>();
    let mut i: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut offset: u32 = 0 as u32;
    let mut mem_cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    '__lbl_destroy_imm_cmd: {
        num_cmd = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1214 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1214 as i32));
                    }
                }
            }
        }
        memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (416u64));
        memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
            offset = (0 as u32);
            i = ipa_get_ep_mapping((((95 as i32)) as u32));
            (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
            (reg_write_coal_close).pipeline_clear_options = (0 as u32);
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
            } else {
                offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
            }
            (reg_write_coal_close).offset = offset;
            ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
            (reg_write_coal_close).value = (valmask).val;
            (reg_write_coal_close).value_mask = (valmask).mask;
            (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
            if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1241 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1241 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1241 as i32));
                            }
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_destroy_imm_cmd;
            }
            ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        }
        (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_nop_imm_cmd(((0 as i32)) != 0, (0 as u32), ((0 as i32)) != 0);
        if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1253 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1253 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1253 as i32));
                        }
                    }
                }
            }
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_destroy_imm_cmd;
        }
        ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((2 as i32)) as u32), ((cmd) as *const core::ffi::c_void), ((0 as i32)) != 0);
        if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to construct NAT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1264 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to construct NAT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1264 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to construct NAT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1264 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_destroy_imm_cmd;
        }
        ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            mem_cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
            if ((num_cmd) >= ((4 as i32))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1276 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1276 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1276 as i32));
                            }
                        }
                    }
                }
                result = ((105 as i32)).wrapping_neg();
                break '__lbl_destroy_imm_cmd;
            }
            result = ipa3_nat_create_modify_pdn_cmd((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem), zero_pdn_table);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1285 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1285 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1285 as i32));
                            }
                        }
                    }
                }
                break '__lbl_destroy_imm_cmd;
            }
            (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
            if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1292 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1292 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1292 as i32));
                            }
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_destroy_imm_cmd;
            }
            ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d added PDN table copy cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1298 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d added PDN table copy cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1298 as i32));
                        }
                    }
                }
            }
        }
        result = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1303 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1303 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1303 as i32));
                        }
                    }
                }
            }
            break '__lbl_destroy_imm_cmd;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1307 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_init_cmd\0".as_ptr()) as *const u8), (1307 as i32));
                    }
                }
            }
        }
    } // label: destroy_imm_cmd
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (num_cmd))) { break '__kf_loop_1; }
            ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
        }
    }
    return result;
    0 as i32
}

// source line 1316
unsafe extern "C" fn ipa3_ipv6ct_send_init_cmd(mut cmd: *mut ipahal_imm_cmd_ip_v6_ct_init) -> i32 {
    let mut desc: [ipa3_desc; 3] = core::mem::zeroed::<[ipa3_desc; 3]>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 3] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 3]>();
    let mut i: i32 = 0 as i32;
    let mut num_cmd: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut offset: u32 = 0 as u32;
    '__lbl_destroy_imm_cmd: {
        num_cmd = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1325 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1325 as i32));
                    }
                }
            }
        }
        memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (312u64));
        memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (24u64));
        if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
            offset = (0 as u32);
            i = ipa_get_ep_mapping((((95 as i32)) as u32));
            (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
            (reg_write_coal_close).pipeline_clear_options = (0 as u32);
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
            } else {
                offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
            }
            (reg_write_coal_close).offset = offset;
            ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
            (reg_write_coal_close).value = (valmask).val;
            (reg_write_coal_close).value_mask = (valmask).mask;
            (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
            if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1351 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1351 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1351 as i32));
                            }
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_destroy_imm_cmd;
            }
            ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        }
        (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_nop_imm_cmd(((0 as i32)) != 0, (0 as u32), ((0 as i32)) != 0);
        if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1363 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1363 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1363 as i32));
                        }
                    }
                }
            }
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_destroy_imm_cmd;
        }
        ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        if ((num_cmd) >= ((3 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1372 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1372 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1372 as i32));
                        }
                    }
                }
            }
            result = ((105 as i32)).wrapping_neg();
            break '__lbl_destroy_imm_cmd;
        }
        (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((15 as i32)) as u32), ((cmd) as *const core::ffi::c_void), ((0 as i32)) != 0);
        if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to construct IPv6CT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1380 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to construct IPv6CT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1380 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to construct IPv6CT init imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1380 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_destroy_imm_cmd;
        }
        ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
        result = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1390 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1390 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1390 as i32));
                        }
                    }
                }
            }
            break '__lbl_destroy_imm_cmd;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1394 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_init_cmd\0".as_ptr()) as *const u8), (1394 as i32));
                    }
                }
            }
        }
    } // label: destroy_imm_cmd
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (num_cmd))) { break '__kf_loop_1; }
            ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
        }
    }
    return result;
    0 as i32
}

// source line 1412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_init_cmd(mut init: *mut ipa_ioc_v4_nat_init) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut nmi: u32 = 0 as u32;
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut cmd: ipahal_imm_cmd_ip_v4_nat_init = core::mem::zeroed::<ipahal_imm_cmd_ip_v4_nat_init>();
    let mut result: i32 = 0 as i32;
    let mut pdn_entry: ipahal_nat_pdn_entry = core::mem::zeroed::<ipahal_nat_pdn_entry>();
    '__lbl_bail: {
        dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
        nm_ptr = ((dev) as *mut ipa3_nat_mem);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1424 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1424 as i32));
                    }
                }
            }
        }
        if (!(sram_compatible)) {
            (*(init)).mem_type = (0 as u8);
            (*(init)).focus_change = (0 as u8);
        }
        nmi = (((*(init)).mem_type) as u32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl_index(%d) table_entries(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1435 as i32), (((*(init)).tbl_index) as i32), (((*(init)).table_entries) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl_index(%d) table_entries(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1435 as i32), (((*(init)).tbl_index) as i32), (((*(init)).table_entries) as i32));
                    }
                }
            }
        }
        memset((((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v4_nat_init)) as *mut core::ffi::c_void), (0 as i32), (48u64));
        if (!((((((*(init)).tbl_index) as i32)) == ((0 as i32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1441 as i32), (((*(init)).tbl_index) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1441 as i32), (((*(init)).tbl_index) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1441 as i32), (((*(init)).tbl_index) as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((((((*(init)).table_entries) as i32)) == ((0 as i32)))) || ((((((*(init)).table_entries) as i32)) == ((((((!((0 as u32)))) as u16)) as i32))))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1448 as i32), (((*(init)).table_entries) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1448 as i32), (((*(init)).table_entries) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1448 as i32), (((*(init)).table_entries) as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!(((((nmi) >= ((0 as u32)))) && (((nmi) < ((((2 as i32)) as u32))))))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1454 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1454 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1454 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1459 as i32), ipa3_nat_mem_in_as_str(nmi));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1459 as i32), ipa3_nat_mem_in_as_str(nmi));
                    }
                }
            }
        }
        mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
        if (!((*(mld_ptr)).is_mapped)) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1464 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1464 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1464 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = ipa3_nat_ipv6ct_check_table_params(dev, nmi, (*(init)).ipv4_rules_offset, (((((((*(init)).table_entries) as i32)).wrapping_add((1 as i32)))) as u16), (0 as u32));
        if (result) != 0 {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for NAT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1476 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for NAT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1476 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for NAT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1476 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        result = ipa3_nat_ipv6ct_check_table_params(dev, nmi, (*(init)).expn_rules_offset, (*(init)).expn_table_entries, (0 as u32));
        if (result) != 0 {
            {
                { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for NAT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1487 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for NAT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1487 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for NAT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1487 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        result = ipa3_nat_ipv6ct_check_table_params(dev, nmi, (*(init)).index_offset, (((((((*(init)).table_entries) as i32)).wrapping_add((1 as i32)))) as u16), (((1 as i32)) as u32));
        if (result) != 0 {
            {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for index table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1498 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for index table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1498 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for index table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1498 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        result = ipa3_nat_ipv6ct_check_table_params(dev, nmi, (*(init)).index_expn_offset, (*(init)).expn_table_entries, (((1 as i32)) as u32));
        if (result) != 0 {
            {
                { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for index expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1509 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for index expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1509 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for index expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1509 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table memory becoming active: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1514 as i32), ipa3_nat_mem_in_as_str(nmi));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table memory becoming active: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1514 as i32), ipa3_nat_mem_in_as_str(nmi));
                    }
                }
            }
        }
        if ((nmi) == ((0 as u32))) {
            ipa3_nat_create_init_cmd(init, ((0 as i32)) != 0, (*(mld_ptr)).dma_handle, (((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v4_nat_init));
        } else {
            ipa3_nat_create_init_cmd(init, ((1 as i32)) != 0, (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_ofst) as u64), (((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v4_nat_init));
        }
        if (((((((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32)))) && (!(((*(nm_ptr)).pdn_mem).base).is_null()))) && ((!(((*(init)).focus_change) != 0)))) {
            (pdn_entry).public_ip = (*(init)).ip_addr;
            (pdn_entry).src_metadata = (0 as u32);
            (pdn_entry).dst_metadata = (0 as u32);
            result = ipahal_nat_construct_entry((((2 as i32)) as u32), (((((&raw mut (pdn_entry))) as *mut ipahal_nat_pdn_entry)) as *const core::ffi::c_void), ((*(nm_ptr)).pdn_mem).base);
            if (result) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1549 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1549 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1549 as i32));
                            }
                        }
                    }
                }
                break '__lbl_bail;
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Posting NAT init command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1554 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Posting NAT init command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1554 as i32));
                    }
                }
            }
        }
        result = ipa3_nat_send_init_cmd((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v4_nat_init), ((0 as i32)) != 0);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1559 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1559 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send NAT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1559 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        result = ipa3_nat_ipv6ct_init_device_structure(dev, nmi, (*(init)).ipv4_rules_offset, (*(init)).expn_rules_offset, (*(init)).table_entries, (*(init)).expn_table_entries, (*(init)).index_offset, (*(init)).index_expn_offset, (*(init)).focus_change);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Table offset initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1574 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table offset initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1574 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table offset initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1574 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        (*(nm_ptr)).public_ip_addr = (*(init)).ip_addr;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Public IP address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1580 as i32), (((&raw mut (*(nm_ptr)).public_ip_addr)) as *mut u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Public IP address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1580 as i32), (((&raw mut (*(nm_ptr)).public_ip_addr)) as *mut u32));
                    }
                }
            }
        }
        (*(dev)).is_hw_init = ((1 as i32)) != 0;
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1585 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_init_cmd\0".as_ptr()) as *const u8), (1585 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 1598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_ipv6ct_init_cmd(mut init: *mut ipa_ioc_ipv6ct_init) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
    let mut cmd: ipahal_imm_cmd_ip_v6_ct_init = core::mem::zeroed::<ipahal_imm_cmd_ip_v6_ct_init>();
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1607 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1607 as i32));
                }
            }
        }
    }
    memset((((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v6_ct_init)) as *mut core::ffi::c_void), (0 as i32), (24u64));
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1612 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1612 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1612 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((((((*(init)).tbl_index) as i32)) == ((0 as i32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1617 as i32), (((*(init)).tbl_index) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1617 as i32), (((*(init)).tbl_index) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1617 as i32), (((*(init)).tbl_index) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((*(init)).table_entries) as i32)) == ((0 as i32)))) || ((((((*(init)).table_entries) as i32)) == ((((((!((0 as u32)))) as u16)) as i32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1623 as i32), (((*(init)).table_entries) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1623 as i32), (((*(init)).table_entries) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table entries is %d\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1623 as i32), (((*(init)).table_entries) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!((*(dev)).is_mapped)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1629 as i32), (((&raw mut (*(dev)).name)) as *mut u8)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1629 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d attempt to init %s before mmap\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1629 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    result = ipa3_nat_ipv6ct_check_table_params(dev, (0 as u32), (*(init)).base_table_offset, (((((((*(init)).table_entries) as i32)).wrapping_add((1 as i32)))) as u16), (((3 as i32)) as u32));
    if (result) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for IPv6CT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1640 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for IPv6CT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1640 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for IPv6CT base table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1640 as i32));
                    }
                }
            }
        }
        return result;
    }
    result = ipa3_nat_ipv6ct_check_table_params(dev, (0 as u32), (*(init)).expn_table_offset, (*(init)).expn_table_entries, (((3 as i32)) as u32));
    if (result) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad params for IPv6CT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1651 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad params for IPv6CT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1651 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad params for IPv6CT expansion table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1651 as i32));
                    }
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Will install v6 NAT in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1656 as i32), ipa3_nat_mem_in_as_str((0 as u32)));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Will install v6 NAT in: %s\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1656 as i32), ipa3_nat_mem_in_as_str((0 as u32)));
                }
            }
        }
    }
    ipa3_nat_ipv6ct_create_init_cmd((((&raw mut (cmd).table_init)) as *mut ipahal_imm_cmd_nat_ipv6ct_init_common), ((0 as i32)) != 0, (*(dev)).dma_handle, (*(init)).tbl_index, (*(init)).base_table_offset, (*(init)).expn_table_offset, (*(init)).table_entries, (*(init)).expn_table_entries, (((((&raw mut (*(dev)).name)) as *mut u8)) as *const u8));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d posting ip_v6_ct_init imm command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1669 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d posting ip_v6_ct_init imm command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1669 as i32));
                }
            }
        }
    }
    result = ipa3_ipv6ct_send_init_cmd((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v6_ct_init));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1674 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1674 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send IPv6CT init immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1674 as i32));
                    }
                }
            }
        }
        return result;
    }
    ipa3_nat_ipv6ct_init_device_structure(dev, (0 as u32), (*(init)).base_table_offset, (*(init)).expn_table_offset, (*(init)).table_entries, (*(init)).expn_table_entries, (0 as u32), (0 as u32), (0 as u8));
    (*(dev)).is_hw_init = ((1 as i32)) != 0;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1689 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_init_cmd\0".as_ptr()) as *const u8), (1689 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1702
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_mdfy_pdn(mut mdfy_pdn: *mut ipa_ioc_nat_pdn_entry) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut pdn_mem_ptr: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    let mut mem_cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut pdn_fields: ipahal_nat_pdn_entry = core::mem::zeroed::<ipahal_nat_pdn_entry>();
    let mut desc: ipa3_desc = core::mem::zeroed::<ipa3_desc>();
    let mut cmd_pyld: *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipahal_imm_cmd_pyld);
    let mut entry_size: u64 = 0 as u64;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
        nm_ptr = ((dev) as *mut ipa3_nat_mem);
        pdn_mem_ptr = (((&raw mut (*(nm_ptr)).pdn_mem)) as *mut ipa_mem_buffer);
        mem_cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
        pdn_fields = { let mut __init: ipahal_nat_pdn_entry = core::mem::zeroed();
__init.public_ip = (0 as u32);
__init };
        desc = { let mut __init: ipa3_desc = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1718 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1718 as i32));
                    }
                }
            }
        }
        mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPA HW does not support multi PDN\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1723 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA HW does not support multi PDN\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1723 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA HW does not support multi PDN\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1723 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(pdn_mem_ptr)).base) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Attempt to modify a PDN entry before the PDN table memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1730 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Attempt to modify a PDN entry before the PDN table memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1730 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Attempt to modify a PDN entry before the PDN table memory allocation\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1730 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((((*(mdfy_pdn)).pdn_index) as i32)) > (((ipa3_get_max_pdn()).wrapping_sub((1 as i32))))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d pdn index out of range %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1736 as i32), (((*(mdfy_pdn)).pdn_index) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pdn index out of range %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1736 as i32), (((*(mdfy_pdn)).pdn_index) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pdn index out of range %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1736 as i32), (((*(mdfy_pdn)).pdn_index) as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        (pdn_fields).public_ip = (*(mdfy_pdn)).public_ip;
        (pdn_fields).dst_metadata = (*(mdfy_pdn)).dst_metadata;
        (pdn_fields).src_metadata = (*(mdfy_pdn)).src_metadata;
        if (((*(ipa3_ctx)).ipa_hw_type) == ((((15 as i32)) as u32))) {
            { let __lp = ((&raw mut (pdn_fields).src_metadata)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1073741824 as i32)) as u32))); *__lp = __nv; __nv };
        }
        result = ipahal_nat_entry_size((((2 as i32)) as u32), (((&raw mut (entry_size))) as *mut u64));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to retrieve pdn entry size\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1763 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to retrieve pdn entry size\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1763 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to retrieve pdn entry size\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1763 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        result = ipahal_nat_construct_entry((((2 as i32)) as u32), (((((&raw mut (pdn_fields))) as *mut ipahal_nat_pdn_entry)) as *const core::ffi::c_void), ((((*(pdn_mem_ptr)).base) as *mut u8).wrapping_offset(((((((*(mdfy_pdn)).pdn_index) as u64)).wrapping_mul(entry_size))) as isize) as *mut core::ffi::c_void));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1773 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1773 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to construct NAT pdn entry\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1773 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Modify PDN in index: %d Public ip address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1779 as i32), (((*(mdfy_pdn)).pdn_index) as i32), (((&raw mut (pdn_fields).public_ip)) as *mut u32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Modify PDN in index: %d Public ip address:%pI4h\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1779 as i32), (((*(mdfy_pdn)).pdn_index) as i32), (((&raw mut (pdn_fields).public_ip)) as *mut u32));
                    }
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Modify PDN dst metadata: 0x%x src metadata: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1783 as i32), (pdn_fields).dst_metadata, (pdn_fields).src_metadata);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Modify PDN dst metadata: 0x%x src metadata: 0x%x\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1783 as i32), (pdn_fields).dst_metadata, (pdn_fields).src_metadata);
                    }
                }
            }
        }
        result = ipa3_nat_create_modify_pdn_cmd((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem), ((0 as i32)) != 0);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1791 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1791 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  Fail to create modify pdn command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1791 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        cmd_pyld = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
        if (!(!(cmd_pyld).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1800 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1800 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: for pdn table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1800 as i32));
                        }
                    }
                }
            }
            result = ((12 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ipa3_init_imm_cmd_desc((((&raw mut (desc))) as *mut ipa3_desc), cmd_pyld);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d sending PDN table copy cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1807 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d sending PDN table copy cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1807 as i32));
                    }
                }
            }
        }
        result = ipa3_send_cmd((((1 as i32)) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
        if (result) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d Fail to send PDN table copy immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1812 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send PDN table copy immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1812 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send PDN table copy immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1812 as i32));
                    }
                }
            }
        }
        ipahal_destroy_imm_cmd(cmd_pyld);
    } // label: bail
    mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1819 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_mdfy_pdn\0".as_ptr()) as *const u8), (1819 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 1824
unsafe extern "C" fn ipa3_nat_ipv6ct_calculate_table_size(mut nmi: u32, mut base_addr: u8) -> u32 {
    let mut entry_size: u64 = 0 as u64;
    let mut num_entries: u32 = 0 as u32;
    let mut nat_type: u32 = 0 as u32;
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (((((((&raw mut ((*(ipa3_ctx)).nat_mem).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
    match ((((base_addr) as i32)) as i128) {
        0 => '__kf_sw_1: {
            num_entries = (((*(mld_ptr)).table_entries).wrapping_add((((1 as i32)) as u32)));
            nat_type = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            num_entries = (*(mld_ptr)).expn_table_entries;
            nat_type = (0 as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            num_entries = (((*(mld_ptr)).table_entries).wrapping_add((((1 as i32)) as u32)));
            nat_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num_entries = (*(mld_ptr)).expn_table_entries;
            nat_type = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            num_entries = (((((*(ipa3_ctx)).ipv6ct_mem).dev).table_entries).wrapping_add((((1 as i32)) as u32)));
            nat_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            num_entries = (((*(ipa3_ctx)).ipv6ct_mem).dev).expn_table_entries;
            nat_type = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_calculate_table_size\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_calculate_table_size\0".as_ptr()) as *const u8), (1860 as i32), ((base_addr) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_calculate_table_size\0".as_ptr()) as *const u8), (1860 as i32), ((base_addr) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_calculate_table_size\0".as_ptr()) as *const u8), (1860 as i32), ((base_addr) as i32));
                        }
                    }
                }
            }
            return (0 as u32);
        },
    }
    ipahal_nat_entry_size(nat_type, (((&raw mut (entry_size))) as *mut u64));
    return ((((entry_size).wrapping_mul(((num_entries) as u64)))) as u32);
}

// source line 1869
unsafe extern "C" fn ipa3_table_validate_table_dma_one(mut nmi: u32, mut param: *mut ipa_ioc_nat_dma_one) -> i32 {
    let mut table_size: u32 = 0 as u32;
    if (((((*(param)).table_index) as i32)) >= ((1 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unsupported table index %u\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1876 as i32), (((*(param)).table_index) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported table index %u\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1876 as i32), (((*(param)).table_index) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported table index %u\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1876 as i32), (((*(param)).table_index) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    match (((((*(param)).base_addr) as i32)) as i128) {
        0 | 1 | 2 | 3 => '__kf_sw_1: {
            if (!((((*(ipa3_ctx)).nat_mem).dev).is_hw_init)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1887 as i32), (((&raw mut (((*(ipa3_ctx)).nat_mem).dev).name)) as *mut u8)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1887 as i32), (((&raw mut (((*(ipa3_ctx)).nat_mem).dev).name)) as *mut u8));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1887 as i32), (((&raw mut (((*(ipa3_ctx)).nat_mem).dev).name)) as *mut u8));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1890 as i32), ipa3_nat_mem_in_as_str(nmi));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1890 as i32), ipa3_nat_mem_in_as_str(nmi));
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1895 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1895 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1895 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            if (!((((*(ipa3_ctx)).ipv6ct_mem).dev).is_hw_init)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1901 as i32), (((&raw mut (((*(ipa3_ctx)).ipv6ct_mem).dev).name)) as *mut u8)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1901 as i32), (((&raw mut (((*(ipa3_ctx)).ipv6ct_mem).dev).name)) as *mut u8));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d attempt to write to %s before HW int\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1901 as i32), (((&raw mut (((*(ipa3_ctx)).ipv6ct_mem).dev).name)) as *mut u8));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1907 as i32), (((*(param)).base_addr) as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1907 as i32), (((*(param)).base_addr) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid base_addr %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1907 as i32), (((*(param)).base_addr) as i32));
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        },
    }
    table_size = ipa3_nat_ipv6ct_calculate_table_size(nmi, (*(param)).base_addr);
    if (!((table_size) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Failed to calculate table size for base_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1917 as i32), (((*(param)).base_addr) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to calculate table size for base_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1917 as i32), (((*(param)).base_addr) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to calculate table size for base_addr %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1917 as i32), (((*(param)).base_addr) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(param)).offset) >= (table_size)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid offset %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1923 as i32), (*(param)).offset) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid offset %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1923 as i32), (*(param)).offset);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid offset %d for table DMA command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1923 as i32), (*(param)).offset);
                    }
                }
            }
        }
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d table_index %d base addr %d size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1925 as i32), (((*(param)).table_index) as i32), (((*(param)).base_addr) as i32), table_size) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d table_index %d base addr %d size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1925 as i32), (((*(param)).table_index) as i32), (((*(param)).base_addr) as i32), table_size);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d table_index %d base addr %d size %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_validate_table_dma_one\0".as_ptr()) as *const u8), (1925 as i32), (((*(param)).table_index) as i32), (((*(param)).base_addr) as i32), table_size);
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1941
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_table_dma_cmd(mut dma: *mut ipa_ioc_nat_dma_cmd) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut cmd_name: u32 = 0 as u32;
    let mut cmd: ipahal_imm_cmd_table_dma = core::mem::zeroed::<ipahal_imm_cmd_table_dma>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 5] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 5]>();
    let mut desc: [ipa3_desc; 5] = core::mem::zeroed::<[ipa3_desc; 5]>();
    let mut cnt: u8 = 0 as u8;
    let mut num_cmd: u8 = 0 as u8;
    let mut result: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut max_dma_table_cmds: i32 = 0 as i32;
    let mut offset: u32 = 0 as u32;
    '__lbl_bail: {
        '__lbl_destroy_imm_cmd: {
            dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
            cmd_name = (((9 as i32)) as u32);
            num_cmd = (0 as u8);
            result = (0 as i32);
            max_dma_table_cmds = (5 as i32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1960 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1960 as i32));
                        }
                    }
                }
            }
            if (!(sram_compatible)) {
                (*(dma)).mem_type = (0 as u8);
            }
            if (!((*(dev)).is_dev_init)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1966 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1966 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1966 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            if (!((((((((*(dma)).mem_type) as i32)) >= ((0 as i32)))) && ((((((*(dma)).mem_type) as i32)) < ((2 as i32))))))) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid ipa3_nat_mem_in type (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1973 as i32), (((*(dma)).mem_type) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid ipa3_nat_mem_in type (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1973 as i32), (((*(dma)).mem_type) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid ipa3_nat_mem_in type (%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1973 as i32), (((*(dma)).mem_type) as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1978 as i32), ipa3_nat_mem_in_as_str((((*(dma)).mem_type) as u32)));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1978 as i32), ipa3_nat_mem_in_as_str((((*(dma)).mem_type) as u32)));
                        }
                    }
                }
            }
            memset((((((&raw mut (cmd))) as *mut ipahal_imm_cmd_table_dma)) as *mut core::ffi::c_void), (0 as i32), (8u64));
            memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (520u64));
            if ((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg())) {
                { let __old = max_dma_table_cmds; let __nv = __old.wrapping_sub((1 as i32)); max_dma_table_cmds = __nv; __nv };
            }
            if (((!(((*(dma)).entries) != 0))) || ((((((*(dma)).entries) as i32)) > (((max_dma_table_cmds).wrapping_sub((1 as i32))))))) {
                {
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid number of entries %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1995 as i32), (((*(dma)).entries) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid number of entries %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1995 as i32), (((*(dma)).entries) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid number of entries %d\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (1995 as i32), (((*(dma)).entries) as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            {
                cnt = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                    if !(((((cnt) as i32)) < ((((*(dma)).entries) as i32)))) { break '__kf_loop_1; }
                    result = ipa3_table_validate_table_dma_one((((*(dma)).mem_type) as u32), (((((((&raw mut (*(dma)).dma)) as *mut ipa_ioc_nat_dma_one)).wrapping_offset((cnt) as isize))) as *mut ipa_ioc_nat_dma_one));
                    if (result) != 0 {
                        {
                            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Table DMA command parameter %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2007 as i32), ((cnt) as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Table DMA command parameter %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2007 as i32), ((cnt) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Table DMA command parameter %d is invalid\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2007 as i32), ((cnt) as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_bail;
                    }
                }
            }
            if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                offset = (0 as u32);
                i = ipa_get_ep_mapping((((95 as i32)) as u32));
                (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
                (reg_write_coal_close).pipeline_clear_options = (0 as u32);
                if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                    offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
                } else {
                    offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
                }
                (reg_write_coal_close).offset = offset;
                ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                (reg_write_coal_close).value = (valmask).val;
                (reg_write_coal_close).value_mask = (valmask).mask;
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2034 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2034 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2034 as i32));
                                }
                            }
                        }
                    }
                    result = ((12 as i32)).wrapping_neg();
                    break '__lbl_destroy_imm_cmd;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            }
            (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_nop_imm_cmd(((0 as i32)) != 0, (0 as u32), ((0 as i32)) != 0);
            if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2049 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2049 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to construct NOP imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2049 as i32));
                            }
                        }
                    }
                }
                result = ((12 as i32)).wrapping_neg();
                break '__lbl_destroy_imm_cmd;
            }
            ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
            if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
                cmd_name = (((14 as i32)) as u32);
            }
            {
                cnt = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                    if !(((((cnt) as i32)) < ((((*(dma)).entries) as i32)))) { break '__kf_loop_2; }
                    (cmd).table_index = ((*((((&raw mut (*(dma)).dma)) as *mut ipa_ioc_nat_dma_one)).wrapping_offset((cnt) as isize))).table_index;
                    (cmd).base_addr = ((*((((&raw mut (*(dma)).dma)) as *mut ipa_ioc_nat_dma_one)).wrapping_offset((cnt) as isize))).base_addr;
                    (cmd).offset = ((*((((&raw mut (*(dma)).dma)) as *mut ipa_ioc_nat_dma_one)).wrapping_offset((cnt) as isize))).offset;
                    (cmd).data = ((*((((&raw mut (*(dma)).dma)) as *mut ipa_ioc_nat_dma_one)).wrapping_offset((cnt) as isize))).data;
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd(cmd_name, (((((&raw mut (cmd))) as *mut ipahal_imm_cmd_table_dma)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Fail to construct table_dma imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2075 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to construct table_dma imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2075 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to construct table_dma imm cmd\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2075 as i32));
                                    }
                                }
                            }
                        }
                        result = ((12 as i32)).wrapping_neg();
                        break '__lbl_destroy_imm_cmd;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
            }
            result = ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc));
            if (result) != 0 {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to send table_dma immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2088 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send table_dma immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2088 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send table_dma immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2088 as i32));
                        }
                    }
                }
            }
        } // label: destroy_imm_cmd
        {
            cnt = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __nv }; }
                if !(((((cnt) as i32)) < (((num_cmd) as i32)))) { break '__kf_loop_3; }
                ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((cnt) as isize)));
            }
        }
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2095 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_table_dma_cmd\0".as_ptr()) as *const u8), (2095 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 2108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_dma_cmd(mut dma: *mut ipa_ioc_nat_dma_cmd) -> i32 {
    return ipa3_table_dma_cmd(dma);
}

// source line 2113
unsafe extern "C" fn ipa3_nat_ipv6ct_free_mem(mut dev: *mut ipa3_nat_ipv6ct_common_mem) {
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    if (*(dev)).is_ipv6ct_mem {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: v6\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2121 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: v6\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2121 as i32));
                    }
                }
            }
        }
        if !((*(dev)).vaddr).is_null() {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Freeing dma memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2124 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Freeing dma memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2124 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                        }
                    }
                }
            }
            dma_free_coherent((*(ipa3_ctx)).pdev, (*(dev)).table_alloc_size, (*(dev)).vaddr, (*(dev)).dma_handle);
        }
        (*(dev)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(dev)).dma_handle = (0 as u64);
        (*(dev)).table_alloc_size = (0 as u64);
        (*(dev)).base_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(dev)).expansion_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(dev)).table_entries = (0 as u32);
        (*(dev)).expn_table_entries = (0 as u32);
        (*(dev)).is_hw_init = ((0 as i32)) != 0;
        (*(dev)).is_mapped = ((0 as i32)) != 0;
    } else {
        if (*(dev)).is_nat_mem {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: v4\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2146 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: v4\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2146 as i32));
                        }
                    }
                }
            }
            nm_ptr = ((dev) as *mut ipa3_nat_mem);
            if (*(nm_ptr)).ddr_in_use {
                (*(nm_ptr)).ddr_in_use = ((0 as i32)) != 0;
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                if !((*(mld_ptr)).vaddr).is_null() {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Freeing dma memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2158 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Freeing dma memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2158 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    dma_free_coherent((*(ipa3_ctx)).pdev, (*(mld_ptr)).table_alloc_size, (*(mld_ptr)).vaddr, (*(mld_ptr)).dma_handle);
                }
                (*(mld_ptr)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(mld_ptr)).dma_handle = (0 as u64);
                (*(mld_ptr)).table_alloc_size = (0 as u64);
                (*(mld_ptr)).table_entries = (0 as u32);
                (*(mld_ptr)).expn_table_entries = (0 as u32);
                (*(mld_ptr)).base_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).expansion_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).index_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).index_table_expansion_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            if (*(nm_ptr)).sram_in_use {
                (*(nm_ptr)).sram_in_use = ((0 as i32)) != 0;
                mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_nat_mem_loc_data);
                if !((*(mld_ptr)).io_vaddr).is_null() {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unmappung sram memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2186 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unmappung sram memory for %s\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2186 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                                }
                            }
                        }
                    }
                    iounmap((((*(mld_ptr)).io_vaddr) as *mut core::ffi::c_void));
                }
                (*(mld_ptr)).io_vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(mld_ptr)).vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(mld_ptr)).dma_handle = (0 as u64);
                (*(mld_ptr)).table_alloc_size = (0 as u64);
                (*(mld_ptr)).table_entries = (0 as u32);
                (*(mld_ptr)).expn_table_entries = (0 as u32);
                (*(mld_ptr)).base_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).expansion_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).index_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                (*(mld_ptr)).index_table_expansion_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            (*(dev)).is_hw_init = ((0 as i32)) != 0;
            (*(dev)).is_mapped = ((0 as i32)) != 0;
            memset((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)) as *mut core::ffi::c_void), (0 as i32), (192u64));
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2208 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_free_mem\0".as_ptr()) as *const u8), (2208 as i32));
                }
            }
        }
    }
}

// source line 2211
unsafe extern "C" fn ipa3_nat_ipv6ct_create_del_table_cmd(mut tbl_index: u8, mut base_addr: u32, mut dev: *mut ipa3_nat_ipv6ct_common_mem, mut table_init_cmd: *mut ipahal_imm_cmd_nat_ipv6ct_init_common) -> i32 {
    let mut mem_type_shared: bool = ((1 as i32)) != 0;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In: tbl_index(%u) base_addr(%u) v4(%u) v6(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2223 as i32), ((tbl_index) as i32), base_addr, (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In: tbl_index(%u) base_addr(%u) v4(%u) v6(%u)\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2223 as i32), ((tbl_index) as i32), base_addr, (((*(dev)).is_nat_mem) as i32), (((*(dev)).is_ipv6ct_mem) as i32));
                }
            }
        }
    }
    if (!(((((tbl_index) as i32)) == ((0 as i32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2226 as i32), ((tbl_index) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2226 as i32), ((tbl_index) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2226 as i32), ((tbl_index) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if !((*(dev)).tmp_mem).is_null() {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d using temp memory during %s del\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2231 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d using temp memory during %s del\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2231 as i32), (((&raw mut (*(dev)).name)) as *mut u8));
                    }
                }
            }
        }
        mem_type_shared = ((0 as i32)) != 0;
        base_addr = (((*((*(dev)).tmp_mem)).dma_handle) as u32);
    }
    (*(table_init_cmd)).table_index = tbl_index;
    (*(table_init_cmd)).base_table_addr = ((base_addr) as u64);
    (*(table_init_cmd)).base_table_addr_shared = mem_type_shared;
    (*(table_init_cmd)).expansion_table_addr = ((base_addr) as u64);
    (*(table_init_cmd)).expansion_table_addr_shared = mem_type_shared;
    (*(table_init_cmd)).size_base_table = (0 as u16);
    (*(table_init_cmd)).size_expansion_table = (0 as u16);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2244 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_ipv6ct_create_del_table_cmd\0".as_ptr()) as *const u8), (2244 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2249
unsafe extern "C" fn ipa3_nat_send_del_table_cmd(mut tbl_index: u8) -> i32 {
    let mut cmd: ipahal_imm_cmd_ip_v4_nat_init = core::mem::zeroed::<ipahal_imm_cmd_ip_v4_nat_init>();
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        result = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2255 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2255 as i32));
                    }
                }
            }
        }
        result = ipa3_nat_ipv6ct_create_del_table_cmd(tbl_index, (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_ofst, (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem), (((&raw mut (cmd).table_init)) as *mut ipahal_imm_cmd_nat_ipv6ct_init_common));
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to create immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2266 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2266 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2266 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        (cmd).index_table_addr = ((cmd).table_init).base_table_addr;
        (cmd).index_table_addr_shared = ((cmd).table_init).base_table_addr_shared;
        (cmd).index_table_expansion_addr = (cmd).index_table_addr;
        (cmd).index_table_expansion_addr_shared = (cmd).index_table_addr_shared;
        (cmd).public_addr_info = (0 as u32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Posting NAT delete command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2280 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Posting NAT delete command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2280 as i32));
                    }
                }
            }
        }
        result = ipa3_nat_send_init_cmd((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v4_nat_init), ((1 as i32)) != 0);
        if (result) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Fail to send NAT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2285 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send NAT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2285 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send NAT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2285 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2290 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_send_del_table_cmd\0".as_ptr()) as *const u8), (2290 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 2295
unsafe extern "C" fn ipa3_ipv6ct_send_del_table_cmd(mut tbl_index: u8) -> i32 {
    let mut cmd: ipahal_imm_cmd_ip_v6_ct_init = core::mem::zeroed::<ipahal_imm_cmd_ip_v6_ct_init>();
    let mut result: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2300 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2300 as i32));
                }
            }
        }
    }
    result = ipa3_nat_ipv6ct_create_del_table_cmd(tbl_index, (0 as u32), (((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem), (((&raw mut (cmd).table_init)) as *mut ipahal_imm_cmd_nat_ipv6ct_init_common));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Fail to create immediate command to delete IPv6CT table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2309 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to create immediate command to delete IPv6CT table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2309 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to create immediate command to delete IPv6CT table\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2309 as i32));
                    }
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d posting IPv6CT delete command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2313 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d posting IPv6CT delete command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2313 as i32));
                }
            }
        }
    }
    result = ipa3_ipv6ct_send_init_cmd((((&raw mut (cmd))) as *mut ipahal_imm_cmd_ip_v6_ct_init));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Fail to send IPv6CT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2316 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send IPv6CT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2316 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send IPv6CT delete immediate command\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2316 as i32));
                    }
                }
            }
        }
        return result;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2320 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d return\n\0".as_ptr()) as *const u8), ((b"ipa3_ipv6ct_send_del_table_cmd\0".as_ptr()) as *const u8), (2320 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_del_cmd(mut del: *mut ipa_ioc_v4_nat_del) -> i32 {
    let mut tmp: ipa_ioc_nat_ipv6ct_table_del = core::mem::zeroed::<ipa_ioc_nat_ipv6ct_table_del>();
    (tmp).table_index = (*(del)).table_index;
    return ipa3_del_nat_table((((&raw mut (tmp))) as *mut ipa_ioc_nat_ipv6ct_table_del));
}

// source line 2349
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_nat_table(mut del: *mut ipa_ioc_nat_ipv6ct_table_del) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut nm_ptr: *mut ipa3_nat_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem);
    let mut mld_ptr: *mut ipa3_nat_mem_loc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_mem_loc_data);
    let mut nmi: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    let mut pdn_mem_ptr: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    '__lbl_bail: {
        '__lbl_unlock: {
            dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
            nm_ptr = ((dev) as *mut ipa3_nat_mem);
            result = (0 as i32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2359 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2359 as i32));
                        }
                    }
                }
            }
            if (!(sram_compatible)) {
                (*(del)).mem_type = (0 as u8);
            }
            nmi = (((*(del)).mem_type) as u32);
            if (!((*(dev)).is_dev_init)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2367 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2367 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2367 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            if (!((((((*(del)).table_index) as i32)) == ((0 as i32))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2374 as i32), (((*(del)).table_index) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2374 as i32), (((*(del)).table_index) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Unsupported table index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2374 as i32), (((*(del)).table_index) as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            if (!(((((nmi) >= ((0 as u32)))) && (((nmi) < ((((2 as i32)) as u32))))))) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2380 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2380 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad ipa3_nat_mem_in type\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2380 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2385 as i32), ipa3_nat_mem_in_as_str(nmi));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d nmi(%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2385 as i32), ipa3_nat_mem_in_as_str(nmi));
                        }
                    }
                }
            }
            mld_ptr = (((((((&raw mut (*(nm_ptr)).mem_loc)) as *mut ipa3_nat_mem_loc_data)).wrapping_offset((nmi) as isize))) as *mut ipa3_nat_mem_loc_data);
            mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
            if (*(dev)).is_hw_init {
                result = ipa3_nat_send_del_table_cmd((*(del)).table_index);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d Fail to send immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2397 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Fail to send immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2397 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Fail to send immediate command to delete NAT table\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2397 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_unlock;
                }
            }
            (*(nm_ptr)).public_ip_addr = (0 as u32);
            (*(mld_ptr)).index_table_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            (*(mld_ptr)).index_table_expansion_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            if (((((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32)))) && (!(((*(nm_ptr)).pdn_mem).base).is_null())) {
                pdn_mem_ptr = (((&raw mut (*(nm_ptr)).pdn_mem)) as *mut ipa_mem_buffer);
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Freeing the PDN memory\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2413 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Freeing the PDN memory\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2413 as i32));
                            }
                        }
                    }
                }
                dma_free_coherent((*(ipa3_ctx)).pdev, (((*(pdn_mem_ptr)).size) as u64), (*(pdn_mem_ptr)).base, (*(pdn_mem_ptr)).phys_base);
                (*(pdn_mem_ptr)).base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            ipa3_nat_ipv6ct_free_mem(dev);
        } // label: unlock
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2430 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_del_nat_table\0".as_ptr()) as *const u8), (2430 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 2443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_ipv6ct_table(mut del: *mut ipa_ioc_nat_ipv6ct_table_del) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        '__lbl_unlock: {
            dev = (((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
            result = (0 as i32);
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2450 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2450 as i32));
                        }
                    }
                }
            }
            if (!(sram_compatible)) {
                (*(del)).mem_type = (0 as u8);
            }
            if (!((*(dev)).is_dev_init)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d IPv6 connection tracking hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2456 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 connection tracking hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2456 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 connection tracking hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2456 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            if (((*(ipa3_ctx)).ipa_hw_type) < ((((14 as i32)) as u32))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2462 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2462 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPv6 connection tracking isn't supported\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2462 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
            mutex_lock((((&raw mut (*(dev)).lock)) as *mut mutex));
            if (*(dev)).is_hw_init {
                result = ipa3_ipv6ct_send_del_table_cmd((*(del)).table_index);
                if (result) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d ipa3_ipv6ct_send_del_table_cmd() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2473 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_ipv6ct_send_del_table_cmd() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2473 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_ipv6ct_send_del_table_cmd() fail\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2473 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_unlock;
                }
            }
            ipa3_nat_ipv6ct_free_mem((((&raw mut ((*(ipa3_ctx)).ipv6ct_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem));
        } // label: unlock
        mutex_unlock((((&raw mut (*(dev)).lock)) as *mut mutex));
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2484 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_del_ipv6ct_table\0".as_ptr()) as *const u8), (2484 as i32));
                }
            }
        }
    }
    return result;
    0 as i32
}

// source line 2489
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_nat_get_sram_info(mut info_ptr: *mut ipa_nat_in_sram_info) -> i32 {
    let mut dev: *mut ipa3_nat_ipv6ct_common_mem = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_nat_ipv6ct_common_mem);
    let mut ret: i32 = 0 as i32;
    let mut __y: u64 = 0 as u64;
    '__lbl_bail: {
        dev = (((&raw mut ((*(ipa3_ctx)).nat_mem).dev)) as *mut ipa3_nat_ipv6ct_common_mem);
        ret = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2496 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d In\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2496 as i32));
                    }
                }
            }
        }
        if (!(!(info_ptr).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Bad argument passed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2499 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Bad argument passed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2499 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Bad argument passed\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2499 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!((*(dev)).is_dev_init)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2505 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2505 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d NAT hasn't been initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2505 as i32));
                        }
                    }
                }
            }
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        sram_compatible = ((1 as i32)) != 0;
        memset(((info_ptr) as *mut core::ffi::c_void), (0 as i32), (12u64));
        (*(info_ptr)).sram_mem_available_for_nat = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_size;
        (*(info_ptr)).nat_table_offset_into_mmap = (((((((((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (0 as u32))))).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_ofst))) as u64)) & ((!((!((4095 as u64)))))))) as u32);
        (*(info_ptr)).best_nat_in_sram_size_rqst = (({ let mut __y: u64 = (4096 as u64);
(({ let __a: u64 = (((((((*(info_ptr)).nat_table_offset_into_mmap).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).nat_tbl_size))) as u64)).wrapping_add(((__y).wrapping_sub((((1 as i32)) as u64))))); let __b: u64 = __y; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(__y)) }) as u32);
    } // label: bail
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2548 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Out\n\0".as_ptr()) as *const u8), ((b"ipa3_nat_get_sram_info\0".as_ptr()) as *const u8), (2548 as i32));
                }
            }
        }
    }
    return ret;
    0 as i32
}

