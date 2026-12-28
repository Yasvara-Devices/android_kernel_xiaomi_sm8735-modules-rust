// ===========================================================================
// LAYER 1: Module Core Logic — cam_presil_hw_access_stub
// Source: qcom/opensource/camera-kernel/drivers/cam_presil/stub/cam_presil_hw_access_stub.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 10
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_mode_enabled() -> bool {
    return ((0 as i32)) != 0;
}

// source line 15
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_subscribe_device_irq(mut irq_num: i32, mut irq_handler: Option<unsafe extern "C" fn(i32, *mut core::ffi::c_void) -> u32>, mut irq_priv_data: *mut core::ffi::c_void, mut irq_name: *const u8) -> bool {
    return ((1 as i32)) != 0;
}

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_unsubscribe_device_irq(mut irq_num: i32) -> bool {
    return ((1 as i32)) != 0;
}

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_register_read(mut addr: *mut core::ffi::c_void, mut val: *mut u32) -> i32 {
    return (0 as i32);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_register_write(mut addr: *mut core::ffi::c_void, mut value: u32, mut flags: u32) -> i32 {
    return (0 as i32);
}

// source line 36
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_send_buffer(mut dma_buf_uint: u64, mut mmu_hdl: i32, mut offset: u32, mut size: u32, mut addr32: u32, mut cpu_vaddr: u64, mut hfi_skip: bool) -> i32 {
    return (0 as i32);
}

// source line 42
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_retrieve_buffer(mut dma_buf_uint: u64, mut mmu_hdl: i32, mut offset: u32, mut size: u32, mut addr32: u32, mut cpu_vaddr: u64, mut hfi_skip: bool) -> i32 {
    return (0 as i32);
}

// source line 48
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_readl_poll_timeout(mut mem_address: *mut core::ffi::c_void, mut val: u32, mut max_try_count: i32, mut interval_msec: i32) -> i32 {
    return (0 as i32);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_hfi_write_cmd(mut hfi_cmd: *mut core::ffi::c_void, mut cmdlen: u32, mut client_id: u32) -> i32 {
    return (0 as i32);
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_hfi_read_message(mut pmsg: *mut u32, mut q_id: u8, mut words_read: *mut u32, mut client_id: u32) -> i32 {
    return (0 as i32);
}

// source line 65
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_send_event(mut event_id: u32, mut value: u32) -> i32 {
    return (0 as i32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_presil_enqueue_presil_irq_tasklet(mut bh_handler: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void) -> i32>, mut handler_priv: *mut core::ffi::c_void, mut payload: *mut core::ffi::c_void) -> i32 {
    return (0 as i32);
}

