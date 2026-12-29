// ===========================================================================
// LAYER 1: Module Core Logic — sde_fence
// Source: qcom/opensource/display-drivers/msm/sde/sde_fence.c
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
    pub static mut hw_fence_data_no_dpu: [sde_hw_fence_data; 6] = unsafe { { let mut __init: [sde_hw_fence_data; 6] = core::mem::zeroed();
__init[0].client_id = (0 as i32);
__init[0].hw_fence_client_id = (((1216 as i32)) as u32);
__init[0].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[0].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].ipcc_in_client = (((8 as i32)) as u32);
__init[0].ipcc_in_signal = (((14 as i32)) as u32);
__init[0].ipcc_out_signal_pp[0] = (((2 as i32)) as u32);
__init[0].ipcc_out_signal_pp[1] = (((3 as i32)) as u32);
__init[0].ipcc_out_signal_pp_idx = (0 as u32);
__init[0].ipcc_out_client = (((8 as i32)) as u32);
__init[0].ipcc_this_client = (((8 as i32)) as u32);
__init[0].dma_context = (0 as u64);
__init[0].hw_fence_array_seqno = (0 as u32);
__init[1].client_id = (1 as i32);
__init[1].hw_fence_client_id = (((1217 as i32)) as u32);
__init[1].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[1].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].ipcc_in_client = (((8 as i32)) as u32);
__init[1].ipcc_in_signal = (((15 as i32)) as u32);
__init[1].ipcc_out_signal_pp[0] = (((4 as i32)) as u32);
__init[1].ipcc_out_signal_pp[1] = (((5 as i32)) as u32);
__init[1].ipcc_out_signal_pp_idx = (0 as u32);
__init[1].ipcc_out_client = (((8 as i32)) as u32);
__init[1].ipcc_this_client = (((8 as i32)) as u32);
__init[1].dma_context = (0 as u64);
__init[1].hw_fence_array_seqno = (0 as u32);
__init[2].client_id = (2 as i32);
__init[2].hw_fence_client_id = (((1218 as i32)) as u32);
__init[2].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[2].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].ipcc_in_client = (((8 as i32)) as u32);
__init[2].ipcc_in_signal = (((16 as i32)) as u32);
__init[2].ipcc_out_signal_pp[0] = (((6 as i32)) as u32);
__init[2].ipcc_out_signal_pp[1] = (((7 as i32)) as u32);
__init[2].ipcc_out_signal_pp_idx = (0 as u32);
__init[2].ipcc_out_client = (((8 as i32)) as u32);
__init[2].ipcc_this_client = (((8 as i32)) as u32);
__init[2].dma_context = (0 as u64);
__init[2].hw_fence_array_seqno = (0 as u32);
__init[3].client_id = (3 as i32);
__init[3].hw_fence_client_id = (((1219 as i32)) as u32);
__init[3].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[3].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].ipcc_in_client = (((8 as i32)) as u32);
__init[3].ipcc_in_signal = (((17 as i32)) as u32);
__init[3].ipcc_out_signal_pp[0] = (((8 as i32)) as u32);
__init[3].ipcc_out_signal_pp[1] = (((9 as i32)) as u32);
__init[3].ipcc_out_signal_pp_idx = (0 as u32);
__init[3].ipcc_out_client = (((8 as i32)) as u32);
__init[3].ipcc_this_client = (((8 as i32)) as u32);
__init[3].dma_context = (0 as u64);
__init[3].hw_fence_array_seqno = (0 as u32);
__init[4].client_id = (4 as i32);
__init[4].hw_fence_client_id = (((1220 as i32)) as u32);
__init[4].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[4].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].ipcc_in_client = (((8 as i32)) as u32);
__init[4].ipcc_in_signal = (((18 as i32)) as u32);
__init[4].ipcc_out_signal_pp[0] = (((10 as i32)) as u32);
__init[4].ipcc_out_signal_pp[1] = (((11 as i32)) as u32);
__init[4].ipcc_out_signal_pp_idx = (0 as u32);
__init[4].ipcc_out_client = (((8 as i32)) as u32);
__init[4].ipcc_this_client = (((8 as i32)) as u32);
__init[4].dma_context = (0 as u64);
__init[4].hw_fence_array_seqno = (0 as u32);
__init[5].client_id = (5 as i32);
__init[5].hw_fence_client_id = (((1221 as i32)) as u32);
__init[5].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[5].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].ipcc_in_client = (((8 as i32)) as u32);
__init[5].ipcc_in_signal = (((19 as i32)) as u32);
__init[5].ipcc_out_signal_pp[0] = (((12 as i32)) as u32);
__init[5].ipcc_out_signal_pp[1] = (((13 as i32)) as u32);
__init[5].ipcc_out_signal_pp_idx = (0 as u32);
__init[5].ipcc_out_client = (((8 as i32)) as u32);
__init[5].ipcc_this_client = (((8 as i32)) as u32);
__init[5].dma_context = (0 as u64);
__init[5].hw_fence_array_seqno = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_data_dpu_client: [sde_hw_fence_data; 6] = unsafe { { let mut __init: [sde_hw_fence_data; 6] = core::mem::zeroed();
__init[0].client_id = (0 as i32);
__init[0].hw_fence_client_id = (((1216 as i32)) as u32);
__init[0].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[0].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].ipcc_in_client = (((8 as i32)) as u32);
__init[0].ipcc_in_signal = (0 as u32);
__init[0].ipcc_out_signal_pp[0] = (0 as u32);
__init[0].ipcc_out_signal_pp[1] = (((6 as i32)) as u32);
__init[0].ipcc_out_signal_pp_idx = (0 as u32);
__init[0].ipcc_out_client = (((8 as i32)) as u32);
__init[0].ipcc_this_client = (((25 as i32)) as u32);
__init[0].dma_context = (0 as u64);
__init[0].hw_fence_array_seqno = (0 as u32);
__init[1].client_id = (1 as i32);
__init[1].hw_fence_client_id = (((1217 as i32)) as u32);
__init[1].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[1].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].ipcc_in_client = (((8 as i32)) as u32);
__init[1].ipcc_in_signal = (((1 as i32)) as u32);
__init[1].ipcc_out_signal_pp[0] = (((1 as i32)) as u32);
__init[1].ipcc_out_signal_pp[1] = (((7 as i32)) as u32);
__init[1].ipcc_out_signal_pp_idx = (0 as u32);
__init[1].ipcc_out_client = (((8 as i32)) as u32);
__init[1].ipcc_this_client = (((25 as i32)) as u32);
__init[1].dma_context = (0 as u64);
__init[1].hw_fence_array_seqno = (0 as u32);
__init[2].client_id = (2 as i32);
__init[2].hw_fence_client_id = (((1218 as i32)) as u32);
__init[2].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[2].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].ipcc_in_client = (((8 as i32)) as u32);
__init[2].ipcc_in_signal = (((2 as i32)) as u32);
__init[2].ipcc_out_signal_pp[0] = (((2 as i32)) as u32);
__init[2].ipcc_out_signal_pp[1] = (((8 as i32)) as u32);
__init[2].ipcc_out_signal_pp_idx = (0 as u32);
__init[2].ipcc_out_client = (((8 as i32)) as u32);
__init[2].ipcc_this_client = (((25 as i32)) as u32);
__init[2].dma_context = (0 as u64);
__init[2].hw_fence_array_seqno = (0 as u32);
__init[3].client_id = (3 as i32);
__init[3].hw_fence_client_id = (((1219 as i32)) as u32);
__init[3].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[3].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].ipcc_in_client = (((8 as i32)) as u32);
__init[3].ipcc_in_signal = (((3 as i32)) as u32);
__init[3].ipcc_out_signal_pp[0] = (((3 as i32)) as u32);
__init[3].ipcc_out_signal_pp[1] = (((9 as i32)) as u32);
__init[3].ipcc_out_signal_pp_idx = (0 as u32);
__init[3].ipcc_out_client = (((8 as i32)) as u32);
__init[3].ipcc_this_client = (((25 as i32)) as u32);
__init[3].dma_context = (0 as u64);
__init[3].hw_fence_array_seqno = (0 as u32);
__init[4].client_id = (4 as i32);
__init[4].hw_fence_client_id = (((1220 as i32)) as u32);
__init[4].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[4].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].ipcc_in_client = (((8 as i32)) as u32);
__init[4].ipcc_in_signal = (((4 as i32)) as u32);
__init[4].ipcc_out_signal_pp[0] = (((4 as i32)) as u32);
__init[4].ipcc_out_signal_pp[1] = (((10 as i32)) as u32);
__init[4].ipcc_out_signal_pp_idx = (0 as u32);
__init[4].ipcc_out_client = (((8 as i32)) as u32);
__init[4].ipcc_this_client = (((25 as i32)) as u32);
__init[4].dma_context = (0 as u64);
__init[4].hw_fence_array_seqno = (0 as u32);
__init[5].client_id = (5 as i32);
__init[5].hw_fence_client_id = (((1221 as i32)) as u32);
__init[5].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[5].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].ipcc_in_client = (((8 as i32)) as u32);
__init[5].ipcc_in_signal = (((5 as i32)) as u32);
__init[5].ipcc_out_signal_pp[0] = (((5 as i32)) as u32);
__init[5].ipcc_out_signal_pp[1] = (((11 as i32)) as u32);
__init[5].ipcc_out_signal_pp_idx = (0 as u32);
__init[5].ipcc_out_client = (((8 as i32)) as u32);
__init[5].ipcc_this_client = (((25 as i32)) as u32);
__init[5].dma_context = (0 as u64);
__init[5].hw_fence_array_seqno = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_data_dpu_client_with_soccp: [sde_hw_fence_data; 6] = unsafe { { let mut __init: [sde_hw_fence_data; 6] = core::mem::zeroed();
__init[0].client_id = (0 as i32);
__init[0].hw_fence_client_id = (((1216 as i32)) as u32);
__init[0].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[0].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[0].ipcc_in_client = (0 as u32);
__init[0].ipcc_in_signal = (0 as u32);
__init[0].ipcc_out_signal_pp[0] = (0 as u32);
__init[0].ipcc_out_signal_pp[1] = (((6 as i32)) as u32);
__init[0].ipcc_out_signal_pp_idx = (0 as u32);
__init[0].ipcc_out_client = (((46 as i32)) as u32);
__init[0].ipcc_this_client = (((25 as i32)) as u32);
__init[0].dma_context = (0 as u64);
__init[0].hw_fence_array_seqno = (0 as u32);
__init[1].client_id = (1 as i32);
__init[1].hw_fence_client_id = (((1217 as i32)) as u32);
__init[1].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[1].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[1].ipcc_in_client = (0 as u32);
__init[1].ipcc_in_signal = (((1 as i32)) as u32);
__init[1].ipcc_out_signal_pp[0] = (((1 as i32)) as u32);
__init[1].ipcc_out_signal_pp[1] = (((7 as i32)) as u32);
__init[1].ipcc_out_signal_pp_idx = (0 as u32);
__init[1].ipcc_out_client = (((46 as i32)) as u32);
__init[1].ipcc_this_client = (((25 as i32)) as u32);
__init[1].dma_context = (0 as u64);
__init[1].hw_fence_array_seqno = (0 as u32);
__init[2].client_id = (2 as i32);
__init[2].hw_fence_client_id = (((1218 as i32)) as u32);
__init[2].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[2].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[2].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[2].ipcc_in_client = (0 as u32);
__init[2].ipcc_in_signal = (((2 as i32)) as u32);
__init[2].ipcc_out_signal_pp[0] = (((2 as i32)) as u32);
__init[2].ipcc_out_signal_pp[1] = (((8 as i32)) as u32);
__init[2].ipcc_out_signal_pp_idx = (0 as u32);
__init[2].ipcc_out_client = (((46 as i32)) as u32);
__init[2].ipcc_this_client = (((25 as i32)) as u32);
__init[2].dma_context = (0 as u64);
__init[2].hw_fence_array_seqno = (0 as u32);
__init[3].client_id = (3 as i32);
__init[3].hw_fence_client_id = (((1219 as i32)) as u32);
__init[3].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[3].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[3].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[3].ipcc_in_client = (0 as u32);
__init[3].ipcc_in_signal = (((3 as i32)) as u32);
__init[3].ipcc_out_signal_pp[0] = (((3 as i32)) as u32);
__init[3].ipcc_out_signal_pp[1] = (((9 as i32)) as u32);
__init[3].ipcc_out_signal_pp_idx = (0 as u32);
__init[3].ipcc_out_client = (((46 as i32)) as u32);
__init[3].ipcc_this_client = (((25 as i32)) as u32);
__init[3].dma_context = (0 as u64);
__init[3].hw_fence_array_seqno = (0 as u32);
__init[4].client_id = (4 as i32);
__init[4].hw_fence_client_id = (((1220 as i32)) as u32);
__init[4].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[4].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[4].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[4].ipcc_in_client = (0 as u32);
__init[4].ipcc_in_signal = (((4 as i32)) as u32);
__init[4].ipcc_out_signal_pp[0] = (((4 as i32)) as u32);
__init[4].ipcc_out_signal_pp[1] = (((10 as i32)) as u32);
__init[4].ipcc_out_signal_pp_idx = (0 as u32);
__init[4].ipcc_out_client = (((46 as i32)) as u32);
__init[4].ipcc_this_client = (((25 as i32)) as u32);
__init[4].dma_context = (0 as u64);
__init[4].hw_fence_array_seqno = (0 as u32);
__init[5].client_id = (5 as i32);
__init[5].hw_fence_client_id = (((1221 as i32)) as u32);
__init[5].hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
__init[5].mem_descriptor.vaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[5].txq_tx_wm_va = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].txq_wr_ptr_pa = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
__init[5].ipcc_in_client = (0 as u32);
__init[5].ipcc_in_signal = (((5 as i32)) as u32);
__init[5].ipcc_out_signal_pp[0] = (((5 as i32)) as u32);
__init[5].ipcc_out_signal_pp[1] = (((11 as i32)) as u32);
__init[5].ipcc_out_signal_pp_idx = (0 as u32);
__init[5].ipcc_out_client = (((46 as i32)) as u32);
__init[5].ipcc_this_client = (((25 as i32)) as u32);
__init[5].dma_context = (0 as u64);
__init[5].hw_fence_array_seqno = (0 as u32);
__init } };
    pub static mut sde_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(sde_fence_get_driver_name);
__init.get_timeline_name = Some(sde_fence_get_timeline_name);
__init.enable_signaling = Some(sde_fence_enable_signaling);
__init.signaled = Some(sde_fence_signaled);
__init.wait = Some(dma_fence_default_wait);
__init.release = Some(sde_fence_release);
__init } };
}
pub use __globals::hw_fence_data_no_dpu;
pub use __globals::hw_fence_data_dpu_client;
pub use __globals::hw_fence_data_dpu_client_with_soccp;
use __globals::sde_fence_ops;

// source line 136
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_hw_fence_error_cb(mut handle: u32, mut error: i32, mut cb_data: *mut core::ffi::c_void) {
    let mut msm_hw_fence_cb_data: *mut msm_hw_fence_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_hw_fence_cb_data);
    let mut sde_hw_fence_error_data: *mut sde_hw_fence_error_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_error_cb_data);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_hw_fence_error_cb\0".as_ptr()) as *const u8), (141 as i32), ((-1i128) as i32), handle, error, (4369 as i32), (3235823343 as u32));
    msm_hw_fence_cb_data = ((cb_data) as *mut msm_hw_fence_cb_data);
    if (!(!(msm_hw_fence_cb_data).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]msm hw fence cb data is NULL.\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_error_cb\0".as_ptr()) as *const u8), (145 as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_hw_fence_error_cb\0".as_ptr()) as *const u8), (146 as i32), ((-1i128) as i32), (13107 as i32), (60333 as i32), (3235823343 as u32));
        return;
    }
    sde_hw_fence_error_data = (((*(msm_hw_fence_cb_data)).data) as *mut sde_hw_fence_error_cb_data);
    if (!(!(sde_hw_fence_error_data).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]sde hw fence cb data is NULL.\n\0".as_ptr()) as *const u8), ((b"msm_hw_fence_error_cb\0".as_ptr()) as *const u8), (152 as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"msm_hw_fence_error_cb\0".as_ptr()) as *const u8), (153 as i32), ((-1i128) as i32), (17476 as i32), (60333 as i32), (3235823343 as u32));
        return;
    }
    sde_encoder_handle_hw_fence_error((*(sde_hw_fence_error_data)).ctl_idx, (*(sde_hw_fence_error_data)).sde_kms, handle, error);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_fence_init(mut hw_ctl: *mut sde_hw_ctl, mut sde_kms: *mut sde_kms, mut use_dpu_ipcc: bool, mut use_soccp: bool, mut mmu: *mut msm_mmu) -> i32 {
    let mut hfi_queue_header_va: *mut synx_hw_fence_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_hw_fence_hfi_queue_header);
    let mut hfi_queue_header_pa: *mut synx_hw_fence_hfi_queue_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_hw_fence_hfi_queue_header);
    let mut hfi_table_header: *mut synx_hw_fence_hfi_queue_table_header = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_hw_fence_hfi_queue_table_header);
    let mut params: synx_initialization_params = core::mem::zeroed::<synx_initialization_params>();
    let mut sde_hw_fence_data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut hwfence_data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut sde_hw_fence_error_cb_data: *mut sde_hw_fence_error_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_error_cb_data);
    let mut queue_pa: u64 = 0 as u64;
    let mut queue_va: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qhdr0_offset: u32 = 0 as u32;
    let mut ctl_hfi_iova: u32 = 0 as u32;
    let mut ctl_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut iommu_flags: i32 = 0 as i32;
    if (((!(!(hw_ctl).is_null()))) || ((!((((*(hw_ctl)).ops).hw_fence_output_fence_dir_write_init).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    if ((((ctl_id) >= ((6 as i32)))) || (((ctl_id) < ((0 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected ctl_id:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_fence_init\0".as_ptr()) as *const u8), (181 as i32), ctl_id) };
        return ((22 as i32)).wrapping_neg();
    }
    hwfence_data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if use_dpu_ipcc {
        if use_soccp {
            sde_hw_fence_data = (((&raw mut (hw_fence_data_dpu_client_with_soccp))) as *mut sde_hw_fence_data);
        } else {
            sde_hw_fence_data = (((&raw mut (hw_fence_data_dpu_client))) as *mut sde_hw_fence_data);
        }
    } else {
        sde_hw_fence_data = (((&raw mut (hw_fence_data_no_dpu))) as *mut sde_hw_fence_data);
    }
    if ((((*(sde_hw_fence_data).wrapping_offset((ctl_id) as isize))).client_id) != (ctl_id)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unexpected client_id:%d for ctl_id:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_fence_init\0".as_ptr()) as *const u8), (198 as i32), ((*(sde_hw_fence_data).wrapping_offset((ctl_id) as isize))).client_id, ctl_id) };
        return ((22 as i32)).wrapping_neg();
    }
    memcpy(((hwfence_data) as *mut core::ffi::c_void), ((((((sde_hw_fence_data).wrapping_offset((ctl_id) as isize))) as *mut sde_hw_fence_data)) as *const core::ffi::c_void), (128u64));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"hwfence register ctl:%d client:%d\n\0".as_ptr()) as *const u8), ctl_id, (*(hwfence_data)).hw_fence_client_id);
        } else {
            (0 as i32);
        }
    }
    (params).id = (*(hwfence_data)).hw_fence_client_id;
    (params).ptr = (((&raw mut (*(hwfence_data)).mem_descriptor)) as *mut synx_queue_desc);
    (*(hwfence_data)).hw_fence_handle = synx_initialize((((&raw mut (params))) as *mut synx_initialization_params));
    (*(hwfence_data)).dma_context = dma_fence_context_alloc((((1 as i32)) as u32));
    if IS_ERR_OR_NULL((((*(hwfence_data)).hw_fence_handle) as *const core::ffi::c_void)) {
        (*(hwfence_data)).hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"error cannot register ctl_id:%d hw-fence client:%d\n\0".as_ptr()) as *const u8), ctl_id, (*(hwfence_data)).hw_fence_client_id);
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    sde_hw_fence_error_cb_data = (((&raw mut (*(hwfence_data)).sde_hw_fence_error_cb_data)) as *mut sde_hw_fence_error_cb_data);
    (*(sde_hw_fence_error_cb_data)).ctl_idx = (*(hw_ctl)).idx;
    (*(sde_hw_fence_error_cb_data)).sde_kms = sde_kms;
    ret = msm_hw_fence_register_error_cb((*((*(hwfence_data)).hw_fence_handle)).client, Some(msm_hw_fence_error_cb), ((sde_hw_fence_error_cb_data) as *mut core::ffi::c_void));
    if (ret) != 0 {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_hw_fence_init\0".as_ptr()) as *const u8), (227 as i32), ((-1i128) as i32), (*(hw_ctl)).idx, (60333 as i32), (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"hw fence cb register failed. ret = %d\n\0".as_ptr()) as *const u8), ret);
            } else {
                (0 as i32);
            }
        }
    }
    ctl_hfi_iova = (((((((2097152 as i32)) as u64)).wrapping_add(((((((((*(hwfence_data)).mem_descriptor).size).wrapping_mul(((ctl_id) as u64)))).wrapping_add((4095 as u64)))) & ((!((4095 as u64)))))))) as u32);
    iommu_flags = (3 as i32);
    if use_soccp {
        { let __old = iommu_flags; let __nv = (__old | ((4 as i32))); iommu_flags = __nv; __nv };
    }
    ret = (((*((*(mmu)).funcs)).one_to_one_map).unwrap_unchecked())(mmu, ctl_hfi_iova, ((((*(hwfence_data)).mem_descriptor).dev_addr) as u32), ((((*(hwfence_data)).mem_descriptor).size) as u32), iommu_flags);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]queue one2one memory smmu map failed, ret:%d ctl_id:%d, client:%d\n\0".as_ptr()) as *const u8), ((b"sde_hw_fence_init\0".as_ptr()) as *const u8), (242 as i32), ret, ctl_id, (*(hwfence_data)).hw_fence_client_id) };
        return ret;
    }
    queue_va = ((*(hwfence_data)).mem_descriptor).vaddr;
    hfi_table_header = ((queue_va) as *mut synx_hw_fence_hfi_queue_table_header);
    qhdr0_offset = (*(hfi_table_header)).qhdr0_offset;
    hfi_queue_header_va = (((((queue_va) as *mut u8).wrapping_offset((qhdr0_offset) as isize) as *mut core::ffi::c_void)) as *mut synx_hw_fence_hfi_queue_header);
    (*(hwfence_data)).txq_tx_wm_va = (((&raw mut (*(hfi_queue_header_va)).tx_wm)) as *mut u32);
    queue_pa = ((ctl_hfi_iova) as u64);
    hfi_queue_header_pa = ((((queue_pa).wrapping_add(((qhdr0_offset) as u64)))) as *mut synx_hw_fence_hfi_queue_header);
    (*(hwfence_data)).txq_wr_ptr_pa = (((&raw mut (*(hfi_queue_header_pa)).write_index)) as *mut u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"hwfence registered ctl:%d client:%d handle:0x%pK tx_wm:0x%x wr_idx:0x%x\n\0".as_ptr()) as *const u8), ctl_id, (*(hwfence_data)).hw_fence_client_id, (*(hwfence_data)).hw_fence_handle, (*((*(hwfence_data)).txq_tx_wm_va)), (*((*(hwfence_data)).txq_wr_ptr_pa)));
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 267
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_hw_fence_deinit(mut hw_ctl: *mut sde_hw_ctl) {
    let mut hwfence_data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    if (!(!(hw_ctl).is_null())) {
        return;
    }
    hwfence_data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if IS_ERR_OR_NULL((((*(hwfence_data)).hw_fence_handle) as *const core::ffi::c_void)) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"hwfence deregister ctl_id:%d hw_fence_client_id:%d\n\0".as_ptr()) as *const u8), (((*(hw_ctl)).idx).wrapping_sub((1 as i32))), (*(hwfence_data)).hw_fence_client_id);
        } else {
            (0 as i32);
        }
    }
    synx_uninitialize((*(hwfence_data)).hw_fence_handle);
    (*(hwfence_data)).hw_fence_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
}

// source line 288
unsafe extern "C" fn sde_fence_create_hw_fence(mut hw_ctl: *mut sde_hw_ctl, mut sde_fence: *mut sde_fence) -> i32 {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut params: synx_create_params = core::mem::zeroed::<synx_create_params>();
    let mut ctl_id: i32 = 0 as i32;
    let mut hwfence_index: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    if (!(!(hw_ctl).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if IS_ERR_OR_NULL((((*(data)).hw_fence_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected handle for ctl_id:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_create_hw_fence\0".as_ptr()) as *const u8), (303 as i32), ctl_id) };
        return ((22 as i32)).wrapping_neg();
    }
    (params).h_synx = (((&raw mut (hwfence_index))) as *mut u32);
    (params).fence = (((((&raw mut (*(sde_fence)).base)) as *mut dma_fence)) as *mut core::ffi::c_void);
    (params).flags = (((4 as i32)) as u32);
    ret = synx_create((*(data)).hw_fence_handle, (((&raw mut (params))) as *mut synx_create_params));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create hw_fence for client:%d ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"sde_fence_create_hw_fence\0".as_ptr()) as *const u8), (314 as i32), ctl_id, ((*(sde_fence)).base).context, ((*(sde_fence)).base).seqno) };
    } else {
        (*(sde_fence)).hwfence_out_ctl = hw_ctl;
        (*(sde_fence)).hwfence_index = ((hwfence_index) as u64);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"create hfence index:%llu ctl:%d ctx:%llu seqno:%llu name:%s\n\0".as_ptr()) as *const u8), (*(sde_fence)).hwfence_index, ctl_id, ((*(sde_fence)).base).context, ((*(sde_fence)).base).seqno, (((&raw mut (*(sde_fence)).name)) as *mut u8));
            } else {
                (0 as i32);
            }
        }
    }
    return ret;
}

// source line 328
#[inline(always)]
unsafe extern "C" fn _get_client_id_name(mut hw_fence_client_id: i32) -> *mut u8 {
    match ((hw_fence_client_id) as i128) {
        1024 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_GFX_CTX0\0".as_ptr()) as *mut u8);
        },
        1216 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL0\0".as_ptr()) as *mut u8);
        },
        1217 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL1\0".as_ptr()) as *mut u8);
        },
        1218 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL2\0".as_ptr()) as *mut u8);
        },
        1219 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL3\0".as_ptr()) as *mut u8);
        },
        1220 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL4\0".as_ptr()) as *mut u8);
        },
        1221 => '__kf_sw_1: {
            return ((b"SYNX_CLIENT_HW_FENCE_DPU0_CTL5\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *mut u8);
        },
    }
    return ((b"unknown\0".as_ptr()) as *mut u8);
}

// source line 352
unsafe extern "C" fn _cleanup_fences_refcount(mut fences: *mut *mut dma_fence, mut num_fences: u32) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
            dma_fence_put((*(fences).wrapping_offset((i) as isize)));
        }
    }
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_register_hw_fences_wait(mut hw_ctl: *mut sde_hw_ctl, mut fences: *mut *mut dma_fence, mut num_fences: u32) -> i32 {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut params: synx_import_params = core::mem::zeroed::<synx_import_params>();
    let mut handle: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut ctl_id: i32 = 0 as i32;
    let mut temp_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut fence_list: *mut *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut dma_fence);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut array_childs: i32 = (0 as i32);
    let mut array_count: i32 = (0 as i32);
    let mut fence_list_index: i32 = (0 as i32);
    let mut seqno: u64 = 0 as u64;
    if (!(!(hw_ctl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]wrong ctl\n\0".as_ptr()) as *const u8), ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (377 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if IS_ERR_OR_NULL((((*(data)).hw_fence_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected handle for ctl_id:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (384 as i32), ctl_id) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"register for wait fences:%d ctl_id:%d hw_fence_client:%s\n\0".as_ptr()) as *const u8), num_fences, ctl_id, _get_client_id_name((((*(data)).hw_fence_client_id) as i32)));
        } else {
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_1; }
            dma_fence_get((*(fences).wrapping_offset((i) as isize)));
            if dma_fence_is_array((*(fences).wrapping_offset((i) as isize))) {
                { let __old = array_count; let __nv = (__old).wrapping_add(1); array_count = __nv; __old };
                array = { {
}
((((((((*(fences).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) };
                { let __old = array_childs; let __nv = __old.wrapping_add((((*(array)).num_fences) as i32)); array_childs = __nv; __nv };
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"registering fence: ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), (*((*(fences).wrapping_offset((i) as isize)))).context, (*((*(fences).wrapping_offset((i) as isize)))).seqno);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    if ((num_fences) > ((((1 as i32)) as u32))) {
        fence_list = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((((((num_fences).wrapping_sub(((array_count) as u32)))).wrapping_add(((array_childs) as u32)))) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((((((num_fences).wrapping_sub(((array_count) as u32)))).wrapping_add(((array_childs) as u32)))) as u64)).wrapping_mul((8u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut *mut dma_fence);
        if (!(!(fence_list).is_null())) {
            _cleanup_fences_refcount(fences, num_fences);
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_fences))) { break '__kf_loop_2; }
                if dma_fence_is_array((*(fences).wrapping_offset((i) as isize))) {
                    array = { {
}
((((((((*(fences).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) };
                    {
                        j = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((((j) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_3; }
                            dma_fence_get((*((*(array)).fences).wrapping_offset((j) as isize)));
                            (*(fence_list).wrapping_offset(({ let __old = fence_list_index; let __nv = (__old).wrapping_add(1); fence_list_index = __nv; __old }) as isize)) = (*((*(array)).fences).wrapping_offset((j) as isize));
                        }
                    }
                    if ((*(array)).num_fences) != 0 {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (429 as i32), ((-1i128) as i32), ctl_id, num_fences, (*(array)).num_fences, i, (((*((*((*(array)).fences).wrapping_offset(((0 as i32)) as isize)))).context) >> (((32 as i32)) as u32)), (((*((*((*(array)).fences).wrapping_offset(((0 as i32)) as isize)))).context) & ((((4294967295 as u32)) as u64))), (((*((*((*(array)).fences).wrapping_offset(((0 as i32)) as isize)))).seqno) >> (((32 as i32)) as u32)), (((*((*((*(array)).fences).wrapping_offset(((0 as i32)) as isize)))).seqno) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
                    } else {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (432 as i32), ((-1i128) as i32), ctl_id, num_fences, (*(array)).num_fences, i, (60333 as i32), (3235823343 as u32));
                    }
                    dma_fence_put((*(fences).wrapping_offset((i) as isize)));
                } else {
                    (*(fence_list).wrapping_offset(({ let __old = fence_list_index; let __nv = (__old).wrapping_add(1); fence_list_index = __nv; __old }) as isize)) = (*(fences).wrapping_offset((i) as isize));
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (442 as i32), ((-1i128) as i32), ctl_id, num_fences, i, (((*((*(fences).wrapping_offset((i) as isize)))).context) >> (((32 as i32)) as u32)), (((*((*(fences).wrapping_offset((i) as isize)))).context) & ((((4294967295 as u32)) as u64))), (((*((*(fences).wrapping_offset((i) as isize)))).seqno) >> (((32 as i32)) as u32)), (((*((*(fences).wrapping_offset((i) as isize)))).seqno) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
                }
            }
        }
        seqno = (({ let __lp = ((&raw mut (*(data)).hw_fence_array_seqno)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as u64);
        temp_array = dma_fence_array_create(fence_list_index, fence_list, (*(data)).dma_context, ((seqno) as u32));
        if (!(!(temp_array).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to create fence array, cant register for wait\n\0".as_ptr()) as *const u8), ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (450 as i32)) };
            _cleanup_fences_refcount(fences, num_fences);
            kfree(((fence_list) as *const core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (457 as i32), ((-1i128) as i32), ctl_id, fence_list_index, (((*(data)).dma_context) >> (((32 as i32)) as u32)), (((*(data)).dma_context) & ((((4294967295 as u32)) as u64))), ((seqno) >> (((32 as i32)) as u32)), ((seqno) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
        ((params).indv).fence = (((((&raw mut (*(temp_array)).base)) as *mut dma_fence)) as *mut core::ffi::c_void);
    } else {
        let mut tmp_array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
        tmp_array = (if (((dma_fence_is_array((*(fences).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0 { { {
}
((((((((*(fences).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array) });
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (469 as i32), ((-1i128) as i32), ctl_id, num_fences, (((*((*(fences).wrapping_offset(((0 as i32)) as isize)))).context) >> (((32 as i32)) as u32)), (((*((*(fences).wrapping_offset(((0 as i32)) as isize)))).context) & ((((4294967295 as u32)) as u64))), (((*((*(fences).wrapping_offset(((0 as i32)) as isize)))).seqno) >> (((32 as i32)) as u32)), (((*((*(fences).wrapping_offset(((0 as i32)) as isize)))).seqno) & ((((4294967295 as u32)) as u64))), (*((*(fences).wrapping_offset(((0 as i32)) as isize)))).flags, (if !(tmp_array).is_null() { (*(tmp_array)).num_fences } else { (((17476 as i32)) as u32) }), (3235823343 as u32));
        ((params).indv).fence = (((*(fences).wrapping_offset(((0 as i32)) as isize))) as *mut core::ffi::c_void);
    }
    (params).r#type = (((1 as i32)) as u32);
    ((params).indv).new_h_synx = (((&raw mut (handle))) as *mut u32);
    ((params).indv).flags = (((8 as i32)) as u32);
    ret = synx_import((*(data)).hw_fence_handle, (((&raw mut (params))) as *mut synx_import_params));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to register wait fences for ctl_id:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (479 as i32), ctl_id, ret) };
    } else {
        ret = synx_release((*(data)).hw_fence_handle, handle);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to release wait fences for ctl_id:%d ret:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (485 as i32), ctl_id, ret) };
        }
    }
    if !(temp_array).is_null() {
        dma_fence_put((((&raw mut (*(temp_array)).base)) as *mut dma_fence));
    } else {
        dma_fence_put((*(fences).wrapping_offset(((0 as i32)) as isize)));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_register_hw_fences_wait\0".as_ptr()) as *const u8), (494 as i32), (4 as i32), ctl_id, num_fences, ret, (3235823343 as u32));
    return ret;
}

// source line 499
unsafe extern "C" fn _arm_output_hw_fence(mut hw_ctl: *mut sde_hw_ctl, mut vid_mode: bool, mut line_count: u32, mut debugfs_hw_fence: u32) -> i32 {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut ipcc_out_signal: u32 = 0 as u32;
    let mut ctl_id: i32 = 0 as i32;
    if (((((!(!(hw_ctl).is_null()))) || ((!((((*(hw_ctl)).ops).hw_fence_trigger_output_fence).is_some()))))) || ((!((((*(hw_ctl)).ops).hw_fence_update_output_fence).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]missing ctl/trigger or update fence %d\n\0".as_ptr()) as *const u8), ((b"_arm_output_hw_fence\0".as_ptr()) as *const u8), (508 as i32), (((!(!(hw_ctl).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if (((*(data)).ipcc_out_signal_pp_idx) >= ((((2 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Wrong pp_idx:%d, max:%d\n\0".as_ptr()) as *const u8), ((b"_arm_output_hw_fence\0".as_ptr()) as *const u8), (517 as i32), (*(data)).ipcc_out_signal_pp_idx, (2 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ipcc_out_signal = (*((((&raw mut (*(data)).ipcc_out_signal_pp)) as *mut u32)).wrapping_offset(((*(data)).ipcc_out_signal_pp_idx) as isize));
    (*(data)).ipcc_out_signal_pp_idx = { let __a: u32 = { let __lp = ((&raw mut (*(data)).ipcc_out_signal_pp_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"out-fence ctl_id:%d out_signal:%d hw_fence_client:%s\n\0".as_ptr()) as *const u8), ctl_id, ipcc_out_signal, _get_client_id_name((((*(data)).hw_fence_client_id) as i32)));
        } else {
            (0 as i32);
        }
    }
    if (((((((debugfs_hw_fence) as u64)) & ((2 as u64)))) != 0) && ((((*(hw_ctl)).ops).hw_fence_output_timestamp_ctrl).is_some())) {
        ((((*(hw_ctl)).ops).hw_fence_output_timestamp_ctrl).unwrap_unchecked())(hw_ctl, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    ((((*(hw_ctl)).ops).hw_fence_update_output_fence).unwrap_unchecked())(hw_ctl, (*(data)).ipcc_out_client, ipcc_out_signal);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_arm_output_hw_fence\0".as_ptr()) as *const u8), (534 as i32), (4 as i32), ctl_id, ipcc_out_signal, (3235823343 as u32));
    if (line_count) != 0 {
        ((((*(hw_ctl)).ops).hw_fence_trigger_output_fence).unwrap_unchecked())(hw_ctl, (((1 as i32)) as u32));
    } else {
        if (((((vid_mode) as i32)) != 0) && (((((*((*(hw_ctl)).caps)).features) & ((256 as u64)))) != 0)) {
            ((((*(hw_ctl)).ops).hw_fence_trigger_output_fence).unwrap_unchecked())(hw_ctl, (((2 as i32)) as u32));
        } else {
            ((((*(hw_ctl)).ops).hw_fence_trigger_output_fence).unwrap_unchecked())(hw_ctl, (0 as u32));
        }
    }
    return (0 as i32);
}

// source line 548
unsafe extern "C" fn _sde_fence_arm_output_hw_fence(mut ctx: *mut sde_fence_context, mut vid_mode: bool, mut line_count: u32, mut debugfs_hw_fence: u32) -> i32 {
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut fc: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut next: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    spin_lock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    if (list_empty((((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0 {
        spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
        return (0 as i32);
    }
    {
        { { let __v: *mut sde_fence = { {
}
((((((((*((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(fc)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_fence = next; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(next)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fc)).fence_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut fence: *mut dma_fence = (((&raw mut (*(fc)).base)) as *mut dma_fence);
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                continue '__kf_loop_1;
            }
            hw_ctl = (*(fc)).hwfence_out_ctl;
            if (!(!(hw_ctl).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw ctl, this can cause a fence-timeout!\n\0".as_ptr()) as *const u8), ((b"_sde_fence_arm_output_hw_fence\0".as_ptr()) as *const u8), (574 as i32)) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_fence_arm_output_hw_fence\0".as_ptr()) as *const u8), (576 as i32), ((-1i128) as i32), (60333 as i32), (13107 as i32), (*(fence)).flags, (*(fence)).context, (*(fence)).seqno, (3235823343 as u32));
                spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    if !(hw_ctl).is_null() {
        _arm_output_hw_fence(hw_ctl, vid_mode, line_count, debugfs_hw_fence);
    }
    return (0 as i32);
}

// source line 591
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_output_hw_fence_dir_write_init(mut hw_ctl: *mut sde_hw_ctl) {
    if ((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).hw_fence_output_fence_dir_write_init).is_some())) {
        ((((*(hw_ctl)).ops).hw_fence_output_fence_dir_write_init).unwrap_unchecked())(hw_ctl, ((*(hw_ctl)).hwfence_data).txq_wr_ptr_pa, (((2 as i32)) as u32), (4294967295 as u32));
    }
}

// source line 600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_update_hw_fences_txq(mut ctx: *mut sde_fence_context, mut vid_mode: bool, mut line_count: u32, mut debugfs_hw_fence: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut fc: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut next: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut ctl_id: i32 = 0 as i32;
    let mut txq_updated: bool = false;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_exit: {
        ret = (0 as i32);
        hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        txq_updated = ((0 as i32)) != 0;
        spin_lock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0 {
            spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
            return (0 as i32);
        }
        {
            { { let __v: *mut sde_fence = { {
}
((((((((*((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(fc)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_fence = next; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(next)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(fc)).fence_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                fence = (((&raw mut (*(fc)).base)) as *mut dma_fence);
                if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0))) || (((((*(fc)).txq_updated_fence) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                hw_ctl = (*(fc)).hwfence_out_ctl;
                if (!(!(hw_ctl).is_null())) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw ctl, this can cause a fence-timeout!\n\0".as_ptr()) as *const u8), ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (630 as i32)) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (632 as i32), ((-1i128) as i32), (13107 as i32), (*(fence)).flags, (*(fence)).context, (*(fence)).seqno, (60333 as i32), (3235823343 as u32));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
                data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
                if IS_ERR_OR_NULL((((*(data)).hw_fence_handle) as *const core::ffi::c_void)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected handle for ctl_id:%d, this can fence-timeout\n\0".as_ptr()) as *const u8), ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (641 as i32), ctl_id) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (643 as i32), ((-1i128) as i32), (17476 as i32), (*(fence)).flags, (*(fence)).context, (*(fence)).seqno, ctl_id, (60333 as i32), (3235823343 as u32));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (650 as i32), ((-1i128) as i32), ctl_id, (((*(fc)).hwfence_index) >> (((32 as i32)) as u32)), (((*(fc)).hwfence_index) & ((((4294967295 as u32)) as u64))), (*((*(data)).txq_tx_wm_va)), (3235823343 as u32));
                ret = synx_signal((*(data)).hw_fence_handle, (((*(fc)).hwfence_index) as u32), (((2 as i32)) as u32));
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fail txq update index:%llu fctx:%llu seqno:%llu client:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (656 as i32), (*(fc)).hwfence_index, (*(fence)).context, (*(fence)).seqno, (*(data)).hw_fence_client_id) };
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_update_hw_fences_txq\0".as_ptr()) as *const u8), (658 as i32), ((-1i128) as i32), (21845 as i32), (*(fence)).flags, (*(fence)).context, (*(fence)).seqno, ctl_id, (60333 as i32), (3235823343 as u32));
                    break '__lbl_exit;
                }
                if (((*(hw_ctl)).ops).hw_fence_output_fence_dir_write_data).is_some() {
                    ((((*(hw_ctl)).ops).hw_fence_output_fence_dir_write_data).unwrap_unchecked())(hw_ctl, (*((*(data)).txq_tx_wm_va)));
                }
                txq_updated = { let __lp = ((&raw mut (*(fc)).txq_updated_fence)) as *mut bool; let __v: bool = ((1 as i32)) != 0; *__lp = __v; __v };
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"update txq fence:0x%pK ctx:%llu seqno:%llu f:0x%lx ctl:%d vid:%d\n\0".as_ptr()) as *const u8), fence, (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, ctl_id, ((vid_mode) as i32));
                    } else {
                        (0 as i32);
                    }
                }
                if txq_updated {
                    break '__kf_loop_1;
                }
            }
        }
    } // label: exit
    spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    if (((((((txq_updated) as i32)) != 0) && (!(hw_ctl).is_null()))) || ((line_count) != 0)) {
        _sde_fence_arm_output_hw_fence(ctx, vid_mode, line_count, debugfs_hw_fence);
    }
    return ret;
    0 as i32
}

// source line 688
unsafe extern "C" fn _sde_hw_fence_release(mut f: *mut sde_fence) {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut hw_ctl: *mut sde_hw_ctl = (*(f)).hwfence_out_ctl;
    let mut fence: *mut dma_fence = (((&raw mut (*(f)).base)) as *mut dma_fence);
    let mut ctl_id: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    if (!(!(hw_ctl).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid hw_ctl\n\0".as_ptr()) as *const u8), ((b"_sde_hw_fence_release\0".as_ptr()) as *const u8), (700 as i32)) };
        return;
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if IS_ERR_OR_NULL((((*(data)).hw_fence_handle) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unexpected handle for ctl_id:%d\n\0".as_ptr()) as *const u8), ((b"_sde_hw_fence_release\0".as_ptr()) as *const u8), (707 as i32), ctl_id) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"destroy hw fence ctl_id:%d ctx:%llu seqno:%llu name:%s\n\0".as_ptr()) as *const u8), ctl_id, ((*(f)).base).context, ((*(f)).base).seqno, (((&raw mut (*(f)).name)) as *mut u8));
        } else {
            (0 as i32);
        }
    }
    ret = synx_release((*(data)).hw_fence_handle, (((*(f)).hwfence_index) as u32));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to destroy hw_fence for ctl_id:%d ctx:%llu seqno:%llu\n\0".as_ptr()) as *const u8), ((b"_sde_hw_fence_release\0".as_ptr()) as *const u8), (718 as i32), ctl_id, ((*(f)).base).context, ((*(f)).base).seqno) };
    }
}

// source line 721
unsafe extern "C" fn _reset_hw_fence_timeline(mut hw_ctl: *mut sde_hw_ctl) -> i32 {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut ret: i32 = (0 as i32);
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if (!(IS_ERR_OR_NULL((((*(data)).hw_fence_handle) as *const core::ffi::c_void)))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_reset_hw_fence_timeline\0".as_ptr()) as *const u8), (729 as i32), ((-1i128) as i32), (*(data)).hw_fence_client_id, (3235823343 as u32));
        ret = synx_recover((*((*(data)).hw_fence_handle)).r#type);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] failed to reset client %d\n\0".as_ptr()) as *const u8), ((b"_reset_hw_fence_timeline\0".as_ptr()) as *const u8), (732 as i32), (*(data)).hw_fence_client_id) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return ret;
}

// source line 740
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_update_input_hw_fence_signal(mut hw_ctl: *mut sde_hw_ctl, mut debugfs_hw_fence: u32, mut hw_mdp: *mut sde_hw_mdp, mut disable: bool, mut r#override: bool) -> i32 {
    let mut data: *mut sde_hw_fence_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_fence_data);
    let mut ipcc_signal_id: u32 = 0 as u32;
    let mut ipcc_client_id: u32 = 0 as u32;
    let mut ctl_id: i32 = 0 as i32;
    let mut qtime: u64 = 0 as u64;
    if (((((((!(!(hw_mdp).is_null()))) || ((!(!(hw_ctl).is_null()))))) || ((!((((*(hw_ctl)).ops).hw_fence_update_input_fence).is_some()))))) || ((!((((*(hw_ctl)).ops).hw_fence_trigger_sw_override).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]missing ctl/override/update fence %d\n\0".as_ptr()) as *const u8), ((b"sde_fence_update_input_hw_fence_signal\0".as_ptr()) as *const u8), (752 as i32), (((!(!(hw_ctl).is_null()))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ctl_id = (((*(hw_ctl)).idx).wrapping_sub((1 as i32)));
    data = (((&raw mut (*(hw_ctl)).hwfence_data)) as *mut sde_hw_fence_data);
    if disable {
        ((((*(hw_ctl)).ops).hw_fence_ctrl).unwrap_unchecked())(hw_ctl, ((0 as i32)) != 0, ((0 as i32)) != 0, (0 as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
        return ((1 as i32)).wrapping_neg();
    }
    if r#override {
        ((((*(hw_ctl)).ops).hw_fence_ctrl).unwrap_unchecked())(hw_ctl, ((1 as i32)) != 0, ((1 as i32)) != 0, (((1 as i32)) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
        return ((1 as i32)).wrapping_neg();
    }
    if (((((((debugfs_hw_fence) as u64)) & ((1 as u64)))) != 0) && ((((*(hw_mdp)).ops).hw_fence_input_timestamp_ctrl).is_some())) {
        ((((*(hw_mdp)).ops).hw_fence_input_timestamp_ctrl).unwrap_unchecked())(hw_mdp, ((1 as i32)) != 0, ((0 as i32)) != 0);
    }
    ipcc_signal_id = (*(data)).ipcc_in_signal;
    ipcc_client_id = (*(data)).ipcc_in_client;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"configure input signal:%d out client:%d ctl_id:%d\n\0".as_ptr()) as *const u8), ipcc_signal_id, ipcc_client_id, ctl_id);
        } else {
            (0 as i32);
        }
    }
    ((((*(hw_ctl)).ops).hw_fence_update_input_fence).unwrap_unchecked())(hw_ctl, ipcc_client_id, ipcc_signal_id);
    ((((*(hw_ctl)).ops).hw_fence_ctrl).unwrap_unchecked())(hw_ctl, ((1 as i32)) != 0, ((1 as i32)) != 0, (((1 as i32)) as u32), ((0 as i32)) != 0, ((0 as i32)) != 0);
    qtime = ((arch_timer_read_counter).unwrap_unchecked())();
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_update_input_hw_fence_signal\0".as_ptr()) as *const u8), (786 as i32), ((-1i128) as i32), ctl_id, ipcc_signal_id, ipcc_client_id, ((qtime) >> (((32 as i32)) as u32)), ((qtime) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
    return (0 as i32);
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_error_ctx_update(mut ctx: *mut sde_fence_context, mut input_fence_status: i32, mut sde_fence_error_state: u32) {
    if (!(!(ctx).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid fence\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_error_ctx_update\0".as_ptr()) as *const u8), (812 as i32), ((-1i128) as i32), input_fence_status, sde_fence_error_state, (60333 as i32), (3235823343 as u32));
        return;
    }
    ((*(ctx)).sde_fence_error_ctx).fence_error_status = input_fence_status;
    ((*(ctx)).sde_fence_error_ctx).fence_error_state = sde_fence_error_state;
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_sync_get(mut fd: u64) -> *mut core::ffi::c_void {
    return (((if ((((fd) as i32)) >= ((0 as i32))) { sync_file_get_fence(((fd) as i32)) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence) })) as *mut core::ffi::c_void);
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_sync_put(mut fence: *mut core::ffi::c_void) {
    if !(fence).is_null() {
        dma_fence_put(((fence) as *mut dma_fence));
    }
}

// source line 832
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_dump(mut fence: *mut dma_fence) {
    let mut timeline_str: *const u8 = ((b"n/a\0".as_ptr()) as *const u8);
    rcu_read_lock();
    let ops = core::ptr::read_volatile(&raw const (*(fence)).ops);
    let sig_val: u32 = if !ops.is_null() {
        if let Some(s) = (*(ops)).signaled { (s(fence)) as u32 } else { 4294967295u32 }
    } else {
        1u32
    };
    _printk(((b"\x013[drm:%s:%d] [sde error]fence drv name:%s timeline name:%s seqno:0x%llx timeline:%s signaled:0x%x status:%d flags:0x%lx\n\0".as_ptr()) as *const u8), ((b"sde_fence_dump\0".as_ptr()) as *const u8), (843 as i32), dma_fence_driver_name(fence), dma_fence_timeline_name(fence), (*(fence)).seqno, timeline_str, sig_val, dma_fence_get_status(fence), (*(fence)).flags);
    rcu_read_unlock();
}

// source line 846
unsafe extern "C" fn sde_fence_dump_user_fds_info(mut base_fence: *mut dma_fence) {
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut user_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut i: i32 = 0 as i32;
    array = { {
}
(((((((base_fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) };
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(base_fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(base_fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(base_fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(base_fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(base_fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(base_fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                user_fence = (*((*(array)).fences).wrapping_offset((i) as isize));
                if !(user_fence).is_null() {
                    dma_fence_get(user_fence);
                    sde_fence_dump(user_fence);
                    dma_fence_put(user_fence);
                }
            }
        }
    }
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_sync_wait(mut fnc: *mut core::ffi::c_void, mut timeout_ms: i64, mut error_status: *mut i32) -> i64 {
    let mut fence: *mut dma_fence = ((fnc) as *mut dma_fence);
    let mut rc: i32 = 0 as i32;
    let mut status: i32 = (0 as i32);
    if (!(!(fence).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    } else {
        if dma_fence_is_signaled(fence) {
            return (((if (timeout_ms) != 0 { msecs_to_jiffies(((timeout_ms) as u32)) } else { (((1 as i32)) as u64) })) as i64);
        }
    }
    rc = ((dma_fence_wait_timeout(fence, ((1 as i32)) != 0, ((msecs_to_jiffies(((timeout_ms) as u32))) as i64))) as i32);
    if (((((!((rc) != 0))) || (((rc) == (((22 as i32)).wrapping_neg()))))) || (((*(fence)).error) != 0)) {
        status = dma_fence_get_status(fence);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            if ((status) == (((22 as i32)).wrapping_neg())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        { {
}
_printk(((b"\x016[drm] spec fence bind failure status:%d\n\0".as_ptr()) as *const u8), status) };
                    } else {
                        { {
}
_printk(((b"\x016[drm:%s:%d] spec fence bind failure status:%d\n\0".as_ptr()) as *const u8), ((b"sde_sync_wait\0".as_ptr()) as *const u8), (882 as i32), status) };
                    }
                }
                rc = ((9 as i32)).wrapping_neg();
            } else {
                let __ops_signaled: bool = {
                    rcu_read_lock();
                    let __ops = core::ptr::read_volatile(&raw const (*(fence)).ops);
                    let __res = if !__ops.is_null() {
                        if let Some(s) = (*(__ops)).signaled { s(fence) } else { false }
                    } else {
                        true
                    };
                    rcu_read_unlock();
                    __res
                };
                if __ops_signaled {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            { {
}
_printk(((b"\x016[drm] spec fence status:%d\n\0".as_ptr()) as *const u8), status) };
                        } else {
                            { {
}
_printk(((b"\x016[drm:%s:%d] spec fence status:%d\n\0".as_ptr()) as *const u8), ((b"sde_sync_wait\0".as_ptr()) as *const u8), (885 as i32), status) };
                        }
                    }
                } else {
                    sde_fence_dump(fence);
                    sde_fence_dump_user_fds_info(fence);
                }
            }
        } else {
            sde_fence_dump(fence);
        }
    }
    if !(error_status).is_null() {
        (*(error_status)) = (*(fence)).error;
    }
    return ((rc) as i64);
}

// source line 900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_sync_get_name_prefix(mut fence: *mut core::ffi::c_void) -> u32 {
    if fence.is_null() {
        return 0;
    }
    let f: *mut dma_fence = fence as *mut dma_fence;
    rcu_read_lock();
    let name: *const u8 = dma_fence_driver_name(f);
    let mut prefix: u32 = 0;
    if !name.is_null() {
        let mut i: isize = 0;
        while i < 4 {
            let ch = *(name.wrapping_offset(i));
            if ch == 0 {
                break;
            }
            prefix = (prefix << 8) | (ch as u32);
            i += 1;
        }
    }
    rcu_read_unlock();
    prefix
}

// source line 920
unsafe extern "C" fn sde_fence_destroy(mut kref: *mut kref) {
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    if (!(!(kref).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]received invalid kref\n\0".as_ptr()) as *const u8), ((b"sde_fence_destroy\0".as_ptr()) as *const u8), (925 as i32)) };
        return;
    }
    ctx = { {
}
(((((((kref) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((12 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence_context) };
    kfree(((ctx) as *const core::ffi::c_void));
}

// source line 933
#[inline(always)]
unsafe extern "C" fn to_sde_fence(mut fence: *mut dma_fence) -> *mut sde_fence {
    return { {
}
(((((((fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) };
}

// source line 938
unsafe extern "C" fn sde_fence_get_driver_name(mut fence: *mut dma_fence) -> *const u8 {
    let mut f: *mut sde_fence = to_sde_fence(fence);
    return (((((&raw mut (*(f)).name)) as *mut u8)) as *const u8);
}

// source line 945
unsafe extern "C" fn sde_fence_get_timeline_name(mut fence: *mut dma_fence) -> *const u8 {
    let mut f: *mut sde_fence = to_sde_fence(fence);
    return (((((&raw mut (*((*(f)).ctx)).name)) as *mut u8)) as *const u8);
}

// source line 952
unsafe extern "C" fn sde_fence_enable_signaling(mut fence: *mut dma_fence) -> bool {
    return ((1 as i32)) != 0;
}

// source line 957
unsafe extern "C" fn sde_fence_signaled(mut fence: *mut dma_fence) -> bool {
    let mut f: *mut sde_fence = to_sde_fence(fence);
    let mut status: bool = (((((((*(fence)).seqno).wrapping_sub((((*((*(f)).ctx)).done_count) as u64)))) as i32)) <= ((0 as i32)));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"status:%d fence seq:%llu and timeline:%u\n\0".as_ptr()) as *const u8), ((status) as i32), (*(fence)).seqno, (*((*(f)).ctx)).done_count);
        } else {
            (0 as i32);
        }
    }
    return status;
}

// source line 968
unsafe extern "C" fn sde_fence_release(mut fence: *mut dma_fence) {
    let mut f: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    if !(fence).is_null() {
        f = to_sde_fence(fence);
        _sde_hw_fence_release(f);
        kref_put((((&raw mut (*((*(f)).ctx)).kref)) as *mut kref), Some(sde_fence_destroy));
        kfree(((f) as *const core::ffi::c_void));
    }
}

// source line 1018
unsafe extern "C" fn _sde_fence_create_fd(mut fence_ctx: *mut core::ffi::c_void, mut val: u32, mut hw_ctl: *mut sde_hw_ctl) -> i32 {
    let mut sde_fence: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut sync_file: *mut sync_file = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file);
    let mut fd: i32 = 0 as i32;
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        fd = ((22 as i32)).wrapping_neg();
        ctx = ((fence_ctx) as *mut sde_fence_context);
        if (!(!(ctx).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid context\n\0".as_ptr()) as *const u8), ((b"_sde_fence_create_fd\0".as_ptr()) as *const u8), (1026 as i32)) };
            break '__lbl_exit;
        }
        sde_fence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((144u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_fence);
        if (!(!(sde_fence).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(sde_fence)).ctx = ((fence_ctx) as *mut sde_fence_context);
        snprintf((((&raw mut (*(sde_fence)).name)) as *mut u8), (((24 as i32)) as u64), ((b"sde_fence:%s:%u\0".as_ptr()) as *const u8), (((&raw mut (*((*(sde_fence)).ctx)).name)) as *mut u8), val);
        dma_fence_init((((&raw mut (*(sde_fence)).base)) as *mut dma_fence), (((((&raw mut (sde_fence_ops))) as *mut dma_fence_ops)) as *const dma_fence_ops), (((&raw mut (*(ctx)).lock)) as *mut spinlock), (*(ctx)).context, ((val) as u64));
        kref_get((((&raw mut (*(ctx)).kref)) as *mut kref));
        ((*(ctx)).sde_fence_error_ctx).curr_frame_fence_seqno = val;
        fd = get_unused_fd_flags((0 as u32));
        if ((fd) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get_unused_fd_flags(), %s\n\0".as_ptr()) as *const u8), ((b"_sde_fence_create_fd\0".as_ptr()) as *const u8), (1047 as i32), (((&raw mut (*(sde_fence)).name)) as *mut u8)) };
            dma_fence_put((((&raw mut (*(sde_fence)).base)) as *mut dma_fence));
            break '__lbl_exit;
        }
        sync_file = sync_file_create((((&raw mut (*(sde_fence)).base)) as *mut dma_fence));
        if ((sync_file) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_file))) {
            put_unused_fd(((fd) as u32));
            fd = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]couldn't create fence, %s\n\0".as_ptr()) as *const u8), ((b"_sde_fence_create_fd\0".as_ptr()) as *const u8), (1057 as i32), (((&raw mut (*(sde_fence)).name)) as *mut u8)) };
            dma_fence_put((((&raw mut (*(sde_fence)).base)) as *mut dma_fence));
            break '__lbl_exit;
        }
        if !(hw_ctl).is_null() {
            sde_fence_create_hw_fence(hw_ctl, sde_fence);
        }
        fd_install(((fd) as u32), (*(sync_file)).file);
        (*(sde_fence)).fd = fd;
        spin_lock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
        list_add_tail((((&raw mut (*(sde_fence)).fence_list)) as *mut list_head), (((&raw mut (*(ctx)).fence_list_head)) as *mut list_head));
        spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    } // label: exit
    return fd;
    0 as i32
}

// source line 1077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_init(mut name: *const u8, mut drm_id: u32) -> *mut sde_fence_context {
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    if (!(!(name).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_fence_init\0".as_ptr()) as *const u8), (1082 as i32)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_fence_context);
    }
    ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((88u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_fence_context);
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc fence ctx\n\0".as_ptr()) as *const u8), ((b"sde_fence_init\0".as_ptr()) as *const u8), (1089 as i32)) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_fence_context);
    }
    sized_strscpy((((&raw mut (*(ctx)).name)) as *mut u8), name, (24 as u64));
    (*(ctx)).drm_id = drm_id;
    kref_init((((&raw mut (*(ctx)).kref)) as *mut kref));
    (*(ctx)).context = dma_fence_context_alloc((((1 as i32)) as u32));
    {
        spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock));
        (*((((&raw mut (*(ctx)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
        (*((((&raw mut (*(ctx)).list_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head));
    return ctx;
}

// source line 1105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_deinit(mut ctx: *mut sde_fence_context) {
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid fence\n\0".as_ptr()) as *const u8), ((b"sde_fence_deinit\0".as_ptr()) as *const u8), (1108 as i32)) };
        return;
    }
    kref_put((((&raw mut (*(ctx)).kref)) as *mut kref), Some(sde_fence_destroy));
}

// source line 1115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_prepare(mut ctx: *mut sde_fence_context) {
    let mut flags: u64 = 0 as u64;
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), fence %pK\n\0".as_ptr()) as *const u8), ((b"sde_fence_prepare\0".as_ptr()) as *const u8), (1120 as i32), ctx) };
    } else {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        { let __lp = ((&raw mut (*(ctx)).commit_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
    }
}

// source line 1128
unsafe extern "C" fn _sde_fence_trigger(mut ctx: *mut sde_fence_context, mut error: bool, mut ts: i64) {
    let mut flags: u64 = 0 as u64;
    let mut fc: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut next: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut is_signaled: bool = false;
    let mut fence_error_state: u32 = 0 as u32;
    let mut fence_error_ctx: *mut sde_fence_error_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_error_ctx);
    '__lbl_end: {
        is_signaled = ((0 as i32)) != 0;
        fence_error_state = (0 as u32);
        kref_get((((&raw mut (*(ctx)).kref)) as *mut kref));
        spin_lock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
        if (list_empty((((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0 {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"nothing to trigger!\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        fence_error_ctx = (((&raw mut (*(ctx)).sde_fence_error_ctx)) as *mut sde_fence_error_ctx);
        {
            { { let __v: *mut sde_fence = { {
}
((((((((*((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(fc)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_fence = next; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(next)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(fc)).fence_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if error {
                    dma_fence_set_error((((&raw mut (*(fc)).base)) as *mut dma_fence), ((16 as i32)).wrapping_neg());
                }
                fence_error_state = (*(fence_error_ctx)).fence_error_state;
                if (fence_error_state) != 0 {
                    if ((((fence_error_state) == ((((4 as i32)) as u32)))) && ((((((*(fence_error_ctx)).last_good_frame_fence_seqno) as u64)) == (((*(fc)).base).seqno)))) {
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_fence_trigger\0".as_ptr()) as *const u8), (1156 as i32), ((-1i128) as i32), (*(fence_error_ctx)).last_good_frame_fence_seqno, fence_error_state, (13107 as i32), (3235823343 as u32));
                        spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
                        continue '__kf_loop_1;
                    } else {
                        if ((((((((fence_error_state) == ((((4 as i32)) as u32)))) || (((fence_error_state) == ((((3 as i32)) as u32)))))) || (((fence_error_state) == ((((1 as i32)) as u32)))))) && ((((*(fence_error_ctx)).fence_error_status) < ((0 as i32))))) {
                            dma_fence_set_error((((&raw mut (*(fc)).base)) as *mut dma_fence), (*(fence_error_ctx)).fence_error_status);
                            dma_fence_signal_timestamp_locked((((&raw mut (*(fc)).base)) as *mut dma_fence), ts);
                            spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_fence_trigger\0".as_ptr()) as *const u8), (1168 as i32), ((-1i128) as i32), fence_error_state, (*(fence_error_ctx)).fence_error_status, ktime_to_us(ts), ((*(fc)).base).seqno, (17476 as i32), (3235823343 as u32));
                            list_del_init((((&raw mut (*(fc)).fence_list)) as *mut list_head));
                            dma_fence_put((((&raw mut (*(fc)).base)) as *mut dma_fence));
                            continue '__kf_loop_1;
                        }
                    }
                }
                is_signaled = sde_fence_signaled((((&raw mut (*(fc)).base)) as *mut dma_fence));
                if is_signaled {
                    dma_fence_signal_timestamp_locked((((&raw mut (*(fc)).base)) as *mut dma_fence), ts);
                }
                spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
                if is_signaled {
                    list_del_init((((&raw mut (*(fc)).fence_list)) as *mut list_head));
                    dma_fence_put((((&raw mut (*(fc)).base)) as *mut dma_fence));
                }
            }
        }
    } // label: end
    spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    kref_put((((&raw mut (*(ctx)).kref)) as *mut kref), Some(sde_fence_destroy));
}

// source line 1190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_create(mut ctx: *mut sde_fence_context, mut val: *mut u64, mut offset: u32, mut hw_ctl: *mut sde_hw_ctl) -> i32 {
    let mut trigger_value: u32 = 0 as u32;
    let mut fd: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut flags: u64 = 0 as u64;
    if (((!(!(ctx).is_null()))) || ((!(!(val).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), fence %d, pval %d\n\0".as_ptr()) as *const u8), ((b"sde_fence_create\0".as_ptr()) as *const u8), (1199 as i32), ((((ctx) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context)))) as i32), ((((val) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u64)))) as i32)) };
        return rc;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    trigger_value = (((*(ctx)).commit_count).wrapping_add(offset));
    spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
    fd = _sde_fence_create_fd(((ctx) as *mut core::ffi::c_void), trigger_value, hw_ctl);
    (*(val)) = ((fd) as u64);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fd:%d trigger:%d commit:%d offset:%d\n\0".as_ptr()) as *const u8), fd, trigger_value, (*(ctx)).commit_count, offset);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_create\0".as_ptr()) as *const u8), (1220 as i32), ((-1i128) as i32), (*(ctx)).drm_id, trigger_value, fd, (if !(hw_ctl).is_null() { (*(hw_ctl)).idx } else { (0 as i32) }), (3235823343 as u32));
    rc = (if ((fd) >= ((0 as i32))) { (0 as i32) } else { fd });
    return rc;
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_signal(mut ctx: *mut sde_fence_context, mut ts: i64, mut fence_event: u32, mut hw_ctl: *mut sde_hw_ctl) {
    let mut flags: u64 = 0 as u64;
    if (!(!(ctx).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid ctx, %pK\n\0".as_ptr()) as *const u8), ((b"sde_fence_signal\0".as_ptr()) as *const u8), (1232 as i32), ctx) };
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(ctx)).lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((fence_event) == ((((1 as i32)) as u32))) {
        if !(hw_ctl).is_null() {
            _reset_hw_fence_timeline(hw_ctl);
        }
        if (((((((*(ctx)).done_count).wrapping_sub((*(ctx)).commit_count))) as i32)) < ((0 as i32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"timeline reset attempt! ctx:0x%x done count:%d commit:%d\n\0".as_ptr()) as *const u8), (*(ctx)).drm_id, (*(ctx)).done_count, (*(ctx)).commit_count);
                } else {
                    (0 as i32);
                }
            }
            (*(ctx)).done_count = (*(ctx)).commit_count;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_signal\0".as_ptr()) as *const u8), (1249 as i32), ((-1i128) as i32), (*(ctx)).drm_id, (*(ctx)).done_count, (*(ctx)).commit_count, ktime_to_us(ts), fence_event, (13107 as i32), (3235823343 as u32));
        } else {
            spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
            return;
        }
    } else {
        if (((((((*(ctx)).done_count).wrapping_sub((*(ctx)).commit_count))) as i32)) < ((0 as i32))) {
            { let __lp = ((&raw mut (*(ctx)).done_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"fence_signal:done count:%d commit count:%d\n\0".as_ptr()) as *const u8), (*(ctx)).done_count, (*(ctx)).commit_count);
                } else {
                    (0 as i32);
                }
            }
        } else {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]extra signal attempt! done count:%d commit:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_signal\0".as_ptr()) as *const u8), (1260 as i32), (*(ctx)).done_count, (*(ctx)).commit_count) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_signal\0".as_ptr()) as *const u8), (1262 as i32), ((-1i128) as i32), (*(ctx)).drm_id, (*(ctx)).done_count, (*(ctx)).commit_count, ktime_to_us(ts), fence_event, (2989 as i32), (3235823343 as u32));
            spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
            return;
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(ctx)).lock)) as *mut spinlock), flags);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_fence_signal\0".as_ptr()) as *const u8), (1269 as i32), ((-1i128) as i32), (*(ctx)).drm_id, (*(ctx)).done_count, (*(ctx)).commit_count, ktime_to_us(ts), (3235823343 as u32));
    _sde_fence_trigger(ctx, ((fence_event) == ((((2 as i32)) as u32))), ts);
}

// source line 1274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_timeline_status(mut ctx: *mut sde_fence_context, mut drm_obj: *mut drm_mode_object) {
    let mut obj_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(ctx).is_null()))) || ((!(!(drm_obj).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input params\n\0".as_ptr()) as *const u8), ((b"sde_fence_timeline_status\0".as_ptr()) as *const u8), (1280 as i32)) };
        return;
    }
    match (((*(drm_obj)).r#type) as i128) {
        3435973836 => '__kf_sw_1: {
            obj_name = ((b"crtc\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3233857728 => '__kf_sw_1: {
            obj_name = ((b"connector\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            obj_name = ((b"unknown\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]drm obj:%s id:%d type:0x%x done_count:%d commit_count:%d\n\0".as_ptr()) as *const u8), ((b"sde_fence_timeline_status\0".as_ptr()) as *const u8), (1298 as i32), obj_name, (*(drm_obj)).id, (*(drm_obj)).r#type, (*(ctx)).done_count, (*(ctx)).commit_count) };
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_fence_list_dump(mut fence: *mut dma_fence, mut s: *mut *mut seq_file) {
    let mut timeline_str: *const u8 = ((b"n/a\0".as_ptr()) as *const u8);
    rcu_read_lock();
    let ops = core::ptr::read_volatile(&raw const (*(fence)).ops);
    let sig_val: u32 = if !ops.is_null() {
        if let Some(f) = (*(ops)).signaled { (f(fence)) as u32 } else { 4294967295u32 }
    } else {
        1u32
    };
    seq_printf((*(s)), ((b"fence name:%s timeline name:%s seqno:0x%llx timeline:%s signaled:0x%x\n\0".as_ptr()) as *const u8), dma_fence_driver_name(fence), dma_fence_timeline_name(fence), (*(fence)).seqno, timeline_str, sig_val);
    rcu_read_unlock();
}

// source line 1313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_debugfs_timeline_dump(mut ctx: *mut sde_fence_context, mut drm_obj: *mut drm_mode_object, mut s: *mut *mut seq_file) {
    let mut obj_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut fc: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut next: *mut sde_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    if (((!(!(ctx).is_null()))) || ((!(!(drm_obj).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input params\n\0".as_ptr()) as *const u8), ((b"sde_debugfs_timeline_dump\0".as_ptr()) as *const u8), (1321 as i32)) };
        return;
    }
    match (((*(drm_obj)).r#type) as i128) {
        3435973836 => '__kf_sw_1: {
            obj_name = ((b"crtc\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        3233857728 => '__kf_sw_1: {
            obj_name = ((b"connector\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            obj_name = ((b"unknown\0".as_ptr()) as *mut u8);
            break '__kf_sw_1;
        },
    }
    seq_printf((*(s)), ((b"drm obj:%s id:%d type:0x%x done_count:%d commit_count:%d\n\0".as_ptr()) as *const u8), obj_name, (*(drm_obj)).id, (*(drm_obj)).r#type, (*(ctx)).done_count, (*(ctx)).commit_count);
    spin_lock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
    {
        { { let __v: *mut sde_fence = { {
}
((((((((*((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(fc)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut sde_fence = next; fc = __v; __v }; { let __v: *mut sde_fence = { {
}
(((((((((*(next)).fence_list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((96 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_fence) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fc)).fence_list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ctx)).fence_list_head)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            fence = (((&raw mut (*(fc)).base)) as *mut dma_fence);
            sde_fence_list_dump(fence, s);
        }
    }
    spin_unlock((((&raw mut (*(ctx)).list_lock)) as *mut spinlock));
}

