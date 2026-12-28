// ===========================================================================
// LAYER 1: Module Core Logic — qseecom
// Source: qcom/opensource/securemsm-kernel/smcinvoke/si_core_xts/qseecom.c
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
    pub static CQSEEComCompatAppLoader_UID: u32 = (((122 as i32)) as u32);
    pub static qseecom_driver_ops: qseecom_drv_ops = unsafe { { let mut __init: qseecom_drv_ops = core::mem::zeroed();
__init.qseecom_send_command = Some(__qseecom_send_command);
__init.qseecom_start_app = Some(__qseecom_start_app);
__init.qseecom_shutdown_app = Some(__qseecom_shutdown_app);
__init.qseecom_process_listener_from_smcinvoke = Some(__qseecom_process_listener_from_smcinvoke);
__init } };
}
pub use __globals::CQSEEComCompatAppLoader_UID;
use __globals::qseecom_driver_ops;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_firmware_request_from_smcinvoke: ; .asciz \"GPL\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad firmware_request_from_smcinvoke ; .previous");

// source line 56
unsafe extern "C" fn load_app(mut cxt: *mut qseecom_compat_context, mut app_name: *const u8) -> i32 {
    let mut fw_size: u64 = 0 as u64;
    let mut imgbuf_va: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut dist_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut dist_name_len: u64 = 0 as u64;
    let mut shm: qtee_shm = core::mem::zeroed::<qtee_shm>();
    let mut arch_type: u32 = 0 as u32;
    '__lbl_exit_release_shm: {
        fw_size = (0 as u64);
        imgbuf_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        dist_name = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        dist_name_len = (0 as u64);
        shm = { let mut __init: qtee_shm = core::mem::zeroed();
__init.paddr = (0 as u64);
__init };
        arch_type = (0 as u32);
        if ((strnlen(app_name, (((256 as i32)) as u64))) == ((((256 as i32)) as u64))) {
            { {
}
_printk(((b"\x013The app_name (%s) with length %zu is not valid\n\0".as_ptr()) as *const u8), app_name, strnlen(app_name, (((256 as i32)) as u64))) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = IQSEEComCompatAppLoader_lookupTA((*(cxt)).app_loader, ((app_name) as *const core::ffi::c_void), strlen(app_name), (((&raw mut (*(cxt)).app_controller)) as *mut Object), (((&raw mut (arch_type))) as *mut u32));
        if (!((ret) != 0)) {
            { {
}
_printk(((b"\x016app %s exists\n\0".as_ptr()) as *const u8), app_name) };
            return ret;
        }
        imgbuf_va = firmware_request_from_smcinvoke(app_name, (((&raw mut (fw_size))) as *mut u64), (((&raw mut (shm))) as *mut qtee_shm));
        if ((imgbuf_va) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { {
}
_printk(((b"\x013Failed on firmware_request_from_smcinvoke\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        ret = IQSEEComCompatAppLoader_loadFromBuffer((*(cxt)).app_loader, ((imgbuf_va) as *const core::ffi::c_void), fw_size, ((app_name) as *const core::ffi::c_void), strlen(app_name), (((((&raw mut (dist_name))) as *mut u8)) as *mut core::ffi::c_void), (((256 as i32)) as u64), (((&raw mut (dist_name_len))) as *mut u64), (((&raw mut (*(cxt)).app_controller)) as *mut Object));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013loadFromBuffer failed for app %s, ret = %d\n\0".as_ptr()) as *const u8), app_name, ret) };
            break '__lbl_exit_release_shm;
        }
        (*(cxt)).app_arch = (*((imgbuf_va).wrapping_offset(((4 as i32)) as isize)));
        { {
}
_printk(((b"\x016%s %d, loaded app %s, dist_name %s, dist_name_len %zu\n\0".as_ptr()) as *const u8), ((b"load_app\0".as_ptr()) as *const u8), (98 as i32), app_name, (((&raw mut (dist_name))) as *mut u8), dist_name_len) };
    } // label: exit_release_shm
    qtee_shmbridge_free_shm((((&raw mut (shm))) as *mut qtee_shm));
    return ret;
    0 as i32
}

// source line 105
unsafe extern "C" fn __qseecom_start_app(mut handle: *mut *mut qseecom_handle, mut app_name: *mut u8, mut size: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cxt: *mut qseecom_compat_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_compat_context);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_free_cxt: {
        '__lbl_exit_release_clientenv: {
            '__lbl_exit_release_apploader: {
                '__lbl_exit_release_appcontroller: {
                    ret = (0 as i32);
                    cxt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_compat_context);
                    { {
}
_printk(((b"\x014%s, start app %s, size %u\n\0".as_ptr()) as *const u8), ((b"__qseecom_start_app\0".as_ptr()) as *const u8), app_name, size) };
                    if ((((app_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) || (((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut qseecom_handle))))) {
                        { {
}
_printk(((b"\x013app_name is null or invalid handle\n\0".as_ptr()) as *const u8)) };
                        return ((22 as i32)).wrapping_neg();
                    }
                    cxt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut qseecom_compat_context);
                    if (!(!(cxt).is_null())) {
                        return ((12 as i32)).wrapping_neg();
                    }
                    ret = get_client_env_object((((&raw mut (*(cxt)).client_env)) as *mut Object));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013failed to get clientEnv when loading app %s, ret %d\n\0".as_ptr()) as *const u8), app_name, ret) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_free_cxt;
                    }
                    ret = IClientEnv_open((*(cxt)).client_env, CQSEEComCompatAppLoader_UID, (((&raw mut (*(cxt)).app_loader)) as *mut Object));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013failed to get apploader when loading app %s, ret %d\n\0".as_ptr()) as *const u8), app_name, ret) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_release_clientenv;
                    }
                    ret = load_app(cxt, ((app_name) as *const u8));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013failed to load app %s, ret = %d\n\0".as_ptr()) as *const u8), app_name, ret) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_release_apploader;
                    }
                    ret = qtee_shmbridge_allocate_shm(((size) as u64), (((&raw mut (*(cxt)).shm)) as *mut qtee_shm));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013qtee_shmbridge_allocate_shm failed, ret :%d\n\0".as_ptr()) as *const u8), ret) };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit_release_appcontroller;
                    }
                    (*(cxt)).sbuf = ((((*(cxt)).shm).vaddr) as *mut u8);
                    (*(cxt)).sbuf_len = size;
                    (*(handle)) = ((cxt) as *mut qseecom_handle);
                    return ret;
                } // label: exit_release_appcontroller
                Object_release((*(cxt)).app_controller);
            } // label: exit_release_apploader
            Object_release((*(cxt)).app_loader);
        } // label: exit_release_clientenv
        Object_release((*(cxt)).client_env);
    } // label: exit_free_cxt
    kfree(((cxt) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 175
unsafe extern "C" fn __qseecom_shutdown_app(mut handle: *mut *mut qseecom_handle) -> i32 {
    let mut cxt: *mut qseecom_compat_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_compat_context);
    if ((((handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut qseecom_handle)))) || ((((*(handle))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle))))) {
        { {
}
_printk(((b"\x013Handle is NULL\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    cxt = (((*(handle))) as *mut qseecom_compat_context);
    qtee_shmbridge_free_shm((((&raw mut (*(cxt)).shm)) as *mut qtee_shm));
    Object_release((*(cxt)).app_controller);
    Object_release((*(cxt)).app_loader);
    Object_release((*(cxt)).client_env);
    kfree(((cxt) as *const core::ffi::c_void));
    (*(handle)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qseecom_handle);
    return (0 as i32);
}

// source line 195
unsafe extern "C" fn __qseecom_send_command(mut handle: *mut qseecom_handle, mut send_buf: *mut core::ffi::c_void, mut sbuf_len: u32, mut resp_buf: *mut core::ffi::c_void, mut rbuf_len: u32) -> i32 {
    let mut cxt: *mut qseecom_compat_context = ((handle) as *mut qseecom_compat_context);
    let mut out_len: u64 = (0 as u64);
    (0 as i32);
    if (((((((((!(!(handle).is_null()))) || ((!(!(send_buf).is_null()))))) || ((!(!(resp_buf).is_null()))))) || ((!((sbuf_len) != 0))))) || ((!((rbuf_len) != 0)))) {
        { {
}
_printk(((b"\x013One of params is invalid. %s, handle %p, send_buf %p,resp_buf %p,sbuf_len %u, rbuf_len %u\n\0".as_ptr()) as *const u8), ((b"__qseecom_send_command\0".as_ptr()) as *const u8), handle, send_buf, resp_buf, sbuf_len, rbuf_len) };
        return ((22 as i32)).wrapping_neg();
    }
    return IQSEEComCompat_sendRequest((*(cxt)).app_controller, ((send_buf) as *const core::ffi::c_void), ((sbuf_len) as u64), ((resp_buf) as *const core::ffi::c_void), ((rbuf_len) as u64), send_buf, ((sbuf_len) as u64), (((&raw mut (out_len))) as *mut u64), resp_buf, ((rbuf_len) as u64), (((&raw mut (out_len))) as *mut u64), (core::ptr::null_mut::<core::ffi::c_void>() as *const u32), (0 as u64), (((((((*(cxt)).app_arch) as i32)) == ((2 as i32)))) as u32), { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init }, { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init }, { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init }, { let mut __init: Object = core::mem::zeroed();
__init.invoke = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut ObjectArg, u32) -> i32>::None);
__init.context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init });
}

// source line 221
unsafe extern "C" fn __qseecom_process_listener_from_smcinvoke(mut result: *mut u32, mut response_type: *mut u64, mut data: *mut u32) -> i32 {
    (0 as i32);
    return ((95 as i32)).wrapping_neg();
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_qseecom_kernel_fun_ops() -> i32 {
    return provide_qseecom_kernel_fun_ops((((&raw const (qseecom_driver_ops))) as *const qseecom_drv_ops));
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn firmware_request_from_smcinvoke(mut appname: *const u8, mut fw_size: *mut u64, mut shm: *mut qtee_shm) -> *mut u8 {
    let mut rc: i32 = 0 as i32;
    let mut fw_entry: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_entry00: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_entrylast: *const firmware = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
    let mut fw_name: [u8; 261] = core::mem::zeroed::<[u8; 261]>();
    let mut num_images: i32 = 0 as i32;
    let mut phi: i32 = 0 as i32;
    let mut app_arch: u8 = 0 as u8;
    let mut img_data_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bufferOffset: u64 = 0 as u64;
    let mut phdr_table_offset: u64 = 0 as u64;
    let mut offset: *mut u64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
    let mut phdr32: elf32_phdr = core::mem::zeroed::<elf32_phdr>();
    let mut phdr64: elf64_phdr = core::mem::zeroed::<elf64_phdr>();
    let mut ehdr: *mut elf32_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
    let mut ehdr64: *mut elf64_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf64_hdr);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_release_fw_entry00: {
        '__lbl_release_fw_entrylast: {
            rc = (0 as i32);
            fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            fw_entry00 = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            fw_entrylast = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
            fw_name = [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8];
            num_images = (0 as i32);
            phi = (0 as i32);
            app_arch = (0 as u8);
            img_data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            bufferOffset = (0 as u64);
            phdr_table_offset = (0 as u64);
            offset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64);
            ehdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf32_hdr);
            ehdr64 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut elf64_hdr);
            snprintf((((&raw mut (fw_name))) as *mut u8), (261u64), ((b"%s.mbn\0".as_ptr()) as *const u8), appname);
            rc = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), smci_dev);
            if (!((rc) != 0)) {
                (*(fw_size)) = (*(fw_entry)).size;
                rc = qtee_shmbridge_allocate_shm((*(fw_size)), shm);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013smbridge alloc failed for size: %zu\n\0".as_ptr()) as *const u8), (*(fw_size))) };
                    release_firmware(fw_entry);
                    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                }
                img_data_ptr = (((*(shm)).vaddr) as *mut u8);
                memcpy(((img_data_ptr) as *mut core::ffi::c_void), (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
                release_firmware(fw_entry);
                fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
                return img_data_ptr;
            }
            snprintf((((&raw mut (fw_name))) as *mut u8), (261u64), ((b"%s.b00\0".as_ptr()) as *const u8), appname);
            rc = firmware_request_nowarn((((&raw mut (fw_entry00))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), smci_dev);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013Load %s failed, ret:%d\n\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut u8), rc) };
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
            app_arch = (*(((((*(fw_entry00)).data).wrapping_offset(((4 as i32)) as isize)) as *mut u8)));
            if ((((app_arch) as i32)) == ((1 as i32))) {
                ehdr = (((*(fw_entry00)).data) as *mut elf32_hdr);
                num_images = (((*(ehdr)).e_phnum) as i32);
                offset = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((num_images) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((num_images) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u64);
                if ((offset) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
                    break '__lbl_release_fw_entry00;
                }
                phdr_table_offset = (((*(ehdr)).e_phoff) as u64);
                {
                    phi = (1 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = phi; let __nv = (__old).wrapping_add(1); phi = __nv; __nv }; }
                        if !(((phi) < (num_images))) { break '__kf_loop_1; }
                        bufferOffset = ((phdr_table_offset).wrapping_add(((((phi) as u64)).wrapping_mul((32u64)))));
                        phdr32 = (*(((((*(fw_entry00)).data).wrapping_offset((bufferOffset) as isize)) as *mut elf32_phdr)));
                        (*(offset).wrapping_offset((phi) as isize)) = (((phdr32).p_offset) as u64);
                    }
                }
            } else {
                if ((((app_arch) as i32)) == ((2 as i32))) {
                    ehdr64 = (((*(fw_entry00)).data) as *mut elf64_hdr);
                    num_images = (((*(ehdr64)).e_phnum) as i32);
                    offset = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((num_images) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((num_images) as u64), (8u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u64);
                    if ((offset) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64))) {
                        break '__lbl_release_fw_entry00;
                    }
                    phdr_table_offset = (*(ehdr64)).e_phoff;
                    {
                        phi = (1 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = phi; let __nv = (__old).wrapping_add(1); phi = __nv; __nv }; }
                            if !(((phi) < (num_images))) { break '__kf_loop_2; }
                            bufferOffset = ((phdr_table_offset).wrapping_add(((((phi) as u64)).wrapping_mul((56u64)))));
                            phdr64 = (*(((((*(fw_entry00)).data).wrapping_offset((bufferOffset) as isize)) as *mut elf64_phdr)));
                            (*(offset).wrapping_offset((phi) as isize)) = (phdr64).p_offset;
                        }
                    }
                } else {
                    { {
}
_printk(((b"\x013QSEE %s app, arch %u is not supported\n\0".as_ptr()) as *const u8), appname, ((app_arch) as i32)) };
                    break '__lbl_release_fw_entry00;
                }
            }
            snprintf((((&raw mut (fw_name))) as *mut u8), (261 as u64), ((b"%s.b%02d\0".as_ptr()) as *const u8), appname, ((num_images).wrapping_sub((1 as i32))));
            rc = firmware_request_nowarn((((&raw mut (fw_entrylast))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), smci_dev);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013Failed to locate blob %s\n\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut u8)) };
                break '__lbl_release_fw_entry00;
            }
            (*(fw_size)) = (((*(fw_entrylast)).size).wrapping_add((*(offset).wrapping_offset((((num_images).wrapping_sub((1 as i32)))) as isize))));
            rc = qtee_shmbridge_allocate_shm((*(fw_size)), shm);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013smbridge alloc failed for size: %zu\n\0".as_ptr()) as *const u8), (*(fw_size))) };
                break '__lbl_release_fw_entrylast;
            }
            img_data_ptr = (((*(shm)).vaddr) as *mut u8);
            memcpy(((img_data_ptr) as *mut core::ffi::c_void), (((*(fw_entry00)).data) as *const core::ffi::c_void), (*(fw_entry00)).size);
            {
                phi = (1 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = phi; let __nv = (__old).wrapping_add(1); phi = __nv; __old }; }
                    if !(((phi) < (((num_images).wrapping_sub((1 as i32)))))) { break '__kf_loop_3; }
                    snprintf((((&raw mut (fw_name))) as *mut u8), (261 as u64), ((b"%s.b%02d\0".as_ptr()) as *const u8), appname, phi);
                    rc = firmware_request_nowarn((((&raw mut (fw_entry))) as *mut *const firmware), (((((&raw mut (fw_name))) as *mut u8)) as *const u8), smci_dev);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013Failed to locate blob %s\n\0".as_ptr()) as *const u8), (((&raw mut (fw_name))) as *mut u8)) };
                        qtee_shmbridge_free_shm(shm);
                        img_data_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                        break '__lbl_release_fw_entrylast;
                    }
                    memcpy((((img_data_ptr).wrapping_offset(((*(offset).wrapping_offset((phi) as isize))) as isize)) as *mut core::ffi::c_void), (((*(fw_entry)).data) as *const core::ffi::c_void), (*(fw_entry)).size);
                    release_firmware(fw_entry);
                    fw_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *const firmware);
                }
            }
            memcpy((((img_data_ptr).wrapping_offset(((*(offset).wrapping_offset((phi) as isize))) as isize)) as *mut core::ffi::c_void), (((*(fw_entrylast)).data) as *const core::ffi::c_void), (*(fw_entrylast)).size);
        } // label: release_fw_entrylast
        release_firmware(fw_entrylast);
    } // label: release_fw_entry00
    release_firmware(fw_entry00);
    kfree(((offset) as *const core::ffi::c_void));
    return img_data_ptr;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

