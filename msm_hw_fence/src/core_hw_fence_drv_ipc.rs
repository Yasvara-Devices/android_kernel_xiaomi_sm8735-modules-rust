// ===========================================================================
// LAYER 1: Module Core Logic — hw_fence_drv_ipc
// Source: qcom/opensource/mm-drivers/hw_fence/src/hw_fence_drv_ipc.c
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
    pub static mut hw_fence_clients_ipc_map: [hw_fence_client_ipc_map; 30] = unsafe { { let mut __init: [hw_fence_client_ipc_map; 30] = core::mem::zeroed();
__init[0].ipc_client_id_virt = (8 as i32);
__init[0].ipc_client_id_phys = (8 as i32);
__init[0].ipc_signal_id = (1 as i32);
__init[0].update_rxq = ((1 as i32)) != 0;
__init[0].signaled_update_rxq = ((1 as i32)) != 0;
__init[0].signaled_send_ipc = ((1 as i32)) != 0;
__init[0].txq_update_send_ipc = ((0 as i32)) != 0;
__init[1].ipc_client_id_virt = (9 as i32);
__init[1].ipc_client_id_phys = (9 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[1].update_rxq = ((1 as i32)) != 0;
__init[1].signaled_update_rxq = ((0 as i32)) != 0;
__init[1].signaled_send_ipc = ((0 as i32)) != 0;
__init[1].txq_update_send_ipc = ((1 as i32)) != 0;
__init[2].ipc_client_id_virt = (25 as i32);
__init[2].ipc_client_id_phys = (25 as i32);
__init[2].ipc_signal_id = (0 as i32);
__init[2].update_rxq = ((0 as i32)) != 0;
__init[2].signaled_update_rxq = ((0 as i32)) != 0;
__init[2].signaled_send_ipc = ((1 as i32)) != 0;
__init[2].txq_update_send_ipc = ((0 as i32)) != 0;
__init[3].ipc_client_id_virt = (25 as i32);
__init[3].ipc_client_id_phys = (25 as i32);
__init[3].ipc_signal_id = (1 as i32);
__init[3].update_rxq = ((0 as i32)) != 0;
__init[3].signaled_update_rxq = ((0 as i32)) != 0;
__init[3].signaled_send_ipc = ((1 as i32)) != 0;
__init[3].txq_update_send_ipc = ((0 as i32)) != 0;
__init[4].ipc_client_id_virt = (25 as i32);
__init[4].ipc_client_id_phys = (25 as i32);
__init[4].ipc_signal_id = (2 as i32);
__init[4].update_rxq = ((0 as i32)) != 0;
__init[4].signaled_update_rxq = ((0 as i32)) != 0;
__init[4].signaled_send_ipc = ((1 as i32)) != 0;
__init[4].txq_update_send_ipc = ((0 as i32)) != 0;
__init[5].ipc_client_id_virt = (25 as i32);
__init[5].ipc_client_id_phys = (25 as i32);
__init[5].ipc_signal_id = (3 as i32);
__init[5].update_rxq = ((0 as i32)) != 0;
__init[5].signaled_update_rxq = ((0 as i32)) != 0;
__init[5].signaled_send_ipc = ((1 as i32)) != 0;
__init[5].txq_update_send_ipc = ((0 as i32)) != 0;
__init[6].ipc_client_id_virt = (25 as i32);
__init[6].ipc_client_id_phys = (25 as i32);
__init[6].ipc_signal_id = (4 as i32);
__init[6].update_rxq = ((0 as i32)) != 0;
__init[6].signaled_update_rxq = ((0 as i32)) != 0;
__init[6].signaled_send_ipc = ((1 as i32)) != 0;
__init[6].txq_update_send_ipc = ((0 as i32)) != 0;
__init[7].ipc_client_id_virt = (25 as i32);
__init[7].ipc_client_id_phys = (25 as i32);
__init[7].ipc_signal_id = (5 as i32);
__init[7].update_rxq = ((0 as i32)) != 0;
__init[7].signaled_update_rxq = ((0 as i32)) != 0;
__init[7].signaled_send_ipc = ((1 as i32)) != 0;
__init[7].txq_update_send_ipc = ((0 as i32)) != 0;
__init[8].ipc_client_id_virt = (8 as i32);
__init[8].ipc_client_id_phys = (8 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[8].update_rxq = ((1 as i32)) != 0;
__init[8].signaled_update_rxq = ((1 as i32)) != 0;
__init[8].signaled_send_ipc = ((0 as i32)) != 0;
__init[8].txq_update_send_ipc = ((1 as i32)) != 0;
__init[9].ipc_client_id_virt = (8 as i32);
__init[9].ipc_client_id_phys = (8 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[9].update_rxq = ((1 as i32)) != 0;
__init[9].signaled_update_rxq = ((1 as i32)) != 0;
__init[9].signaled_send_ipc = ((0 as i32)) != 0;
__init[9].txq_update_send_ipc = ((1 as i32)) != 0;
__init[10].ipc_client_id_virt = (8 as i32);
__init[10].ipc_client_id_phys = (8 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[10].update_rxq = ((1 as i32)) != 0;
__init[10].signaled_update_rxq = ((1 as i32)) != 0;
__init[10].signaled_send_ipc = ((0 as i32)) != 0;
__init[10].txq_update_send_ipc = ((1 as i32)) != 0;
__init[11].ipc_client_id_virt = (8 as i32);
__init[11].ipc_client_id_phys = (8 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[11].update_rxq = ((1 as i32)) != 0;
__init[11].signaled_update_rxq = ((1 as i32)) != 0;
__init[11].signaled_send_ipc = ((0 as i32)) != 0;
__init[11].txq_update_send_ipc = ((1 as i32)) != 0;
__init[12].ipc_client_id_virt = (8 as i32);
__init[12].ipc_client_id_phys = (8 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[12].update_rxq = ((1 as i32)) != 0;
__init[12].signaled_update_rxq = ((1 as i32)) != 0;
__init[12].signaled_send_ipc = ((0 as i32)) != 0;
__init[12].txq_update_send_ipc = ((1 as i32)) != 0;
__init[13].ipc_client_id_virt = (8 as i32);
__init[13].ipc_client_id_phys = (8 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[13].update_rxq = ((1 as i32)) != 0;
__init[13].signaled_update_rxq = ((1 as i32)) != 0;
__init[13].signaled_send_ipc = ((0 as i32)) != 0;
__init[13].txq_update_send_ipc = ((1 as i32)) != 0;
__init[14].ipc_client_id_virt = (8 as i32);
__init[14].ipc_client_id_phys = (8 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init[14].update_rxq = ((1 as i32)) != 0;
__init[14].signaled_update_rxq = ((1 as i32)) != 0;
__init[14].signaled_send_ipc = ((0 as i32)) != 0;
__init[14].txq_update_send_ipc = ((1 as i32)) != 0;
__init[15].ipc_client_id_virt = (11 as i32);
__init[15].ipc_client_id_phys = (11 as i32);
__init[15].ipc_signal_id = (0 as i32);
__init[15].update_rxq = ((1 as i32)) != 0;
__init[15].signaled_update_rxq = ((1 as i32)) != 0;
__init[15].signaled_send_ipc = ((1 as i32)) != 0;
__init[15].txq_update_send_ipc = ((0 as i32)) != 0;
__init[16].ipc_client_id_virt = (12 as i32);
__init[16].ipc_client_id_phys = (12 as i32);
__init[16].ipc_signal_id = (0 as i32);
__init[16].update_rxq = ((1 as i32)) != 0;
__init[16].signaled_update_rxq = ((1 as i32)) != 0;
__init[16].signaled_send_ipc = ((1 as i32)) != 0;
__init[16].txq_update_send_ipc = ((0 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_clients_ipc_map_v2: [hw_fence_client_ipc_map; 30] = unsafe { { let mut __init: [hw_fence_client_ipc_map; 30] = core::mem::zeroed();
__init[0].ipc_client_id_virt = (8 as i32);
__init[0].ipc_client_id_phys = (3 as i32);
__init[0].ipc_signal_id = (1 as i32);
__init[0].update_rxq = ((1 as i32)) != 0;
__init[0].signaled_update_rxq = ((1 as i32)) != 0;
__init[0].signaled_send_ipc = ((1 as i32)) != 0;
__init[0].txq_update_send_ipc = ((0 as i32)) != 0;
__init[1].ipc_client_id_virt = (9 as i32);
__init[1].ipc_client_id_phys = (4 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[1].update_rxq = ((1 as i32)) != 0;
__init[1].signaled_update_rxq = ((0 as i32)) != 0;
__init[1].signaled_send_ipc = ((0 as i32)) != 0;
__init[1].txq_update_send_ipc = ((1 as i32)) != 0;
__init[2].ipc_client_id_virt = (25 as i32);
__init[2].ipc_client_id_phys = (9 as i32);
__init[2].ipc_signal_id = (0 as i32);
__init[2].update_rxq = ((0 as i32)) != 0;
__init[2].signaled_update_rxq = ((0 as i32)) != 0;
__init[2].signaled_send_ipc = ((1 as i32)) != 0;
__init[2].txq_update_send_ipc = ((0 as i32)) != 0;
__init[3].ipc_client_id_virt = (25 as i32);
__init[3].ipc_client_id_phys = (9 as i32);
__init[3].ipc_signal_id = (1 as i32);
__init[3].update_rxq = ((0 as i32)) != 0;
__init[3].signaled_update_rxq = ((0 as i32)) != 0;
__init[3].signaled_send_ipc = ((1 as i32)) != 0;
__init[3].txq_update_send_ipc = ((0 as i32)) != 0;
__init[4].ipc_client_id_virt = (25 as i32);
__init[4].ipc_client_id_phys = (9 as i32);
__init[4].ipc_signal_id = (2 as i32);
__init[4].update_rxq = ((0 as i32)) != 0;
__init[4].signaled_update_rxq = ((0 as i32)) != 0;
__init[4].signaled_send_ipc = ((1 as i32)) != 0;
__init[4].txq_update_send_ipc = ((0 as i32)) != 0;
__init[5].ipc_client_id_virt = (25 as i32);
__init[5].ipc_client_id_phys = (9 as i32);
__init[5].ipc_signal_id = (3 as i32);
__init[5].update_rxq = ((0 as i32)) != 0;
__init[5].signaled_update_rxq = ((0 as i32)) != 0;
__init[5].signaled_send_ipc = ((1 as i32)) != 0;
__init[5].txq_update_send_ipc = ((0 as i32)) != 0;
__init[6].ipc_client_id_virt = (25 as i32);
__init[6].ipc_client_id_phys = (9 as i32);
__init[6].ipc_signal_id = (4 as i32);
__init[6].update_rxq = ((0 as i32)) != 0;
__init[6].signaled_update_rxq = ((0 as i32)) != 0;
__init[6].signaled_send_ipc = ((1 as i32)) != 0;
__init[6].txq_update_send_ipc = ((0 as i32)) != 0;
__init[7].ipc_client_id_virt = (25 as i32);
__init[7].ipc_client_id_phys = (9 as i32);
__init[7].ipc_signal_id = (5 as i32);
__init[7].update_rxq = ((0 as i32)) != 0;
__init[7].signaled_update_rxq = ((0 as i32)) != 0;
__init[7].signaled_send_ipc = ((1 as i32)) != 0;
__init[7].txq_update_send_ipc = ((0 as i32)) != 0;
__init[8].ipc_client_id_virt = (8 as i32);
__init[8].ipc_client_id_phys = (3 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[8].update_rxq = ((1 as i32)) != 0;
__init[8].signaled_update_rxq = ((1 as i32)) != 0;
__init[8].signaled_send_ipc = ((0 as i32)) != 0;
__init[8].txq_update_send_ipc = ((1 as i32)) != 0;
__init[9].ipc_client_id_virt = (8 as i32);
__init[9].ipc_client_id_phys = (3 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[9].update_rxq = ((1 as i32)) != 0;
__init[9].signaled_update_rxq = ((1 as i32)) != 0;
__init[9].signaled_send_ipc = ((0 as i32)) != 0;
__init[9].txq_update_send_ipc = ((1 as i32)) != 0;
__init[10].ipc_client_id_virt = (8 as i32);
__init[10].ipc_client_id_phys = (3 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[10].update_rxq = ((1 as i32)) != 0;
__init[10].signaled_update_rxq = ((1 as i32)) != 0;
__init[10].signaled_send_ipc = ((0 as i32)) != 0;
__init[10].txq_update_send_ipc = ((1 as i32)) != 0;
__init[11].ipc_client_id_virt = (8 as i32);
__init[11].ipc_client_id_phys = (3 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[11].update_rxq = ((1 as i32)) != 0;
__init[11].signaled_update_rxq = ((1 as i32)) != 0;
__init[11].signaled_send_ipc = ((0 as i32)) != 0;
__init[11].txq_update_send_ipc = ((1 as i32)) != 0;
__init[12].ipc_client_id_virt = (8 as i32);
__init[12].ipc_client_id_phys = (3 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[12].update_rxq = ((1 as i32)) != 0;
__init[12].signaled_update_rxq = ((1 as i32)) != 0;
__init[12].signaled_send_ipc = ((0 as i32)) != 0;
__init[12].txq_update_send_ipc = ((1 as i32)) != 0;
__init[13].ipc_client_id_virt = (8 as i32);
__init[13].ipc_client_id_phys = (3 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[13].update_rxq = ((1 as i32)) != 0;
__init[13].signaled_update_rxq = ((1 as i32)) != 0;
__init[13].signaled_send_ipc = ((0 as i32)) != 0;
__init[13].txq_update_send_ipc = ((1 as i32)) != 0;
__init[14].ipc_client_id_virt = (8 as i32);
__init[14].ipc_client_id_phys = (3 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init[14].update_rxq = ((1 as i32)) != 0;
__init[14].signaled_update_rxq = ((1 as i32)) != 0;
__init[14].signaled_send_ipc = ((0 as i32)) != 0;
__init[14].txq_update_send_ipc = ((1 as i32)) != 0;
__init[15].ipc_client_id_virt = (11 as i32);
__init[15].ipc_client_id_phys = (5 as i32);
__init[15].ipc_signal_id = (0 as i32);
__init[15].update_rxq = ((1 as i32)) != 0;
__init[15].signaled_update_rxq = ((1 as i32)) != 0;
__init[15].signaled_send_ipc = ((1 as i32)) != 0;
__init[15].txq_update_send_ipc = ((0 as i32)) != 0;
__init[16].ipc_client_id_virt = (12 as i32);
__init[16].ipc_client_id_phys = (8 as i32);
__init[16].ipc_signal_id = (0 as i32);
__init[16].update_rxq = ((1 as i32)) != 0;
__init[16].signaled_update_rxq = ((1 as i32)) != 0;
__init[16].signaled_send_ipc = ((1 as i32)) != 0;
__init[16].txq_update_send_ipc = ((0 as i32)) != 0;
__init[17].ipc_client_id_virt = (0 as i32);
__init[17].ipc_client_id_phys = (0 as i32);
__init[17].ipc_signal_id = (0 as i32);
__init[17].update_rxq = ((0 as i32)) != 0;
__init[17].signaled_update_rxq = ((0 as i32)) != 0;
__init[17].signaled_send_ipc = ((0 as i32)) != 0;
__init[17].txq_update_send_ipc = ((0 as i32)) != 0;
__init[18].ipc_client_id_virt = (128 as i32);
__init[18].ipc_client_id_phys = (11 as i32);
__init[18].ipc_signal_id = (0 as i32);
__init[18].update_rxq = ((0 as i32)) != 0;
__init[18].signaled_update_rxq = ((0 as i32)) != 0;
__init[18].signaled_send_ipc = ((1 as i32)) != 0;
__init[18].txq_update_send_ipc = ((0 as i32)) != 0;
__init[19].ipc_client_id_virt = (129 as i32);
__init[19].ipc_client_id_phys = (12 as i32);
__init[19].ipc_signal_id = (0 as i32);
__init[19].update_rxq = ((0 as i32)) != 0;
__init[19].signaled_update_rxq = ((0 as i32)) != 0;
__init[19].signaled_send_ipc = ((1 as i32)) != 0;
__init[19].txq_update_send_ipc = ((0 as i32)) != 0;
__init[20].ipc_client_id_virt = (130 as i32);
__init[20].ipc_client_id_phys = (13 as i32);
__init[20].ipc_signal_id = (0 as i32);
__init[20].update_rxq = ((0 as i32)) != 0;
__init[20].signaled_update_rxq = ((0 as i32)) != 0;
__init[20].signaled_send_ipc = ((1 as i32)) != 0;
__init[20].txq_update_send_ipc = ((0 as i32)) != 0;
__init[21].ipc_client_id_virt = (131 as i32);
__init[21].ipc_client_id_phys = (14 as i32);
__init[21].ipc_signal_id = (0 as i32);
__init[21].update_rxq = ((0 as i32)) != 0;
__init[21].signaled_update_rxq = ((0 as i32)) != 0;
__init[21].signaled_send_ipc = ((1 as i32)) != 0;
__init[21].txq_update_send_ipc = ((0 as i32)) != 0;
__init[22].ipc_client_id_virt = (132 as i32);
__init[22].ipc_client_id_phys = (15 as i32);
__init[22].ipc_signal_id = (0 as i32);
__init[22].update_rxq = ((0 as i32)) != 0;
__init[22].signaled_update_rxq = ((0 as i32)) != 0;
__init[22].signaled_send_ipc = ((1 as i32)) != 0;
__init[22].txq_update_send_ipc = ((0 as i32)) != 0;
__init[23].ipc_client_id_virt = (133 as i32);
__init[23].ipc_client_id_phys = (16 as i32);
__init[23].ipc_signal_id = (0 as i32);
__init[23].update_rxq = ((0 as i32)) != 0;
__init[23].signaled_update_rxq = ((0 as i32)) != 0;
__init[23].signaled_send_ipc = ((1 as i32)) != 0;
__init[23].txq_update_send_ipc = ((0 as i32)) != 0;
__init[24].ipc_client_id_virt = (134 as i32);
__init[24].ipc_client_id_phys = (17 as i32);
__init[24].ipc_signal_id = (0 as i32);
__init[24].update_rxq = ((0 as i32)) != 0;
__init[24].signaled_update_rxq = ((0 as i32)) != 0;
__init[24].signaled_send_ipc = ((1 as i32)) != 0;
__init[24].txq_update_send_ipc = ((0 as i32)) != 0;
__init[25].ipc_client_id_virt = (135 as i32);
__init[25].ipc_client_id_phys = (18 as i32);
__init[25].ipc_signal_id = (0 as i32);
__init[25].update_rxq = ((0 as i32)) != 0;
__init[25].signaled_update_rxq = ((0 as i32)) != 0;
__init[25].signaled_send_ipc = ((1 as i32)) != 0;
__init[25].txq_update_send_ipc = ((0 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_clients_ipc_map_sun: [hw_fence_client_ipc_map; 30] = unsafe { { let mut __init: [hw_fence_client_ipc_map; 30] = core::mem::zeroed();
__init[0].ipc_client_id_virt = (8 as i32);
__init[0].ipc_client_id_phys = (3 as i32);
__init[0].ipc_signal_id = (0 as i32);
__init[0].update_rxq = ((1 as i32)) != 0;
__init[0].signaled_update_rxq = ((1 as i32)) != 0;
__init[0].signaled_send_ipc = ((1 as i32)) != 0;
__init[0].txq_update_send_ipc = ((0 as i32)) != 0;
__init[1].ipc_client_id_virt = (9 as i32);
__init[1].ipc_client_id_phys = (4 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[1].update_rxq = ((1 as i32)) != 0;
__init[1].signaled_update_rxq = ((0 as i32)) != 0;
__init[1].signaled_send_ipc = ((0 as i32)) != 0;
__init[1].txq_update_send_ipc = ((1 as i32)) != 0;
__init[2].ipc_client_id_virt = (25 as i32);
__init[2].ipc_client_id_phys = (20 as i32);
__init[2].ipc_signal_id = (0 as i32);
__init[2].update_rxq = ((0 as i32)) != 0;
__init[2].signaled_update_rxq = ((0 as i32)) != 0;
__init[2].signaled_send_ipc = ((1 as i32)) != 0;
__init[2].txq_update_send_ipc = ((0 as i32)) != 0;
__init[3].ipc_client_id_virt = (25 as i32);
__init[3].ipc_client_id_phys = (20 as i32);
__init[3].ipc_signal_id = (1 as i32);
__init[3].update_rxq = ((0 as i32)) != 0;
__init[3].signaled_update_rxq = ((0 as i32)) != 0;
__init[3].signaled_send_ipc = ((1 as i32)) != 0;
__init[3].txq_update_send_ipc = ((0 as i32)) != 0;
__init[4].ipc_client_id_virt = (25 as i32);
__init[4].ipc_client_id_phys = (20 as i32);
__init[4].ipc_signal_id = (2 as i32);
__init[4].update_rxq = ((0 as i32)) != 0;
__init[4].signaled_update_rxq = ((0 as i32)) != 0;
__init[4].signaled_send_ipc = ((1 as i32)) != 0;
__init[4].txq_update_send_ipc = ((0 as i32)) != 0;
__init[5].ipc_client_id_virt = (25 as i32);
__init[5].ipc_client_id_phys = (20 as i32);
__init[5].ipc_signal_id = (3 as i32);
__init[5].update_rxq = ((0 as i32)) != 0;
__init[5].signaled_update_rxq = ((0 as i32)) != 0;
__init[5].signaled_send_ipc = ((1 as i32)) != 0;
__init[5].txq_update_send_ipc = ((0 as i32)) != 0;
__init[6].ipc_client_id_virt = (25 as i32);
__init[6].ipc_client_id_phys = (20 as i32);
__init[6].ipc_signal_id = (4 as i32);
__init[6].update_rxq = ((0 as i32)) != 0;
__init[6].signaled_update_rxq = ((0 as i32)) != 0;
__init[6].signaled_send_ipc = ((1 as i32)) != 0;
__init[6].txq_update_send_ipc = ((0 as i32)) != 0;
__init[7].ipc_client_id_virt = (25 as i32);
__init[7].ipc_client_id_phys = (20 as i32);
__init[7].ipc_signal_id = (5 as i32);
__init[7].update_rxq = ((0 as i32)) != 0;
__init[7].signaled_update_rxq = ((0 as i32)) != 0;
__init[7].signaled_send_ipc = ((1 as i32)) != 0;
__init[7].txq_update_send_ipc = ((0 as i32)) != 0;
__init[8].ipc_client_id_virt = (8 as i32);
__init[8].ipc_client_id_phys = (3 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[8].update_rxq = ((1 as i32)) != 0;
__init[8].signaled_update_rxq = ((1 as i32)) != 0;
__init[8].signaled_send_ipc = ((1 as i32)) != 0;
__init[8].txq_update_send_ipc = ((1 as i32)) != 0;
__init[9].ipc_client_id_virt = (8 as i32);
__init[9].ipc_client_id_phys = (3 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[9].update_rxq = ((1 as i32)) != 0;
__init[9].signaled_update_rxq = ((1 as i32)) != 0;
__init[9].signaled_send_ipc = ((1 as i32)) != 0;
__init[9].txq_update_send_ipc = ((1 as i32)) != 0;
__init[10].ipc_client_id_virt = (8 as i32);
__init[10].ipc_client_id_phys = (3 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[10].update_rxq = ((1 as i32)) != 0;
__init[10].signaled_update_rxq = ((1 as i32)) != 0;
__init[10].signaled_send_ipc = ((1 as i32)) != 0;
__init[10].txq_update_send_ipc = ((1 as i32)) != 0;
__init[11].ipc_client_id_virt = (8 as i32);
__init[11].ipc_client_id_phys = (3 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[11].update_rxq = ((1 as i32)) != 0;
__init[11].signaled_update_rxq = ((1 as i32)) != 0;
__init[11].signaled_send_ipc = ((1 as i32)) != 0;
__init[11].txq_update_send_ipc = ((1 as i32)) != 0;
__init[12].ipc_client_id_virt = (8 as i32);
__init[12].ipc_client_id_phys = (3 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[12].update_rxq = ((1 as i32)) != 0;
__init[12].signaled_update_rxq = ((1 as i32)) != 0;
__init[12].signaled_send_ipc = ((1 as i32)) != 0;
__init[12].txq_update_send_ipc = ((1 as i32)) != 0;
__init[13].ipc_client_id_virt = (8 as i32);
__init[13].ipc_client_id_phys = (3 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[13].update_rxq = ((1 as i32)) != 0;
__init[13].signaled_update_rxq = ((1 as i32)) != 0;
__init[13].signaled_send_ipc = ((1 as i32)) != 0;
__init[13].txq_update_send_ipc = ((1 as i32)) != 0;
__init[14].ipc_client_id_virt = (8 as i32);
__init[14].ipc_client_id_phys = (3 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init[14].update_rxq = ((1 as i32)) != 0;
__init[14].signaled_update_rxq = ((1 as i32)) != 0;
__init[14].signaled_send_ipc = ((1 as i32)) != 0;
__init[14].txq_update_send_ipc = ((1 as i32)) != 0;
__init[15].ipc_client_id_virt = (11 as i32);
__init[15].ipc_client_id_phys = (9 as i32);
__init[15].ipc_signal_id = (0 as i32);
__init[15].update_rxq = ((1 as i32)) != 0;
__init[15].signaled_update_rxq = ((1 as i32)) != 0;
__init[15].signaled_send_ipc = ((1 as i32)) != 0;
__init[15].txq_update_send_ipc = ((0 as i32)) != 0;
__init[16].ipc_client_id_virt = (12 as i32);
__init[16].ipc_client_id_phys = (8 as i32);
__init[16].ipc_signal_id = (0 as i32);
__init[16].update_rxq = ((1 as i32)) != 0;
__init[16].signaled_update_rxq = ((1 as i32)) != 0;
__init[16].signaled_send_ipc = ((1 as i32)) != 0;
__init[16].txq_update_send_ipc = ((0 as i32)) != 0;
__init[17].ipc_client_id_virt = (0 as i32);
__init[17].ipc_client_id_phys = (0 as i32);
__init[17].ipc_signal_id = (0 as i32);
__init[17].update_rxq = ((0 as i32)) != 0;
__init[17].signaled_update_rxq = ((0 as i32)) != 0;
__init[17].signaled_send_ipc = ((0 as i32)) != 0;
__init[17].txq_update_send_ipc = ((0 as i32)) != 0;
__init[18].ipc_client_id_virt = (128 as i32);
__init[18].ipc_client_id_phys = (11 as i32);
__init[18].ipc_signal_id = (0 as i32);
__init[18].update_rxq = ((0 as i32)) != 0;
__init[18].signaled_update_rxq = ((0 as i32)) != 0;
__init[18].signaled_send_ipc = ((1 as i32)) != 0;
__init[18].txq_update_send_ipc = ((0 as i32)) != 0;
__init[19].ipc_client_id_virt = (129 as i32);
__init[19].ipc_client_id_phys = (12 as i32);
__init[19].ipc_signal_id = (0 as i32);
__init[19].update_rxq = ((0 as i32)) != 0;
__init[19].signaled_update_rxq = ((0 as i32)) != 0;
__init[19].signaled_send_ipc = ((1 as i32)) != 0;
__init[19].txq_update_send_ipc = ((0 as i32)) != 0;
__init[20].ipc_client_id_virt = (130 as i32);
__init[20].ipc_client_id_phys = (13 as i32);
__init[20].ipc_signal_id = (0 as i32);
__init[20].update_rxq = ((0 as i32)) != 0;
__init[20].signaled_update_rxq = ((0 as i32)) != 0;
__init[20].signaled_send_ipc = ((1 as i32)) != 0;
__init[20].txq_update_send_ipc = ((0 as i32)) != 0;
__init[21].ipc_client_id_virt = (131 as i32);
__init[21].ipc_client_id_phys = (14 as i32);
__init[21].ipc_signal_id = (0 as i32);
__init[21].update_rxq = ((0 as i32)) != 0;
__init[21].signaled_update_rxq = ((0 as i32)) != 0;
__init[21].signaled_send_ipc = ((1 as i32)) != 0;
__init[21].txq_update_send_ipc = ((0 as i32)) != 0;
__init[22].ipc_client_id_virt = (132 as i32);
__init[22].ipc_client_id_phys = (15 as i32);
__init[22].ipc_signal_id = (0 as i32);
__init[22].update_rxq = ((0 as i32)) != 0;
__init[22].signaled_update_rxq = ((0 as i32)) != 0;
__init[22].signaled_send_ipc = ((1 as i32)) != 0;
__init[22].txq_update_send_ipc = ((0 as i32)) != 0;
__init[23].ipc_client_id_virt = (133 as i32);
__init[23].ipc_client_id_phys = (16 as i32);
__init[23].ipc_signal_id = (0 as i32);
__init[23].update_rxq = ((0 as i32)) != 0;
__init[23].signaled_update_rxq = ((0 as i32)) != 0;
__init[23].signaled_send_ipc = ((1 as i32)) != 0;
__init[23].txq_update_send_ipc = ((0 as i32)) != 0;
__init[24].ipc_client_id_virt = (134 as i32);
__init[24].ipc_client_id_phys = (17 as i32);
__init[24].ipc_signal_id = (0 as i32);
__init[24].update_rxq = ((0 as i32)) != 0;
__init[24].signaled_update_rxq = ((0 as i32)) != 0;
__init[24].signaled_send_ipc = ((1 as i32)) != 0;
__init[24].txq_update_send_ipc = ((0 as i32)) != 0;
__init[25].ipc_client_id_virt = (135 as i32);
__init[25].ipc_client_id_phys = (18 as i32);
__init[25].ipc_signal_id = (0 as i32);
__init[25].update_rxq = ((0 as i32)) != 0;
__init[25].signaled_update_rxq = ((0 as i32)) != 0;
__init[25].signaled_send_ipc = ((1 as i32)) != 0;
__init[25].txq_update_send_ipc = ((0 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    pub static mut hw_fence_clients_ipc_map_niobe: [hw_fence_client_ipc_map; 30] = unsafe { { let mut __init: [hw_fence_client_ipc_map; 30] = core::mem::zeroed();
__init[0].ipc_client_id_virt = (8 as i32);
__init[0].ipc_client_id_phys = (2 as i32);
__init[0].ipc_signal_id = (0 as i32);
__init[0].update_rxq = ((1 as i32)) != 0;
__init[0].signaled_update_rxq = ((1 as i32)) != 0;
__init[0].signaled_send_ipc = ((1 as i32)) != 0;
__init[0].txq_update_send_ipc = ((0 as i32)) != 0;
__init[1].ipc_client_id_virt = (9 as i32);
__init[1].ipc_client_id_phys = (8 as i32);
__init[1].ipc_signal_id = (0 as i32);
__init[1].update_rxq = ((1 as i32)) != 0;
__init[1].signaled_update_rxq = ((0 as i32)) != 0;
__init[1].signaled_send_ipc = ((0 as i32)) != 0;
__init[1].txq_update_send_ipc = ((1 as i32)) != 0;
__init[2].ipc_client_id_virt = (25 as i32);
__init[2].ipc_client_id_phys = (3 as i32);
__init[2].ipc_signal_id = (0 as i32);
__init[2].update_rxq = ((0 as i32)) != 0;
__init[2].signaled_update_rxq = ((0 as i32)) != 0;
__init[2].signaled_send_ipc = ((1 as i32)) != 0;
__init[2].txq_update_send_ipc = ((0 as i32)) != 0;
__init[3].ipc_client_id_virt = (25 as i32);
__init[3].ipc_client_id_phys = (3 as i32);
__init[3].ipc_signal_id = (1 as i32);
__init[3].update_rxq = ((0 as i32)) != 0;
__init[3].signaled_update_rxq = ((0 as i32)) != 0;
__init[3].signaled_send_ipc = ((1 as i32)) != 0;
__init[3].txq_update_send_ipc = ((0 as i32)) != 0;
__init[4].ipc_client_id_virt = (25 as i32);
__init[4].ipc_client_id_phys = (3 as i32);
__init[4].ipc_signal_id = (2 as i32);
__init[4].update_rxq = ((0 as i32)) != 0;
__init[4].signaled_update_rxq = ((0 as i32)) != 0;
__init[4].signaled_send_ipc = ((1 as i32)) != 0;
__init[4].txq_update_send_ipc = ((0 as i32)) != 0;
__init[5].ipc_client_id_virt = (25 as i32);
__init[5].ipc_client_id_phys = (3 as i32);
__init[5].ipc_signal_id = (3 as i32);
__init[5].update_rxq = ((0 as i32)) != 0;
__init[5].signaled_update_rxq = ((0 as i32)) != 0;
__init[5].signaled_send_ipc = ((1 as i32)) != 0;
__init[5].txq_update_send_ipc = ((0 as i32)) != 0;
__init[6].ipc_client_id_virt = (25 as i32);
__init[6].ipc_client_id_phys = (3 as i32);
__init[6].ipc_signal_id = (4 as i32);
__init[6].update_rxq = ((0 as i32)) != 0;
__init[6].signaled_update_rxq = ((0 as i32)) != 0;
__init[6].signaled_send_ipc = ((1 as i32)) != 0;
__init[6].txq_update_send_ipc = ((0 as i32)) != 0;
__init[7].ipc_client_id_virt = (25 as i32);
__init[7].ipc_client_id_phys = (3 as i32);
__init[7].ipc_signal_id = (5 as i32);
__init[7].update_rxq = ((0 as i32)) != 0;
__init[7].signaled_update_rxq = ((0 as i32)) != 0;
__init[7].signaled_send_ipc = ((1 as i32)) != 0;
__init[7].txq_update_send_ipc = ((0 as i32)) != 0;
__init[8].ipc_client_id_virt = (8 as i32);
__init[8].ipc_client_id_phys = (2 as i32);
__init[8].ipc_signal_id = (21 as i32);
__init[8].update_rxq = ((1 as i32)) != 0;
__init[8].signaled_update_rxq = ((1 as i32)) != 0;
__init[8].signaled_send_ipc = ((1 as i32)) != 0;
__init[8].txq_update_send_ipc = ((1 as i32)) != 0;
__init[9].ipc_client_id_virt = (8 as i32);
__init[9].ipc_client_id_phys = (2 as i32);
__init[9].ipc_signal_id = (22 as i32);
__init[9].update_rxq = ((1 as i32)) != 0;
__init[9].signaled_update_rxq = ((1 as i32)) != 0;
__init[9].signaled_send_ipc = ((1 as i32)) != 0;
__init[9].txq_update_send_ipc = ((1 as i32)) != 0;
__init[10].ipc_client_id_virt = (8 as i32);
__init[10].ipc_client_id_phys = (2 as i32);
__init[10].ipc_signal_id = (23 as i32);
__init[10].update_rxq = ((1 as i32)) != 0;
__init[10].signaled_update_rxq = ((1 as i32)) != 0;
__init[10].signaled_send_ipc = ((1 as i32)) != 0;
__init[10].txq_update_send_ipc = ((1 as i32)) != 0;
__init[11].ipc_client_id_virt = (8 as i32);
__init[11].ipc_client_id_phys = (2 as i32);
__init[11].ipc_signal_id = (24 as i32);
__init[11].update_rxq = ((1 as i32)) != 0;
__init[11].signaled_update_rxq = ((1 as i32)) != 0;
__init[11].signaled_send_ipc = ((1 as i32)) != 0;
__init[11].txq_update_send_ipc = ((1 as i32)) != 0;
__init[12].ipc_client_id_virt = (8 as i32);
__init[12].ipc_client_id_phys = (2 as i32);
__init[12].ipc_signal_id = (25 as i32);
__init[12].update_rxq = ((1 as i32)) != 0;
__init[12].signaled_update_rxq = ((1 as i32)) != 0;
__init[12].signaled_send_ipc = ((1 as i32)) != 0;
__init[12].txq_update_send_ipc = ((1 as i32)) != 0;
__init[13].ipc_client_id_virt = (8 as i32);
__init[13].ipc_client_id_phys = (2 as i32);
__init[13].ipc_signal_id = (26 as i32);
__init[13].update_rxq = ((1 as i32)) != 0;
__init[13].signaled_update_rxq = ((1 as i32)) != 0;
__init[13].signaled_send_ipc = ((1 as i32)) != 0;
__init[13].txq_update_send_ipc = ((1 as i32)) != 0;
__init[14].ipc_client_id_virt = (8 as i32);
__init[14].ipc_client_id_phys = (2 as i32);
__init[14].ipc_signal_id = (27 as i32);
__init[14].update_rxq = ((1 as i32)) != 0;
__init[14].signaled_update_rxq = ((1 as i32)) != 0;
__init[14].signaled_send_ipc = ((1 as i32)) != 0;
__init[14].txq_update_send_ipc = ((1 as i32)) != 0;
__init[15].ipc_client_id_virt = (11 as i32);
__init[15].ipc_client_id_phys = (10 as i32);
__init[15].ipc_signal_id = (0 as i32);
__init[15].update_rxq = ((1 as i32)) != 0;
__init[15].signaled_update_rxq = ((1 as i32)) != 0;
__init[15].signaled_send_ipc = ((1 as i32)) != 0;
__init[15].txq_update_send_ipc = ((0 as i32)) != 0;
__init[16].ipc_client_id_virt = (12 as i32);
__init[16].ipc_client_id_phys = (11 as i32);
__init[16].ipc_signal_id = (0 as i32);
__init[16].update_rxq = ((1 as i32)) != 0;
__init[16].signaled_update_rxq = ((1 as i32)) != 0;
__init[16].signaled_send_ipc = ((1 as i32)) != 0;
__init[16].txq_update_send_ipc = ((0 as i32)) != 0;
__init[17].ipc_client_id_virt = (26 as i32);
__init[17].ipc_client_id_phys = (4 as i32);
__init[17].ipc_signal_id = (0 as i32);
__init[17].update_rxq = ((1 as i32)) != 0;
__init[17].signaled_update_rxq = ((1 as i32)) != 0;
__init[17].signaled_send_ipc = ((1 as i32)) != 0;
__init[17].txq_update_send_ipc = ((0 as i32)) != 0;
__init[18].ipc_client_id_virt = (128 as i32);
__init[18].ipc_client_id_phys = (15 as i32);
__init[18].ipc_signal_id = (0 as i32);
__init[18].update_rxq = ((0 as i32)) != 0;
__init[18].signaled_update_rxq = ((0 as i32)) != 0;
__init[18].signaled_send_ipc = ((1 as i32)) != 0;
__init[18].txq_update_send_ipc = ((0 as i32)) != 0;
__init[19].ipc_client_id_virt = (129 as i32);
__init[19].ipc_client_id_phys = (16 as i32);
__init[19].ipc_signal_id = (0 as i32);
__init[19].update_rxq = ((0 as i32)) != 0;
__init[19].signaled_update_rxq = ((0 as i32)) != 0;
__init[19].signaled_send_ipc = ((1 as i32)) != 0;
__init[19].txq_update_send_ipc = ((0 as i32)) != 0;
__init[20].ipc_client_id_virt = (130 as i32);
__init[20].ipc_client_id_phys = (17 as i32);
__init[20].ipc_signal_id = (0 as i32);
__init[20].update_rxq = ((0 as i32)) != 0;
__init[20].signaled_update_rxq = ((0 as i32)) != 0;
__init[20].signaled_send_ipc = ((1 as i32)) != 0;
__init[20].txq_update_send_ipc = ((0 as i32)) != 0;
__init[21].ipc_client_id_virt = (131 as i32);
__init[21].ipc_client_id_phys = (18 as i32);
__init[21].ipc_signal_id = (0 as i32);
__init[21].update_rxq = ((0 as i32)) != 0;
__init[21].signaled_update_rxq = ((0 as i32)) != 0;
__init[21].signaled_send_ipc = ((1 as i32)) != 0;
__init[21].txq_update_send_ipc = ((0 as i32)) != 0;
__init[22].ipc_client_id_virt = (132 as i32);
__init[22].ipc_client_id_phys = (19 as i32);
__init[22].ipc_signal_id = (0 as i32);
__init[22].update_rxq = ((0 as i32)) != 0;
__init[22].signaled_update_rxq = ((0 as i32)) != 0;
__init[22].signaled_send_ipc = ((1 as i32)) != 0;
__init[22].txq_update_send_ipc = ((0 as i32)) != 0;
__init[23].ipc_client_id_virt = (133 as i32);
__init[23].ipc_client_id_phys = (20 as i32);
__init[23].ipc_signal_id = (0 as i32);
__init[23].update_rxq = ((0 as i32)) != 0;
__init[23].signaled_update_rxq = ((0 as i32)) != 0;
__init[23].signaled_send_ipc = ((1 as i32)) != 0;
__init[23].txq_update_send_ipc = ((0 as i32)) != 0;
__init[24].ipc_client_id_virt = (134 as i32);
__init[24].ipc_client_id_phys = (21 as i32);
__init[24].ipc_signal_id = (0 as i32);
__init[24].update_rxq = ((0 as i32)) != 0;
__init[24].signaled_update_rxq = ((0 as i32)) != 0;
__init[24].signaled_send_ipc = ((1 as i32)) != 0;
__init[24].txq_update_send_ipc = ((0 as i32)) != 0;
__init[25].ipc_client_id_virt = (135 as i32);
__init[25].ipc_client_id_phys = (22 as i32);
__init[25].ipc_signal_id = (0 as i32);
__init[25].update_rxq = ((0 as i32)) != 0;
__init[25].signaled_update_rxq = ((0 as i32)) != 0;
__init[25].signaled_send_ipc = ((1 as i32)) != 0;
__init[25].txq_update_send_ipc = ((0 as i32)) != 0;
__init[26].ipc_client_id_virt = (136 as i32);
__init[26].ipc_client_id_phys = (23 as i32);
__init[26].ipc_signal_id = (0 as i32);
__init[26].update_rxq = ((0 as i32)) != 0;
__init[26].signaled_update_rxq = ((0 as i32)) != 0;
__init[26].signaled_send_ipc = ((1 as i32)) != 0;
__init[26].txq_update_send_ipc = ((0 as i32)) != 0;
__init[27].ipc_client_id_virt = (137 as i32);
__init[27].ipc_client_id_phys = (24 as i32);
__init[27].ipc_signal_id = (0 as i32);
__init[27].update_rxq = ((0 as i32)) != 0;
__init[27].signaled_update_rxq = ((0 as i32)) != 0;
__init[27].signaled_send_ipc = ((1 as i32)) != 0;
__init[27].txq_update_send_ipc = ((0 as i32)) != 0;
__init[28].ipc_client_id_virt = (138 as i32);
__init[28].ipc_client_id_phys = (25 as i32);
__init[28].ipc_signal_id = (0 as i32);
__init[28].update_rxq = ((0 as i32)) != 0;
__init[28].signaled_update_rxq = ((0 as i32)) != 0;
__init[28].signaled_send_ipc = ((1 as i32)) != 0;
__init[28].txq_update_send_ipc = ((0 as i32)) != 0;
__init[29].ipc_client_id_virt = (139 as i32);
__init[29].ipc_client_id_phys = (26 as i32);
__init[29].ipc_signal_id = (0 as i32);
__init[29].update_rxq = ((0 as i32)) != 0;
__init[29].signaled_update_rxq = ((0 as i32)) != 0;
__init[29].signaled_send_ipc = ((1 as i32)) != 0;
__init[29].txq_update_send_ipc = ((0 as i32)) != 0;
__init } };
}
pub use __globals::hw_fence_clients_ipc_map;
pub use __globals::hw_fence_clients_ipc_map_v2;
pub use __globals::hw_fence_clients_ipc_map_sun;
pub use __globals::hw_fence_clients_ipc_map_niobe;

// source line 337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_get_client_virt_id(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> i32 {
    if (((!(!(drv_data).is_null()))) || (((client_id) >= ((*(drv_data)).clients_num)))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).ipc_client_id_virt;
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_get_client_phys_id(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> i32 {
    if (((!(!(drv_data).is_null()))) || (((client_id) >= ((*(drv_data)).clients_num)))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).ipc_client_id_phys;
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_get_signal_id(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> i32 {
    if (((!(!(drv_data).is_null()))) || (((client_id) >= ((*(drv_data)).clients_num)))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).ipc_signal_id;
}

// source line 361
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_needs_rxq_update(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> bool {
    if (((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num)))) {
        return ((0 as i32)) != 0;
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).update_rxq;
}

// source line 369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_signaled_needs_rxq_update(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> bool {
    if (((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num)))) {
        return ((0 as i32)) != 0;
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).signaled_update_rxq;
}

// source line 378
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_signaled_needs_ipc_irq(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> bool {
    if (((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num)))) {
        return ((0 as i32)) != 0;
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).signaled_send_ipc;
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_txq_update_needs_ipc_irq(mut drv_data: *mut hw_fence_driver_data, mut client_id: i32) -> bool {
    if (((!(!(drv_data).is_null()))) || (((((client_id) as u32)) >= ((*(drv_data)).clients_num)))) {
        return ((0 as i32)) != 0;
    }
    return ((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).txq_update_send_ipc;
}

// source line 397
#[inline(always)]
unsafe extern "C" fn _get_ipc_phys_client_name(mut client_id: u32) -> *mut u8 {
    match ((client_id) as i128) {
        3 => '__kf_sw_1: {
            return ((b"APPS_PID\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"GPU_PID\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"DPU_PID\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"IPE_PID\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"VPU_PID\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"IFE0_PID\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"IFE1_PID\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"IFE2_PID\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"IFE3_PID\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"IFE4_PID\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"IFE5_PID\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"IFE6_PID\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"IFE7_PID\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN_PID\0".as_ptr()) as *mut u8);
}

// source line 434
#[inline(always)]
unsafe extern "C" fn _get_ipc_virt_client_name(mut client_id: u32) -> *mut u8 {
    match ((client_id) as i128) {
        8 => '__kf_sw_1: {
            return ((b"APPS_VID\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"GPU_VID\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"DPU_VID\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"IPE_VID\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"VPU_VID\0".as_ptr()) as *mut u8);
        },
        128 => '__kf_sw_1: {
            return ((b"IFE0_VID\0".as_ptr()) as *mut u8);
        },
        129 => '__kf_sw_1: {
            return ((b"IFE1_VID\0".as_ptr()) as *mut u8);
        },
        130 => '__kf_sw_1: {
            return ((b"IFE2_VID\0".as_ptr()) as *mut u8);
        },
        131 => '__kf_sw_1: {
            return ((b"IFE3_VID\0".as_ptr()) as *mut u8);
        },
        132 => '__kf_sw_1: {
            return ((b"IFE4_VID\0".as_ptr()) as *mut u8);
        },
        133 => '__kf_sw_1: {
            return ((b"IFE5_VID\0".as_ptr()) as *mut u8);
        },
        134 => '__kf_sw_1: {
            return ((b"IFE6_VID\0".as_ptr()) as *mut u8);
        },
        135 => '__kf_sw_1: {
            return ((b"IFE7_VID\0".as_ptr()) as *mut u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN_VID\0".as_ptr()) as *mut u8);
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_trigger_signal(mut drv_data: *mut hw_fence_driver_data, mut tx_client_pid: u32, mut rx_client_vid: u32, mut signal_id: u32) {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    ptr = ((((((((((*(drv_data)).ipcc_io_mem) as *mut u8).wrapping_offset(((12 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((262144 as i32)) as u32)).wrapping_mul((*(drv_data)).protocol_id))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((4096 as i32)) as u32)).wrapping_mul(tx_client_pid))) as isize) as *mut core::ffi::c_void);
    val = ((((rx_client_vid) << (((16 as i32)) as u32))) | (signal_id));
    {
        if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]Sending ipcc from %s (%d) to %s (%d) signal_id:%d [wr:0x%x to off:0x%pK]\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_trigger_signal\0".as_ptr()) as *const u8), (482 as i32), _get_ipc_phys_client_name(tx_client_pid), tx_client_pid, _get_ipc_virt_client_name(rx_client_vid), rx_client_vid, signal_id, val, ptr) };
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Write:0x%x to RegOffset:0x%pK\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_trigger_signal\0".as_ptr()) as *const u8), (483 as i32), val, ptr) };
            }
        }
    }
    writel_relaxed(val, ((ptr) as *mut core::ffi::c_void));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
}

// source line 490
unsafe extern "C" fn _hw_fence_ipcc_init_map_with_configurable_clients(mut drv_data: *mut hw_fence_driver_data, mut base_table: *mut hw_fence_client_ipc_map) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut map_idx: i32 = 0 as i32;
    let mut size: u64 = (((((*(drv_data)).clients_num) as u64)).wrapping_mul((16u64)));
    (*(drv_data)).ipc_clients_table = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut hw_fence_client_ipc_map);
    if (!(!((*(drv_data)).ipc_clients_table).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    size = (240 as u64);
    memcpy((((*(drv_data)).ipc_clients_table) as *mut core::ffi::c_void), ((base_table) as *const core::ffi::c_void), size);
    map_idx = (15 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            let mut client_type: i32 = (((3 as i32)).wrapping_add(i));
            let mut clients_num: i32 = ((((*((*(drv_data)).hw_fence_client_types).wrapping_offset((client_type) as isize))).clients_num) as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (clients_num))) { break '__kf_loop_2; }
                    if ((((map_idx) as u32)) >= ((*(drv_data)).clients_num)) {
                        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] %s clients_num:%d exceeds drv_data->clients_num:%u\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_init_map_with_configurable_clients\0".as_ptr()) as *const u8), (517 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ((*((*(drv_data)).hw_fence_client_types).wrapping_offset((client_type) as isize))).name, clients_num, (*(drv_data)).clients_num) };
                        return ((22 as i32)).wrapping_neg();
                    }
                    (*((*(drv_data)).ipc_clients_table).wrapping_offset((map_idx) as isize)) = (*(base_table).wrapping_offset(((((15 as i32)).wrapping_add(i))) as isize));
                    ((*((*(drv_data)).ipc_clients_table).wrapping_offset((map_idx) as isize))).ipc_signal_id = j;
                    { let __old = map_idx; let __nv = (__old).wrapping_add(1); map_idx = __nv; __old };
                }
            }
        }
    }
    return (0 as i32);
}

// source line 536
unsafe extern "C" fn _hw_fence_ipcc_hwrev_init(mut drv_data: *mut hw_fence_driver_data, mut hwrev: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((hwrev) as i128) {
        67328 => '__kf_sw_1: {
            (*(drv_data)).ipcc_client_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_client_pid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_pid = (((8 as i32)) as u32);
            (*(drv_data)).protocol_id = (((2 as i32)) as u32);
            (*(drv_data)).ipc_clients_table = (((&raw mut (hw_fence_clients_ipc_map))) as *mut hw_fence_client_ipc_map);
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]ipcc protocol_id: Kalama\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_hwrev_init\0".as_ptr()) as *const u8), (548 as i32)) };
                    }
                }
            }
            break '__kf_sw_1;
        },
        131075 => '__kf_sw_1: {
            (*(drv_data)).ipcc_client_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_client_pid = (((3 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_pid = (((3 as i32)) as u32);
            (*(drv_data)).protocol_id = (((4 as i32)) as u32);
            ret = _hw_fence_ipcc_init_map_with_configurable_clients(drv_data, (((&raw mut (hw_fence_clients_ipc_map_v2))) as *mut hw_fence_client_ipc_map));
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]ipcc protocol_id: Pineapple\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_hwrev_init\0".as_ptr()) as *const u8), (558 as i32)) };
                    }
                }
            }
            break '__kf_sw_1;
        },
        133634 => '__kf_sw_1: {
            (*(drv_data)).ipcc_client_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_client_pid = (((3 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_vid = (((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (46 as i32) } else { (8 as i32) })) as u32);
            (*(drv_data)).ipcc_fctl_pid = (((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (22 as i32) } else { (3 as i32) })) as u32);
            (*(drv_data)).protocol_id = (((4 as i32)) as u32);
            ret = _hw_fence_ipcc_init_map_with_configurable_clients(drv_data, (((&raw mut (hw_fence_clients_ipc_map_sun))) as *mut hw_fence_client_ipc_map));
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]ipcc protocol_id: Sun\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_hwrev_init\0".as_ptr()) as *const u8), (570 as i32)) };
                    }
                }
            }
            break '__kf_sw_1;
        },
        133892 => '__kf_sw_1: {
            (*(drv_data)).ipcc_client_vid = (((8 as i32)) as u32);
            (*(drv_data)).ipcc_client_pid = (((2 as i32)) as u32);
            (*(drv_data)).ipcc_fctl_vid = (((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (46 as i32) } else { (8 as i32) })) as u32);
            (*(drv_data)).ipcc_fctl_pid = (((if ((((*(drv_data)).has_soccp) as i32)) != 0 { (13 as i32) } else { (2 as i32) })) as u32);
            (*(drv_data)).protocol_id = (((4 as i32)) as u32);
            ret = _hw_fence_ipcc_init_map_with_configurable_clients(drv_data, (((&raw mut (hw_fence_clients_ipc_map_niobe))) as *mut hw_fence_client_ipc_map));
            {
                if (((msm_hw_fence_debug_level) & ((((8 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbg:%s:%d]ipcc protocol_id: Niobe\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_hwrev_init\0".as_ptr()) as *const u8), (583 as i32)) };
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] unrecognized ipcc hw-rev:0x%x\n\0".as_ptr()) as *const u8), ((b"_hw_fence_ipcc_hwrev_init\0".as_ptr()) as *const u8), (586 as i32), core::ptr::null_mut::<core::ffi::c_void>(), hwrev) };
            return ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 593
unsafe extern "C" fn _enable_client_signal_pair(mut drv_data: *mut hw_fence_driver_data, mut rx_client_id_phys: u32, mut tx_client_id_vid: u32, mut signal_id: u32) -> i32 {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    if (((((!(!(drv_data).is_null()))) || ((!(!((*(drv_data)).ipcc_io_mem).is_null()))))) || ((!(((*(drv_data)).protocol_id) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK ipcc_io_mem:0x%pK protocol:%d\n\0".as_ptr()) as *const u8), ((b"_enable_client_signal_pair\0".as_ptr()) as *const u8), (602 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (*(drv_data)).ipcc_io_mem } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void) }), (if !(drv_data).is_null() { (*(drv_data)).protocol_id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    val = ((((tx_client_id_vid) << (((16 as i32)) as u32))) | (((signal_id) & ((((65535 as i32)) as u32)))));
    ptr = ((((((((((*(drv_data)).ipcc_io_mem) as *mut u8).wrapping_offset(((20 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((262144 as i32)) as u32)).wrapping_mul((*(drv_data)).protocol_id))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((4096 as i32)) as u32)).wrapping_mul(rx_client_id_phys))) as isize) as *mut core::ffi::c_void);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Write:0x%x to RegOffset:0x%pK\n\0".as_ptr()) as *const u8), ((b"_enable_client_signal_pair\0".as_ptr()) as *const u8), (609 as i32), val, ptr) };
            }
        }
    }
    writel_relaxed(val, ((ptr) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_enable_signaling(mut drv_data: *mut hw_fence_driver_data) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]enable ipc +\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_signaling\0".as_ptr()) as *const u8), (620 as i32)) };
            }
        }
    }
    ret = of_property_read_u32((((*((*(drv_data)).dev)).of_node) as *const device_node), ((b"qcom,hw-fence-ipc-ver\0".as_ptr()) as *const u8), (((&raw mut (val))) as *mut u32));
    if (((ret) != 0) || ((!((val) != 0)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] missing hw fences ipc-ver entry or invalid ret:%d val:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_signaling\0".as_ptr()) as *const u8), (624 as i32), core::ptr::null_mut::<core::ffi::c_void>(), ret, val) };
        return ((22 as i32)).wrapping_neg();
    }
    if (_hw_fence_ipcc_hwrev_init(drv_data, val)) != 0 {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] ipcc protocol id not supported\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_signaling\0".as_ptr()) as *const u8), (629 as i32), core::ptr::null_mut::<core::ffi::c_void>()) };
        return ((22 as i32)).wrapping_neg();
    }
    hw_fence_ipcc_enable_protocol(drv_data, (0 as u32));
    ret = _enable_client_signal_pair(drv_data, (*(drv_data)).ipcc_client_pid, (*(drv_data)).ipcc_fctl_vid, (0 as u32));
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]enable ipc -\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_signaling\0".as_ptr()) as *const u8), (640 as i32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 645
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_enable_protocol(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> i32 {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut val: u32 = 0 as u32;
    if (((((((!(!(drv_data).is_null()))) || ((!(((*(drv_data)).protocol_id) != 0))))) || ((!(!((*(drv_data)).ipc_clients_table).is_null()))))) || (((client_id) >= ((*(drv_data)).clients_num)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] drv_data:0x%pK protocol:%d ipc_table:0x%pK client_id:%u max:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_protocol\0".as_ptr()) as *const u8), (655 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (*(drv_data)).protocol_id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(drv_data).is_null() { (*(drv_data)).ipc_clients_table } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_client_ipc_map) }), client_id, (if !(drv_data).is_null() { (*(drv_data)).clients_num } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    val = (((1 as i32)) as u32);
    ptr = ((((((((((*(drv_data)).ipcc_io_mem) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((262144 as i32)) as u32)).wrapping_mul((*(drv_data)).protocol_id))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((4096 as i32)).wrapping_mul(((*((*(drv_data)).ipc_clients_table).wrapping_offset((client_id) as isize))).ipc_client_id_phys))) as isize) as *mut core::ffi::c_void);
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Write:0x%x to RegOffset:0x%llx\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_protocol\0".as_ptr()) as *const u8), (663 as i32), val, ((ptr) as u64)) };
            }
        }
    }
    writel_relaxed(val, ((ptr) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_enable_client_signal_pairs(mut drv_data: *mut hw_fence_driver_data, mut start_client: u32) -> i32 {
    let mut hw_fence_client: *mut hw_fence_client_ipc_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_client_ipc_map);
    let mut i: i32 = 0 as i32;
    let mut ipc_client_vid: i32 = 0 as i32;
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]enable ipc for client signal pairs +\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (675 as i32)) };
            }
        }
    }
    if (((((((!(!(drv_data).is_null()))) || ((!(((*(drv_data)).protocol_id) != 0))))) || ((!(!((*(drv_data)).ipc_clients_table).is_null()))))) || (((start_client) >= ((*(drv_data)).clients_num)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] drv_data:0x%pK protocol:%d ipc_table:0x%pK start_client:%u max:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (682 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (*(drv_data)).protocol_id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(drv_data).is_null() { (*(drv_data)).ipc_clients_table } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut hw_fence_client_ipc_map) }), start_client, (if !(drv_data).is_null() { (*(drv_data)).clients_num } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    ipc_client_vid = ((*((*(drv_data)).ipc_clients_table).wrapping_offset((start_client) as isize))).ipc_client_id_virt;
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]ipcc_io_mem:0x%llx\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (687 as i32), (((*(drv_data)).ipcc_io_mem) as u64)) };
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]Initialize %s ipc signals\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (689 as i32), _get_ipc_virt_client_name(((ipc_client_vid) as u32))) };
            }
        }
    }
    {
        i = ((start_client) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(drv_data)).clients_num))) { break '__kf_loop_1; }
            hw_fence_client = (((((*(drv_data)).ipc_clients_table).wrapping_offset((i) as isize))) as *mut hw_fence_client_ipc_map);
            if (((*(hw_fence_client)).ipc_client_id_virt) != (ipc_client_vid)) {
                break '__kf_loop_1;
            }
            {
                if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]%s client:%d vid:%d pid:%d signal:%d has_soccp:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (705 as i32), _get_ipc_virt_client_name(((ipc_client_vid) as u32)), i, (*(hw_fence_client)).ipc_client_id_virt, (*(hw_fence_client)).ipc_client_id_phys, (*(hw_fence_client)).ipc_signal_id, (((*(drv_data)).has_soccp) as i32)) };
                    }
                }
            }
            if ((((((*(drv_data)).has_soccp) as i32)) != 0) || (((((ipc_client_vid) as u32)) != ((*(drv_data)).ipcc_client_vid)))) {
                _enable_client_signal_pair(drv_data, (((*(hw_fence_client)).ipc_client_id_phys) as u32), (*(drv_data)).ipcc_client_vid, (((*(hw_fence_client)).ipc_signal_id) as u32));
            }
            if (((*(drv_data)).ipcc_client_vid) != ((*(drv_data)).ipcc_fctl_vid)) {
                _enable_client_signal_pair(drv_data, (((*(hw_fence_client)).ipc_client_id_phys) as u32), (*(drv_data)).ipcc_fctl_vid, (((*(hw_fence_client)).ipc_signal_id) as u32));
            }
        }
    }
    {
        if (((msm_hw_fence_debug_level) & ((((1 as i32)) as u32)))) != 0 {
            if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x013[hwfence_dbgh:%s:%d]enable %s ipc for start:%d end:%d -\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_enable_client_signal_pairs\0".as_ptr()) as *const u8), (719 as i32), _get_ipc_virt_client_name(((ipc_client_vid) as u32)), start_client, i) };
            }
        }
    }
    return (0 as i32);
}

// source line 724
unsafe extern "C" fn _is_invalid_signaling_client(mut drv_data: *mut hw_fence_driver_data, mut client_id: u32) -> bool {
    return ((((client_id) != ((*(drv_data)).ipcc_fctl_vid))) && (((client_id) != ((*(drv_data)).ipcc_client_vid))));
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hw_fence_ipcc_get_signaled_clients_mask(mut drv_data: *mut hw_fence_driver_data) -> u64 {
    let mut client_id: u32 = 0 as u32;
    let mut signal_id: u32 = 0 as u32;
    let mut reg_val: u32 = 0 as u32;
    let mut mask: u64 = (0 as u64);
    let mut i: i32 = 0 as i32;
    if (((((((((!(!(drv_data).is_null()))) || ((!(((*(drv_data)).protocol_id) != 0))))) || ((!(((*(drv_data)).ipcc_client_pid) != 0))))) || ((!(((*(drv_data)).ipcc_fctl_vid) != 0))))) || ((!((*(drv_data)).has_soccp)))) {
        { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] invalid drv_data:0x%pK protocol:%d drv_pid:%d fctl_vid:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_get_signaled_clients_mask\0".as_ptr()) as *const u8), (744 as i32), core::ptr::null_mut::<core::ffi::c_void>(), drv_data, (if !(drv_data).is_null() { (*(drv_data)).protocol_id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(drv_data).is_null() { (*(drv_data)).ipcc_client_pid } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(drv_data).is_null() { (*(drv_data)).ipcc_fctl_vid } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((((1 as i32)).wrapping_neg()) as u64);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((100 as i32)))) { break '__kf_loop_1; }
            {
                {
                }
                core::arch::asm!("dsb sy", options(nostack));
            }
            reg_val = readl_relaxed(((((((((((((*(drv_data)).ipcc_io_mem) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((262144 as i32)) as u32)).wrapping_mul((*(drv_data)).protocol_id))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset(((((((4096 as i32)) as u32)).wrapping_mul((*(drv_data)).ipcc_client_pid))) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            if ((reg_val) == ((4294967295 as u32))) {
                return mask;
            }
            client_id = ((((reg_val) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32)));
            signal_id = ((reg_val) & ((((65535 as i32)) as u32)));
            {
                if (((msm_hw_fence_debug_level) & ((((64 as i32)) as u32)))) != 0 {
                    if (((msm_hw_fence_debug_level) & ((((65536 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x013[hwfence_dbgirq:%s:%d]read recv_id value:0x%x client:%u signal:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_get_signaled_clients_mask\0".as_ptr()) as *const u8), (761 as i32), reg_val, client_id, signal_id) };
                    }
                }
            }
            if _is_invalid_signaling_client(drv_data, client_id) {
                { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] Received client:%u signal:%u expected client:%u\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_get_signaled_clients_mask\0".as_ptr()) as *const u8), (765 as i32), core::ptr::null_mut::<core::ffi::c_void>(), client_id, signal_id, (*(drv_data)).ipcc_fctl_vid) };
                continue '__kf_loop_1;
            }
            if ((((signal_id) >= (((hw_fence_ipcc_get_signal_id(drv_data, (((8 as i32)) as u32))) as u32)))) && (((signal_id) <= (((hw_fence_ipcc_get_signal_id(drv_data, (((14 as i32)) as u32))) as u32))))) {
                signal_id = ((((signal_id).wrapping_sub(((hw_fence_ipcc_get_signal_id(drv_data, (((8 as i32)) as u32))) as u32)))).wrapping_add((((8 as i32)) as u32)));
            }
            { let __old = mask; let __nv = (__old | ((((1 as u64)) << ((signal_id) as u32)))); mask = __nv; __nv };
        }
    }
    { {
}
_printk(((b"\x013[hwfence_error:%s:%d][%pS] irq_handler has too many loops i=%d max:%d\n\0".as_ptr()) as *const u8), ((b"hw_fence_ipcc_get_signaled_clients_mask\0".as_ptr()) as *const u8), (781 as i32), core::ptr::null_mut::<core::ffi::c_void>(), i, (100 as i32)) };
    return mask;
}

